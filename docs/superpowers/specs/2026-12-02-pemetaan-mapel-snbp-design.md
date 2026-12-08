# Dokumen Rancangan: Aplikasi Pemetaan Mata Pelajaran & Bobot Penilaian SNBP (`snpmb`)

Tanggal: 2026-12-02
Status: Siap untuk Persetujuan Pengguna (*Brainstorming Design*)

## 1. Tujuan & Gambaran Umum

Membangun aplikasi web berbahasa Indonesia berbasis **Rust WebAssembly** yang terhubung ke basis data **Supabase (`snpmb`)** untuk membantu perguruan tinggi memetakan program studi dengan satu atau maksimal dua mata pelajaran rapor SMA/SMK yang relevan beserta bobot penilaiannya (Mata Pelajaran 1, Mata Pelajaran 2, dan Prestasi) sebagai persyaratan penerimaan mahasiswa.

### Tujuan Utama
- Menjaga ketepatan data referensi mata pelajaran (tanpa duplikasi) dan keutuhan bobot penilaian dengan presisi tepat dua desimal (`0,00`–`100,00`, total wajib tepat `100,00%`).
- Menyediakan kendali akses berbasis peran (**Administrator** dan **Pengelola**) tanpa fitur pendaftaran mandiri.
- Melindungi proses autentikasi melalui dua jalur: **NIP + (Kata Sandi atau PIN)** serta **Login with Google** melalui **Supabase Auth (Google Provider)** menggunakan akun Google (misalnya `@gmail.com` maupun domain lain tanpa kunci Google Workspace) yang sudah terdaftar dan aktif di tabel `pengguna`.
- Menyediakan fasilitas **impor data referensi** (Mata Pelajaran & Program Studi) bagi Administrator.
- Mencatat jejak audit lengkap: siapa pembuat/perubah pemetaan, kapan dilakukan, dan **log historis perubahan** berisi rincian data sebelum/sesudah perubahan.
- Memisahkan dengan jelas **data contoh** (`is_contoh = true`) dari data resmi agar tidak tercampur.

### Di Luar Ruang Lingkup (*Non-Goals*)
- Tidak ada pendaftaran mandiri (*self-registration*) oleh pengguna baru.
- Tidak memproses perhitungan peringkat atau skor kelulusan mahasiswa pendaftar secara langsung.
- Tidak menyimpan kredensial rahasia basis data (`DATABASE_URL`, `SUPABASE_SERVICE_ROLE_KEY`) di dalam bundel WebAssembly sisi klien.

---

## 2. Arsitektur Teknis & Konfigurasi `.env`

Seluruh kode aplikasi ditulis dalam bahasa **Rust** dalam satu Cargo workspace yang terdiri atas tiga *crate*:

1. **`crates/shared`**
   - Berisi tipe data bersama (DTO request/response), model peran, struktur log perubahan, parser/validator baris impor CSV referensi, dan validator domain murni menggunakan `rust_decimal::Decimal` (skala tetap 2 desimal, tanpa pembulatan diam-diam).
   - Dipakai bersama oleh *frontend* (validasi langsung di UI) dan *backend* (validasi otoritatif di server).

2. **`crates/frontend` (Rust WebAssembly)**
   - Dibangun dengan **Leptos (CSR)** dan dikompilasi ke **WebAssembly** menggunakan **Trunk** (`wasm32-unknown-unknown`).
   - Menyediakan antarmuka responsif berbahasa Indonesia (desktop dan seluler) untuk halaman masuk, daftar pemetaan dengan pencarian/filter, formulir pemetaan terpandu (lengkap dengan pratinjau ringkasan dan penghitung bobot *real-time*), manajemen & impor referensi, manajemen pengguna (khusus Administrator), serta penampil log historis perubahan.

3. **`crates/backend` (Server Rust + Koneksi Supabase `snpmb`)**
   - Server HTTP **Axum** yang melayani aset statis hasil build `trunk` sekaligus menyediakan endpoint REST API `/api/*`.
   - Terhubung ke PostgreSQL **Supabase (`snpmb`)** melalui `sqlx` (`DATABASE_URL` terenkripsi TLS; nama skema dapat diatur lewat `SUPABASE_DB_SCHEMA`, default `public` atau `snpmb` sesuai konfigurasi proyek).
   - Integrasi **Supabase Auth (Google Provider)** melalui alur **OAuth2 PKCE** menggunakan `SUPABASE_URL` dan `SUPABASE_ANON_KEY` (ditambah `reqwest` di backend).
   - Menjalankan validasi sisi server, hashing kata sandi & PIN dengan **Argon2id**, proteksi *rate-limiting* login, manajemen sesi `HttpOnly` cookie, RBAC, impor transaksional data referensi, serta penulisan otomatis ke `log_perubahan` dalam satu transaksi database bersama mutasi data.

### Variabel Lingkungan (`.env`) *(Keputusan Arsitektur)*
- `DATABASE_URL`: URI koneksi PostgreSQL Supabase untuk database `snpmb`.
- `SUPABASE_URL`: URL proyek Supabase (mis. `https://<project-ref>.supabase.co`).
- `SUPABASE_ANON_KEY`: Anon/public key Supabase untuk memanggil endpoint `/auth/v1/*` Supabase Auth.
- `SUPABASE_DB_SCHEMA`: Skema database target (default `public`, dapat diarahkan ke `snpmb` bila menggunakan skema khusus).
- `APP_BASE_URL`: Base URL aplikasi untuk `redirect_to` callback OAuth PKCE (mis. `http://127.0.0.1:8080`).
- `SESSION_SECRET`: Kunci rahasia server untuk menandatangani cookie PKCE sementara.
- *(Opsional untuk pengujian otomatis)* `ALLOW_MOCK_OAUTH`: Default `false`; hanya diaktifkan pada environment test/Playwright lokal bila ingin menguji skenario callback Google secara deterministik tanpa akun Google langsung.

---

## 3. Struktur Tabel Database Supabase (`snpmb`)

Seluruh 6 tabel berikut dibuat sekaligus melalui migrasi SQL awal (`migrations/001_init_snpmb.sql`) yang idempoten dan mudah disesuaikan:

### 3.1. `pengguna` (Tabel Pengguna)
Menyimpan akun administrator dan pengelola yang didaftarkan oleh administrator.
- `id`: `UUID PRIMARY KEY DEFAULT gen_random_uuid()`
- `nip`: `VARCHAR(30) UNIQUE NOT NULL`
- `email`: `VARCHAR(255) UNIQUE` — validasi format email standar `^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$` bila diisi (tidak dikunci ke domain tertentu; mendukung `@gmail.com` maupun email institusi); digunakan untuk pencocokan Login with Google.
- `nama`: `VARCHAR(150) NOT NULL`
- `peran`: `VARCHAR(20) NOT NULL CHECK (peran IN ('administrator', 'pengelola'))`
- `kata_sandi_hash`: `TEXT` — hash Argon2id (nullable bila pengguna disiapkan untuk login PIN atau Google).
- `pin_hash`: `TEXT` — hash Argon2id untuk PIN numerik 6 digit (nullable bila tidak diset).
- `google_sub`: `VARCHAR(255) UNIQUE` — ID subjek pengguna dari Supabase Auth / Google setelah verifikasi pertama.
- `aktif`: `BOOLEAN NOT NULL DEFAULT TRUE`
- `gagal_login_berturut`: `INTEGER NOT NULL DEFAULT 0`
- `dikunci_sampai`: `TIMESTAMPTZ`
- `terakhir_login`: `TIMESTAMPTZ`
- `is_contoh`: `BOOLEAN NOT NULL DEFAULT FALSE`
- `dibuat_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`
- `diubah_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`

### 3.2. `mata_pelajaran` (Tabel Referensi Mata Pelajaran)
Sumber tunggal daftar mata pelajaran SMA/SMK dan kodenya; aplikasi tidak membuat daftar duplikat.
- `kode_mapel`: `VARCHAR(32) PRIMARY KEY`
- `nama_mapel`: `VARCHAR(150) NOT NULL`
- `kelompok`: `VARCHAR(80)` — misalnya `Umum`, `MIPA`, `IPS`, `Bahasa`, `Kejuruan SMK`
- `aktif`: `BOOLEAN NOT NULL DEFAULT TRUE`
- `is_contoh`: `BOOLEAN NOT NULL DEFAULT FALSE`
- `dibuat_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`
- `diubah_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`
- Indeks unik case-insensitive pada `LOWER(TRIM(nama_mapel))` untuk mencegah duplikasi nama mata pelajaran.

### 3.3. `program_studi` (Tabel Program Studi)
Menyimpan daftar program studi perguruan tinggi tujuan pemetaan.
- `id`: `UUID PRIMARY KEY DEFAULT gen_random_uuid()`
- `kode_prodi`: `VARCHAR(32) UNIQUE NOT NULL`
- `nama_prodi`: `VARCHAR(150) NOT NULL`
- `jenjang`: `VARCHAR(20) NOT NULL` — misalnya `S1`, `D4`, `D3`
- `fakultas`: `VARCHAR(150) NOT NULL`
- `aktif`: `BOOLEAN NOT NULL DEFAULT TRUE`
- `is_contoh`: `BOOLEAN NOT NULL DEFAULT FALSE`
- `dibuat_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`
- `diubah_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`

### 3.4. `pemetaan_mapel` (Tabel Pemetaan Program Studi & Bobot)
Menghubungkan satu program studi dengan 1 atau maksimal 2 mata pelajaran referensi serta tiga komponen bobot penilaian.
- `id`: `UUID PRIMARY KEY DEFAULT gen_random_uuid()`
- `program_studi_id`: `UUID NOT NULL UNIQUE REFERENCES program_studi(id) ON DELETE RESTRICT` *(Keputusan rancangan kami: 1 konfigurasi pemetaan per program studi; penonaktifan dilakukan lewat kolom `status = 'nonaktif'` dan seluruh riwayat perubahan tetap tersimpan di `log_perubahan`)*
- `kode_mapel_1`: `VARCHAR(32) NOT NULL REFERENCES mata_pelajaran(kode_mapel) ON DELETE RESTRICT`
- `kode_mapel_2`: `VARCHAR(32) NULL REFERENCES mata_pelajaran(kode_mapel) ON DELETE RESTRICT`
- `bobot_mapel_1`: `NUMERIC(5,2) NOT NULL`
- `bobot_mapel_2`: `NUMERIC(5,2) NOT NULL DEFAULT 0.00`
- `bobot_prestasi`: `NUMERIC(5,2) NOT NULL`
- `status`: `VARCHAR(16) NOT NULL DEFAULT 'aktif' CHECK (status IN ('aktif', 'nonaktif'))`
- `catatan`: `TEXT`
- `is_contoh`: `BOOLEAN NOT NULL DEFAULT FALSE`
- `dibuat_oleh`: `UUID NOT NULL REFERENCES pengguna(id) ON DELETE RESTRICT`
- `dibuat_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`
- `diubah_oleh`: `UUID NOT NULL REFERENCES pengguna(id) ON DELETE RESTRICT`
- `diubah_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`
- **Constraint Integritas di Database**:
  - `kode_mapel_2 IS NULL OR kode_mapel_2 <> kode_mapel_1` (mencegah mata pelajaran yang sama dipilih dua kali).
  - `bobot_mapel_1 BETWEEN 0.00 AND 100.00`
  - `bobot_mapel_2 BETWEEN 0.00 AND 100.00`
  - `bobot_prestasi BETWEEN 0.00 AND 100.00`
  - `kode_mapel_2 IS NOT NULL OR bobot_mapel_2 = 0.00` (jika hanya 1 mapel dipilih, bobot Mapel 2 wajib `0.00`).
  - `(bobot_mapel_1 + bobot_mapel_2 + bobot_prestasi) = 100.00` (penjumlahan desimal eksak).

### 3.5. `sesi_pengguna` (Tabel Sesi Terproteksi)
- `id`: `UUID PRIMARY KEY DEFAULT gen_random_uuid()`
- `pengguna_id`: `UUID NOT NULL REFERENCES pengguna(id) ON DELETE CASCADE`
- `token_hash`: `TEXT UNIQUE NOT NULL` (SHA-256 dari token sesi acak)
- `metode_login`: `VARCHAR(30) NOT NULL CHECK (metode_login IN ('nip_sandi', 'nip_pin', 'google'))`
- `kedaluwarsa_pada`: `TIMESTAMPTZ NOT NULL`
- `dicabut`: `BOOLEAN NOT NULL DEFAULT FALSE`
- `dibuat_pada`: `TIMESTAMPTZ NOT NULL DEFAULT now()`

### 3.6. `log_perubahan` (Tabel Log Historis Perubahan)
Mencatat setiap aksi perubahan data oleh pengguna (termasuk impor referensi), data apa saja yang berubah, dan waktu terjadinya.
- `id`: `UUID PRIMARY KEY DEFAULT gen_random_uuid()`
- `tabel_target`: `VARCHAR(50) NOT NULL CHECK (tabel_target IN ('pemetaan_mapel', 'program_studi', 'mata_pelajaran', 'pengguna'))`
- `record_id`: `TEXT NOT NULL`
- `aksi`: `VARCHAR(20) NOT NULL CHECK (aksi IN ('TAMBAH', 'UBAH', 'HAPUS', 'UBAH_STATUS', 'IMPOR'))`
- `pengguna_id`: `UUID NOT NULL REFERENCES pengguna(id) ON DELETE RESTRICT`
- `nip_pelaku`: `VARCHAR(30) NOT NULL`
- `nama_pelaku`: `VARCHAR(150) NOT NULL`
- `data_sebelum`: `JSONB` (null saat `TAMBAH` / `IMPOR`)
- `data_sesudah`: `JSONB` (null saat `HAPUS`)
- `daftar_perubahan`: `JSONB NOT NULL DEFAULT '[]'::jsonb` — daftar objek `{ "kolom": string, "label": string, "lama": any, "baru": any }` yang merangkum field apa saja yang berubah.
- `waktu_perubahan`: `TIMESTAMPTZ NOT NULL DEFAULT now()`

---

## 4. Alur Autentikasi, Peran, dan Keamanan

### 4.1. Masuk dengan NIP (`Kata Sandi` atau `PIN`)
1. Pengguna memilih tab **Masuk dengan NIP**, memasukkan `NIP`, memilih metode verifikasi (**Kata Sandi** atau **PIN**), lalu mengisi kredensial yang sesuai (salah satu di antara keduanya diperbolehkan).
2. Server memeriksa akun di `pengguna` berdasarkan `nip`:
   - Jika tidak ada atau `aktif = FALSE`, tolak dengan pesan generik (`NIP atau kredensial tidak valid`).
   - Jika `dikunci_sampai > now()`, tolak dengan informasi waktu tunggu (*lockout*).
   - Verifikasi `kata_sandi_hash` atau `pin_hash` menggunakan Argon2id.
   - Jika gagal: tambah `gagal_login_berturut`; jika mencapai 5 kali berturut-turut, atur `dikunci_sampai = now() + interval '15 minutes'`.
   - Jika berhasil: reset `gagal_login_berturut = 0`, perbarui `terakhir_login`, buat entri di `sesi_pengguna`, dan kirim cookie sesi `HttpOnly; SameSite=Lax; Path=/`.

### 4.2. Masuk dengan Google via Supabase Auth (Akun Google / `@gmail.com`)
1. Pengguna menekan tombol **Masuk dengan Google**.
2. Backend (`GET /api/auth/google`) membuat pasangan PKCE (`code_verifier`, `code_challenge` S256) dan `state` acak, menyimpannya dalam cookie `HttpOnly` bertanda tangan berumur singkat, lalu mengarahkan browser ke `${SUPABASE_URL}/auth/v1/authorize?provider=google&redirect_to=${APP_BASE_URL}/api/auth/google/callback&code_challenge=...&code_challenge_method=s256` (tanpa parameter pembatasan Google Workspace `hd`).
3. Pada callback `GET /api/auth/google/callback`:
   - Backend memvalidasi `state`, membaca `code_verifier` dari cookie PKCE, dan menukar `auth_code` ke `${SUPABASE_URL}/auth/v1/token?grant_type=pkce` menggunakan `SUPABASE_ANON_KEY`.
   - Backend memverifikasi profil pengguna ke `${SUPABASE_URL}/auth/v1/user` memakai `access_token` yang diperoleh:
     - Memastikan email terverifikasi (`email_confirmed_at` / `email_verified = true`).
     - Mencari baris pada tabel `pengguna` dengan `LOWER(email) = LOWER(email_dari_google)` dan `aktif = TRUE` (mendukung `@gmail.com` maupun domain valid lain yang sudah didaftarkan admin).
     - **Catatan keamanan penting**: Meskipun Supabase Auth otomatis membuat entri di `auth.users` untuk akun Google baru, backend aplikasi **menolak akses** untuk akun Google mana pun (termasuk `@gmail.com`) yang belum terdaftar dan aktif di tabel `pengguna` (pendaftaran mandiri tetap tertutup).
     - Jika cocok (dan `google_sub` sesuai atau diikat saat login pertama), server menerbitkan sesi di `sesi_pengguna` dan cookie `HttpOnly`.

### 4.3. Matriks Hak Akses Peran
| Fitur / Endpoint | Administrator | Pengelola |
|---|---|---|
| Lihat daftar & cari/filter pemetaan | Ya | Ya |
| Tambah / Ubah / Aktif-Nonaktif / Hapus pemetaan | Ya | Ya |
| Lihat daftar Prodi & Mapel referensi aktif | Ya | Ya |
| Kelola Program Studi (CRUD + **Impor CSV**) | Ya | Tidak (403) |
| Kelola Mata Pelajaran referensi (CRUD + **Impor CSV**) | Ya | Tidak (403) |
| Kelola Pengguna (NIP, email Google mis. `@gmail.com`, peran, sandi/PIN, aktif) | Ya | Tidak (403) |
| Lihat Log Historis Perubahan | Semua tabel | Terkait pemetaan |
| Hapus seluruh data contoh (`is_contoh = true`) | Ya | Tidak (403) |

---

## 5. Fasilitas Impor Data Referensi *(Baru)*

*(Keputusan format: menggunakan CSV UTF-8 dengan deteksi pemisah `,` atau `;` serta templat `.csv` yang dapat diunduh langsung dari antarmuka Admin, agar kompatibel dengan Excel/Google Sheets tanpa ketergantungan pustaka biner berat.)*

1. **Impor Referensi Mata Pelajaran (`/admin/mapel` -> `POST /api/admin/mapel/import`)**:
   - Kolom wajib CSV: `kode_mapel`, `nama_mapel`; opsional: `kelompok`, `aktif`.
   - Validasi per baris: tidak kosong, tidak ada duplikasi `kode_mapel` atau `nama_mapel` (case-insensitive) baik di dalam berkas maupun terhadap data yang sudah ada di tabel `mata_pelajaran` (opsi mode: *Tolak duplikat* atau *Perbarui nama/kelompok jika kode sudah ada*, default *Tolak duplikat* agar tidak menimpa data resmi tanpa sengaja).
2. **Impor Program Studi (`/admin/prodi` -> `POST /api/admin/prodi/import`)**:
   - Kolom wajib CSV: `kode_prodi`, `nama_prodi`, `jenjang`, `fakultas`; opsional: `aktif`.
   - Validasi per baris: keunikan `kode_prodi`, kelengkapan kolom wajib.
3. **Pratinjau & Transaksi Atomik**:
   - UI menampilkan pratinjau baris yang terbaca beserta status valid/error sebelum tombol **Konfirmasi Impor** ditekan.
   - Server menjalankan impor dalam **satu transaksi database**: jika ada baris tidak valid, seluruh batch ditolak dengan laporan nomor baris dan alasan kesalahan berbahasa Indonesia. Jika berhasil, seluruh data tersimpan dan dicatat pada `log_perubahan` (`aksi = 'IMPOR'`).

---

## 6. Aturan Validasi Bobot & Pemetaan

1. **Mata Pelajaran Referensi**:
   - Pilihan Mapel 1 dan Mapel 2 hanya dimuat dari tabel `mata_pelajaran` (dengan status `aktif = true`).
   - Pengelola wajib memilih 1 (Mapel 1) atau 2 (Mapel 1 & Mapel 2) mata pelajaran.
   - `kode_mapel_2` tidak boleh sama dengan `kode_mapel_1` (dicegah langsung di dropdown UI, validator shared, endpoint API, dan CHECK constraint DB).
2. **Presisi Dua Desimal & Total 100,00%**:
   - Setiap bobot (`bobot_mapel_1`, `bobot_mapel_2`, `bobot_prestasi`) harus berada dalam rentang `0.00` hingga `100.00`.
   - Input dengan lebih dari 2 angka di belakang koma (misal `33.333`) **ditolak** dengan pesan validasi yang jelas; tidak pernah dibulatkan diam-diam.
   - Bila hanya 1 mata pelajaran dipilih (`kode_mapel_2` kosong), kolom input Bobot Mapel 2 di UI otomatis terkunci ke `0,00` dan di server wajib bernilai `0.00`.
   - Formulir menampilkan penjumlahan langsung (*live total*) beserta selisih jika belum tepat `100,00%`.
   - Penyimpanan atau pengaktifan ditolak bila `bobot_mapel_1 + bobot_mapel_2 + bobot_prestasi != 100.00`.

---

## 7. Rancangan Antarmuka Pengguna (Bahasa Indonesia, Responsif)

1. **Halaman Masuk (`/masuk`)**:
   - Panel sederhana terpusat: formulir NIP + pilihan **Kata Sandi** atau **PIN**, serta pemisah **"atau"** diikuti tombol **Masuk dengan Google** (dengan keterangan bahwa akun Google seperti `@gmail.com` harus sudah terdaftar di tabel `pengguna`).
   - Banner pesan kesalahan yang jelas (tanpa membocorkan apakah NIP terdaftar pada percobaan gagal).
   - Tidak ada tautan pendaftaran mandiri.

2. **Daftar Pemetaan (`/`)**:
   - Header menampilkan nama pengguna aktif, peran (`Administrator` / `Pengelola`), navigasi sesuai peran, dan tombol Keluar.
   - Banner peringatan jelas jika terdapat **Data Contoh** (`is_contoh = true`), serta badge **`DATA CONTOH`** pada baris terkait agar terpisah dari data resmi.
   - Kontrol pencarian teks bebas (nama/kode prodi, nama/kode mapel) + dropdown filter **Program Studi**, **Mata Pelajaran**, dan **Status (`Semua` / `Aktif` / `Nonaktif`)**.
   - Tabel responsif (berubah menjadi tata letak kartu rapi di layar sempit) dengan kolom:
     - Program Studi (Kode, Jenjang, Nama, Fakultas)
     - Mata Pelajaran 1 (Kode & Nama + Bobot %)
     - Mata Pelajaran 2 (Kode & Nama + Bobot %, atau tanda `— (0,00%)`)
     - Bobot Prestasi (%)
     - Status (`Aktif` / `Nonaktif` + tombol ubah status cepat)
     - Pembuat & Waktu Perubahan terakhir
     - Aksi (`Ubah`, `Hapus`, `Riwayat`)
   - Modal konfirmasi sebelum menghapus pemetaan dan notifikasi toast jelas setelah simpan/perbarui/hapus/ubah status.

3. **Formulir Pemetaan Terpandu (`/pemetaan/baru` & `/pemetaan/:id/ubah`)**:
   - Langkah visual terstruktur dalam satu halaman:
     - **Langkah 1**: Pilih Program Studi.
     - **Langkah 2**: Pilih Mata Pelajaran 1 (wajib) dan Mata Pelajaran 2 (opsional, dari tabel referensi, mencegah duplikasi).
     - **Langkah 3**: Atur bobot Mapel 1, Mapel 2 (terkunci `0,00` jika 1 mapel), dan Prestasi dengan indikator jumlah bobot langsung (*live sum*).
     - **Langkah 4**: **Ringkasan Pemetaan** — menampilkan ulang seluruh pilihan, total `100,00%`, dan status (`Aktif`/`Nonaktif`) untuk diperiksa sebelum tombol **Simpan Pemetaan** dapat ditekan.

4. **Panel Administrator (`/admin/prodi`, `/admin/mapel`, `/admin/pengguna`) & Log Historis (`/riwayat`)**:
   - Manajemen CRUD + **Impor CSV (Pratinjau, Validasi, Unduh Templat)** untuk `program_studi` dan `mata_pelajaran`.
   - Manajemen CRUD untuk `pengguna` (NIP, `email` Google seperti `@gmail.com`, nama, peran, setel/ubah kata sandi & PIN, aktif/nonaktif akun, serta tombol bersihkan seluruh data contoh).
   - Halaman **Log Historis Perubahan**: filter berdasarkan tabel target, aksi, atau kata kunci; menampilkan pelaku, waktu perubahan, dan rincian perubahan (`Kolom | Nilai Sebelum | Nilai Sesudah`).

---

## 8. Data Contoh untuk Pratinjau

- Data contoh hanya disisipkan melalui skrip/mode *seed* eksplisit (`seed_contoh.sql` atau flag CLI backend `--seed-contoh`), **seluruhnya bertanda `is_contoh = TRUE`**.
- Meliputi akun pratinjau contoh (1 Administrator, 1 Pengelola dengan NIP, kata sandi, PIN, dan email contoh seperti `admin.contoh@gmail.com` & `pengelola.contoh@gmail.com`), beberapa mata pelajaran referensi contoh, beberapa program studi contoh, dan beberapa pemetaan contoh.
- Seluruh data contoh diberi lencana visual **`DATA CONTOH`** di UI dan dapat dihapus bersih oleh administrator dalam satu aksi sebelum data resmi digunakan.

---

## 9. Strategi Pengujian

1. **Unit & Integrasi Rust (`cargo test`)**:
   - Pengujian aturan desimal eksak di `crates/shared`: rentang `0.00–100.00`, penolakan 3 angka di belakang koma (`33.333`), penolakan total `99.99` / `100.01`, penolakan Mapel 1 == Mapel 2, kewajiban Mapel 2 = `0.00` jika hanya 1 mapel, validasi format `email` (menerima `@gmail.com` dan domain valid lainnya, menolak format tidak valid), serta parser & validator CSV referensi.
   - Pengujian handler & RBAC di `crates/backend`: login NIP+sandi, login NIP+PIN, lockout setelah 5 gagal, validasi callback PKCE Supabase Google (akun `@gmail.com` terdaftar & aktif -> sukses, belum terdaftar atau nonaktif -> ditolak), penolakan peran `pengelola` pada endpoint admin/impor, impor atomik CSV, dan pencatatan `log_perubahan`.

2. **End-to-End Playwright**:
   - Menjalankan aplikasi penuh (server Axum + bundel WASM hasil `trunk build` terhubung ke database uji) dan memverifikasi dengan Playwright:
     - Masuk dengan NIP + Kata Sandi dan NIP + PIN, kegagalan login & tanpa pendaftaran mandiri, serta skenario callback Supabase Google (akun `@gmail.com` terdaftar berhasil vs belum terdaftar/nonaktif ditolak).
     - Pembatasan menu & akses peran `pengelola` vs `administrator`.
     - Impor CSV referensi Mata Pelajaran & Program Studi (berhasil maupun pesan error saat baris tidak valid).
     - Alur penuh formulir pemetaan: penghitung *live sum*, validasi presisi desimal, pencegahan mapel kembar, Mapel 2 terkunci `0,00` saat 1 mapel, pratinjau ringkasan sebelum simpan, notifikasi sukses, pencarian & filter prodi/mapel, toggle status aktif/nonaktif, konfirmasi hapus, dan verifikasi **Log Historis Perubahan** menampilkan detail field yang diubah beserta waktunya.
     - Pemeriksaan tata letak responsif pada viewport desktop dan mobile.
