# Rencana Implementasi: Aplikasi Pemetaan Mata Pelajaran & Bobot Penilaian SNBP (`snpmb`)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Membangun aplikasi web berbahasa Indonesia berbasis **Rust WebAssembly** (Leptos + Trunk) dan **server Rust** (Axum) yang terhubung ke database **Supabase (`snpmb`)** untuk memetakan program studi dengan 1–2 mata pelajaran rapor SMA/SMK serta 3 komponen bobot penilaian presisi 2 desimal, lengkap dengan autentikasi NIP (Kata Sandi/PIN) dan Google (via Supabase Auth PKCE, tanpa kunci Workspace; mendukung `@gmail.com` dan email lain yang terdaftar serta aktif di tabel `pengguna`), impor referensi CSV, penandaan data contoh, log historis perubahan, dan pengujian Playwright.

**Architecture:** Workspace Cargo terdiri atas tiga *crate*: `crates/shared` (DTO, validator `rust_decimal` 2 desimal, parser CSV), `crates/backend` (Axum API, koneksi PostgreSQL Supabase via `sqlx`, Argon2id, sesi `HttpOnly`, PKCE Google via Supabase Auth, RBAC, dan pencatatan transaksional `log_perubahan`), serta `crates/frontend` (SPA Leptos CSR dikompilasi ke WASM via Trunk dan dilayani oleh Axum). Seluruh skema 6 tabel dibuat melalui `migrations/001_init_snpmb.sql` dan konfigurasi proyek dimuat dari `.env`.

**Tech Stack:** Rust 1.98 (`cargo`, `wasm32-unknown-unknown`), Leptos 0.7 (CSR) + Trunk 0.21 + `gloo-net`, Axum 0.8 + Tokio + `sqlx` (PostgreSQL/TLS) + `argon2` + `rust_decimal` + `reqwest`, PostgreSQL / Supabase (`snpmb` & Supabase Auth PKCE), Playwright (`@playwright/test`).

**Spec:** [2026-12-02-pemetaan-mapel-snbp-design.md](file:///d:/PROJECTS/AI/SNBP/docs/superpowers/specs/2026-12-02-pemetaan-mapel-snbp-design.md)

## Global Constraints

- Bahasa antarmuka, pesan validasi, label, dan notifikasi seluruhnya **bahasa Indonesia**, responsif untuk desktop dan layar seluler.
- Tidak ada fitur pendaftaran mandiri (*self-registration*); pengguna hanya dibuat oleh `administrator`.
- Login mendukung dua jalur terproteksi: **NIP + (Kata Sandi atau PIN)** dengan lockout setelah 5 gagal berturut-turut, serta **Supabase Auth (Google Provider)** tanpa kunci Google Workspace yang mewajibkan email terverifikasi (seperti `@gmail.com` maupun domain valid lain) dan cocok dengan baris aktif di tabel `pengguna`.
- Daftar mata pelajaran bersumber tunggal dari tabel referensi `mata_pelajaran` (tidak ada duplikasi; Mapel 1 dan Mapel 2 pada satu pemetaan tidak boleh sama).
- Tiga komponen bobot (`bobot_mapel_1`, `bobot_mapel_2`, `bobot_prestasi`) bertipe desimal eksak skala 2 (`0.00`–`100.00`, `NUMERIC(5,2)` / `rust_decimal::Decimal`), jumlah wajib tepat `100.00`, dilarang membulatkan diam-diam, dan jika Mapel 2 kosong maka `bobot_mapel_2 = 0.00`.
- Setiap mutasi data (`TAMBAH`, `UBAH`, `HAPUS`, `UBAH_STATUS`, `IMPOR`) wajib mencatat pelaku, waktu, dan rincian perubahan ke `log_perubahan` dalam satu transaksi database.
- Data contoh pratinjau wajib bertanda `is_contoh = TRUE`, diberi lencana visual `DATA CONTOH`, dan dipisahkan dari data resmi.
- Kredensial `.env` (`DATABASE_URL`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`, `SESSION_SECRET`) tidak pernah masuk ke bundel WebAssembly klien.

## Review Focus

1. **Input bobot >2 angka di belakang koma atau pemisah koma Indonesia (`"33,333"` vs `"50,5"`)**: `"33,333"` wajib ditolak dengan pesan error validasi (bukan dibulatkan diam-diam), sementara `"50,5"` diterima sebagai `50.50` — diuji pada Task 2 (`test_tolak_lebih_dari_dua_desimal_dan_terima_koma_indonesia`) dan Task 11 (Playwright).
2. **Pengosongan Mata Pelajaran 2 saat `bobot_mapel_2 > 0`**: Mengubah Mapel 2 menjadi kosong wajib mengunci dan mengatur ulang `bobot_mapel_2` ke `0,00` di UI dan menolak payload `bobot_mapel_2 != 0.00` di server — diuji pada Task 2 (`test_satu_mapel_wajib_bobot_mapel_2_nol`), Task 6 (`test_api_tolak_bobot_mapel_2_non_nol_jika_satu_mapel`), dan Task 9/11.
3. **Akun Google (`@gmail.com` / lainnya) yang lolos autentikasi Supabase tetapi belum terdaftar / nonaktif di `pengguna`**: Callback `/api/auth/google/callback` wajib menolak dengan status `403`/`redirect error`, tanpa membuat baris di `pengguna` atau menerbitkan sesi — diuji pada Task 5 (`test_google_callback_izinkan_gmail_terdaftar_dan_tolak_belum_terdaftar`) dan Task 11.
4. **Impor CSV berbahasa/Excel Indonesia (BOM UTF-8 + pemisah `;`) dan rollback atomik saat ada 1 baris gagal**: Parser menerima BOM + `;`, dan kegagalan baris ke-N membatalkan seluruh transaksi impor sehingga tidak ada baris parsial tersimpan — diuji pada Task 3 (`test_parse_csv_bom_dan_titik_koma`) dan Task 7 (`test_impor_mapel_rollback_jika_satu_baris_duplikat`).
5. **Pengelola mengakses endpoint Admin atau memakai sesi kedaluwarsa/dicabut**: Server wajib mengembalikan `403 Forbidden` (untuk peran `pengelola`) atau `401 Unauthorized` (untuk sesi tidak valid/dicabut) tanpa menulis `log_perubahan` — diuji pada Task 5 (`test_rbac_tolak_pengelola_pada_endpoint_admin`) dan Task 11 (Playwright).

---

## Struktur Berkas Proyek

```text
d:\PROJECTS\AI\SNBP\
├── .env.example
├── .gitignore
├── Cargo.toml
├── migrations/
│   ├── 001_init_snpmb.sql
│   └── seed_contoh.sql
├── crates/
│   ├── shared/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── models.rs
│   │       ├── validation.rs
│   │       └── csv_import.rs
│   ├── backend/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── config.rs
│   │       ├── db.rs
│   │       ├── error.rs
│   │       ├── auth.rs
│   │       ├── audit.rs
│   │       └── routes/
│   │           ├── mod.rs
│   │           ├── auth.rs
│   │           ├── pemetaan.rs
│   │           ├── referensi.rs
│   │           ├── pengguna.rs
│   │           └── riwayat.rs
│   │   └── tests/
│   │       └── api_integration.rs
│   └── frontend/
│       ├── Cargo.toml
│       ├── Trunk.toml
│       ├── index.html
│       ├── styles/app.css
│       └── src/
│           ├── main.rs
│           ├── api.rs
│           ├── state.rs
│           ├── components/
│           │   ├── mod.rs
│           │   ├── navbar.rs
│           │   ├── badge_contoh.rs
│           │   └── modal_konfirmasi.rs
│           └── pages/
│               ├── mod.rs
│               ├── login.rs
│               ├── pemetaan_list.rs
│               ├── pemetaan_form.rs
│               ├── admin_prodi.rs
│               ├── admin_mapel.rs
│               ├── admin_pengguna.rs
│               └── riwayat.rs
└── tests/
    └── playwright/
        ├── package.json
        ├── playwright.config.ts
        └── e2e.spec.ts
```

---

### Task 1: Inisialisasi Workspace Git/Cargo, Konfigurasi `.env`, dan Migrasi SQL `snpmb`

**Files:**
- Create: `.gitignore`, `.env.example`, `Cargo.toml`
- Create: `migrations/001_init_snpmb.sql`, `migrations/seed_contoh.sql`
- Create: `crates/shared/Cargo.toml`, `crates/shared/src/lib.rs`

**Interfaces:**
- Produces: Cargo workspace root (`shared`, `backend`, `frontend` — sementara `shared` aktif lebih dulu sebelum crate lain dibuat di task berikutnya), skema 6 tabel PostgreSQL (`pengguna`, `mata_pelajaran`, `program_studi`, `pemetaan_mapel`, `sesi_pengguna`, `log_perubahan`) dengan seluruh constraint DB dari Bagian 3 Spec, dan template `.env.example`.

- [ ] **Step 1: Inisialisasi repo Git, `.gitignore`, `.env.example`, dan root `Cargo.toml`**

Buat `.gitignore` (mengabaikan `.env`, `target/`, `crates/frontend/dist/`, `node_modules/`, `tests/playwright/test-results/`, `tests/playwright/playwright-report/`).
Buat `.env.example` dengan variabel: `DATABASE_URL`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`, `SUPABASE_DB_SCHEMA=public`, `APP_BASE_URL=http://127.0.0.1:8080`, `SESSION_SECRET`, `ALLOW_MOCK_OAUTH=false`, `PORT=8080`.
Buat root `Cargo.toml` (`resolver = "2"`, workspace dependencies: `serde`, `serde_json`, `rust_decimal` dengan fitur `serde`, `chrono`, `uuid`).

- [ ] **Step 2: Tulis `migrations/001_init_snpmb.sql`**

Sertakan `CREATE EXTENSION IF NOT EXISTS pgcrypto;` dan keenam tabel (`pengguna`, `mata_pelajaran`, `program_studi`, `pemetaan_mapel`, `sesi_pengguna`, `log_perubahan`) dengan constraint DB persis seperti Bagian 3 Spec (termasuk regex format email valid pada kolom `email` tanpa kunci domain, `metode_login` mendukung `'google'`, indeks unik `LOWER(TRIM(nama_mapel))`, `kode_mapel_2 <> kode_mapel_1`, `kode_mapel_2 IS NOT NULL OR bobot_mapel_2 = 0.00`, `(bobot_mapel_1 + bobot_mapel_2 + bobot_prestasi) = 100.00`, dan kolom `is_contoh BOOLEAN NOT NULL DEFAULT FALSE`).

- [ ] **Step 3: Tulis `migrations/seed_contoh.sql`**

Sisipkan data contoh pratinjau yang seluruhnya bertanda `is_contoh = TRUE`:
- 2 akun contoh di `pengguna`: Administrator (`nip = '198001012005011001'`, `email = 'admin.contoh@gmail.com'`, sandi `AdminContoh#2026`, PIN `123456`) dan Pengelola (`nip = '199005152018032002'`, `email = 'pengelola.contoh@gmail.com'`, sandi `Pengelola#2026`, PIN `654321`) menggunakan hash Argon2id valid (atau disisipkan lewat helper CLI `--seed-contoh` di backend agar hash selalu sinkron dengan generator Argon2id crate).
- 6 mata pelajaran contoh (`MAT-L`, `FIS`, `KIM`, `BIO`, `EKO`, `BING`), 4 program studi contoh (`TI-S1`, `SI-S1`, `MAN-S1`, `KED-S1`), dan 2 pemetaan contoh dengan total bobot `100.00`.

- [ ] **Step 4: Verifikasi workspace Cargo awal**

Buat kerangka `crates/shared/Cargo.toml` dan `crates/shared/src/lib.rs`, jalankan `cargo check -p shared`.
Expected: exit code 0 tanpa error.

- [ ] **Step 5: Commit**

```bash
git init
git add .gitignore .env.example Cargo.toml migrations/ crates/shared/
git commit -m "chore: initialize workspace, env template, and snpmb SQL schema"
```

---

### Task 2: Model Domain & Validator Presisi Dua Desimal (`crates/shared`)

**Files:**
- Create: `crates/shared/src/models.rs`, `crates/shared/src/validation.rs`
- Modify: `crates/shared/src/lib.rs`

**Interfaces:**
- Produces:
  - `Peran` (`Administrator`, `Pengelola`), `StatusPemetaan` (`Aktif`, `Nonaktif`), `MetodeLogin` (`NipSandi`, `NipPin`, `Google`), `AksiLog` (`Tambah`, `Ubah`, `Hapus`, `UbahStatus`, `Impor`)
  - DTO: `PenggunaRingkas`, `LoginNipRequest`, `PemetaanInput`, `PemetaanDto`, `ProgramStudiInput`, `ProgramStudiDto`, `MataPelajaranInput`, `MataPelajaranDto`, `PenggunaInput`, `PenggunaDto`, `LogPerubahanDto`, `PerubahanKolom`
  - `pub fn parse_bobot_desimal(raw: &str) -> Result<Decimal, String>`
  - `pub fn format_bobot_id(val: Decimal) -> String`
  - `pub fn hitung_total_bobot(b1: Decimal, b2: Decimal, bp: Decimal) -> Decimal`
  - `pub fn validasi_pemetaan(input: &PemetaanInput) -> Result<PemetaanTervalidasi, Vec<String>>`
  - `pub fn validasi_email(email: &str) -> Result<String, String>`
  - `pub fn validasi_nip(nip: &str) -> Result<String, String>`
  - `pub fn validasi_pin(pin: &str) -> Result<String, String>`

- [ ] **Step 1: Tulis unit test gagal di `crates/shared/src/validation.rs`**

Tulis test:
- `test_tolak_lebih_dari_dua_desimal_dan_terima_koma_indonesia`: `"33,333"` dan `"33.333"` -> `Err`; `"50,5"` -> `Ok(50.50)`; `"100,00"` -> `Ok(100.00)`; `"-0.01"` & `"100.01"` -> `Err`.
- `test_satu_mapel_wajib_bobot_mapel_2_nol`: `kode_mapel_2: None`, `bobot_mapel_2: "10.00"` -> `Err`; `bobot_mapel_1: "70.00"`, `bobot_mapel_2: "0.00"`, `bobot_prestasi: "30.00"` -> `Ok`.
- `test_tolak_mapel_sama_dan_jumlah_tidak_tepat_100`: `kode_mapel_1 == kode_mapel_2` -> `Err`; jumlah `99.99` atau `100.01` -> `Err`.
- `test_validasi_email_dan_nip_pin`: `"budi@gmail.com"` -> `Ok`; `"budi@untan.ac.id"` -> `Ok`; `"bukan-email"` -> `Err`; PIN non-6-digit -> `Err`.

- [ ] **Step 2: Jalankan test untuk memverifikasi gagal**

Run: `cargo test -p shared`
Expected: FAIL (modul/fungsi belum ada).

- [ ] **Step 3: Implementasikan `models.rs` dan `validation.rs`**

Implementasikan DTO yang serializable (`Serialize`, `Deserialize`, `Clone`, `PartialEq`) dan fungsi validasi eksak berbasis `rust_decimal::Decimal` (`scale() <= 2`, normalisasi koma `,` -> titik `.`, tanpa pembulatan, pesan kesalahan berbahasa Indonesia yang jelas).

- [ ] **Step 4: Jalankan test untuk memastikan seluruhnya lulus**

Run: `cargo test -p shared`
Expected: PASS (semua unit test lulus).

- [ ] **Step 5: Commit**

```bash
git add crates/shared/
git commit -m "feat(shared): add domain models and exact 2-decimal validation"
```

---

### Task 3: Parser & Validator Impor CSV Referensi (`crates/shared`)

**Files:**
- Create: `crates/shared/src/csv_import.rs`
- Modify: `crates/shared/src/lib.rs`, `crates/shared/src/models.rs`

**Interfaces:**
- Consumes: `MataPelajaranInput`, `ProgramStudiInput` dari `models.rs`
- Produces:
  - `pub struct HasilParseCsv<T> { pub valid: Vec<T>, pub galat: Vec<GalatBarisCsv> }`
  - `pub struct GalatBarisCsv { pub nomor_baris: usize, pub pesan: String }`
  - `pub fn parse_csv_mata_pelajaran(isi: &str) -> HasilParseCsv<MataPelajaranInput>`
  - `pub fn parse_csv_program_studi(isi: &str) -> HasilParseCsv<ProgramStudiInput>`
  - `pub fn templat_csv_mata_pelajaran() -> &'static str`
  - `pub fn templat_csv_program_studi() -> &'static str`

- [ ] **Step 1: Tulis unit test gagal di `crates/shared/src/csv_import.rs`**

Tulis test:
- `test_parse_csv_bom_dan_titik_koma`: input diawali `\u{feff}` dengan pemisah `;` untuk `mata_pelajaran` dan `program_studi` menghasilkan baris valid lengkap.
- `test_deteksi_duplikat_dalam_csv_dan_kolom_kosong`: kode/nama mapel kembar di baris berbeda dan kolom wajib kosong dilaporkan pada `galat` beserta `nomor_baris` yang tepat.

- [ ] **Step 2: Jalankan test untuk memverifikasi gagal**

Run: `cargo test -p shared csv_import`
Expected: FAIL.

- [ ] **Step 3: Implementasikan `crates/shared/src/csv_import.rs`**

Gunakan crate `csv` (atau parser CSV ringan kompatibel kutip ganda + deteksi otomatis `,` vs `;` di header setelah strip UTF-8 BOM), validasi header wajib, deteksi duplikat intra-berkas, dan kembalikan pesan galat berbahasa Indonesia.

- [ ] **Step 4: Jalankan test untuk memastikan lulus**

Run: `cargo test -p shared`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/shared/
git commit -m "feat(shared): add UTF-8 CSV parser and validator for reference imports"
```

---

### Task 4: Kerangka Backend Axum, Koneksi PostgreSQL Supabase `snpmb`, & Audit Trail (`crates/backend`)

**Files:**
- Create: `crates/backend/Cargo.toml`, `crates/backend/src/main.rs`, `crates/backend/src/config.rs`, `crates/backend/src/db.rs`, `crates/backend/src/error.rs`, `crates/backend/src/audit.rs`
- Modify: `Cargo.toml`

**Interfaces:**
- Consumes: `AksiLog`, `PerubahanKolom`, `shared` DTOs
- Produces:
  - `AppState { pool: PgPool, config: AppConfig, http: reqwest::Client }`
  - `AppError` (konversi terstruktur ke JSON `{ "pesan": String, "rincian": Vec<String> }` dengan HTTP status tepat)
  - `pub async fn jalankan_migrasi(pool: &PgPool, schema: &str) -> Result<(), sqlx::Error>`
  - `pub async fn seed_data_contoh(pool: &PgPool) -> Result<(), anyhow::Error>`
  - `pub fn hitung_perubahan(sebelum: &Value, sesudah: &Value, label_map: &[(&str, &str)]) -> Vec<PerubahanKolom>`
  - `pub async fn catat_log_perubahan(tx: &mut Transaction<'_, Postgres>, params: CatatLogParams<'_>) -> Result<(), sqlx::Error>`

- [ ] **Step 1: Tulis unit test untuk `hitung_perubahan` dan setup crate `crates/backend`**

Di `crates/backend/src/audit.rs`, tulis test `test_hitung_perubahan_mencatat_field_berubah_saja` yang membandingkan JSON sebelum/sesudah pemetaan dan memastikan hanya field yang berubah (mis. `bobot_mapel_1`, `bobot_prestasi`, `status`) yang masuk dengan label Indonesia yang benar.

- [ ] **Step 2: Jalankan test untuk memverifikasi gagal**

Run: `cargo test -p backend audit`
Expected: FAIL.

- [ ] **Step 3: Implementasikan `config.rs`, `db.rs`, `error.rs`, `audit.rs`, dan CLI `--migrate` / `--seed-contoh` di `main.rs`**

Konfigurasikan `PgPoolOptions` dengan `after_connect` menjalankan `SET search_path TO <SUPABASE_DB_SCHEMA>, public` agar skema `snpmb` maupun `public` didukung mulus lewat `.env`. Implementasikan `seed_data_contoh` yang mengisi akun contoh (Argon2id hash untuk kata sandi & PIN) beserta referensi & pemetaan contoh (`is_contoh = TRUE`) secara idempoten.

- [ ] **Step 4: Jalankan test dan cek kompilasi**

Run: `cargo test -p backend audit`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/backend/
git commit -m "feat(backend): add Supabase db pool, config, audit logger, and seed CLI"
```

---

### Task 5: Autentikasi NIP (Sandi/PIN), Supabase Auth PKCE Google (`@gmail.com` / Umum), & RBAC (`crates/backend`)

**Files:**
- Create: `crates/backend/src/auth.rs`, `crates/backend/src/routes/mod.rs`, `crates/backend/src/routes/auth.rs`
- Test: `crates/backend/tests/api_integration.rs`

**Interfaces:**
- Consumes: `AppState`, `LoginNipRequest`, `PenggunaRingkas`, `Peran`, `MetodeLogin`, `validasi_email`, `validasi_nip`, `validasi_pin`
- Produces:
  - Extractor Axum: `PenggunaTerautentikasi(pub PenggunaRingkas)` (401 jika tidak valid/kedaluwarsa) dan `HanyaAdmin(pub PenggunaRingkas)` (403 jika bukan `Administrator`)
  - Routes: `POST /api/auth/login-nip`, `GET /api/auth/google`, `GET /api/auth/google/callback`, `POST /api/auth/logout`, `GET /api/auth/me`
  - Tidak ada endpoint pendaftaran mandiri.

- [ ] **Step 1: Tulis test integrasi untuk auth & RBAC di `crates/backend/tests/api_integration.rs`**

Tulis test (dijalankan terhadap DB uji bila `DATABASE_URL` tersedia atau skip terkendali jika tidak — dan kita pastikan dijalankan terhadap DB uji aktif!):
- `test_login_nip_sandi_dan_pin_berhasil_serta_lockout_5_gagal`: login dengan NIP + Kata Sandi sukses; login dengan NIP + PIN sukses; 5 kali salah -> akun terkunci (`429`/`423`).
- `test_google_callback_izinkan_gmail_terdaftar_dan_tolak_belum_terdaftar`: mock token Supabase Auth dengan `email = "baru@gmail.com"` (tidak di tabel `pengguna`) -> ditolak; akun nonaktif -> ditolak; `email = "pengelola.contoh@gmail.com"` (aktif di `pengguna`) -> sukses & terbit sesi `HttpOnly`.
- `test_rbac_tolak_pengelola_pada_endpoint_admin`: sesi `pengelola` memanggil `GET /api/admin/pengguna` -> `403 Forbidden`.

- [ ] **Step 2: Jalankan test untuk memverifikasi gagal**

Run: `cargo test -p backend --test api_integration`
Expected: FAIL.

- [ ] **Step 3: Implementasikan `crates/backend/src/auth.rs` dan `crates/backend/src/routes/auth.rs`**

Implementasikan:
- Hashing & verifikasi Argon2id untuk kata sandi & PIN.
- Token sesi acak 32-byte (base64url) dalam cookie `HttpOnly; SameSite=Lax; Path=/`, tersimpan ter-hash SHA-256 di `sesi_pengguna`.
- PKCE S256 untuk Supabase Auth Google Provider (`SUPABASE_URL/auth/v1/authorize?provider=google...`, tanpa parameter `hd=untan.ac.id`, tukar `code` di `/auth/v1/token?grant_type=pkce`, cek `/auth/v1/user`), plus mode `ALLOW_MOCK_OAUTH=true` (khusus pengujian terotomatisasi lokal via query/header mock deterministik tanpa mengekspos di produksi).

- [ ] **Step 4: Jalankan test untuk memverifikasi lulus**

Run: `cargo test -p backend`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/backend/
git commit -m "feat(backend): implement NIP password/PIN auth, Supabase Google PKCE, and RBAC"
```

---

### Task 6: API CRUD Pemetaan, Pencarian/Filter, Status, & Log Historis (`crates/backend`)

**Files:**
- Create: `crates/backend/src/routes/pemetaan.rs`, `crates/backend/src/routes/riwayat.rs`
- Modify: `crates/backend/src/routes/mod.rs`, `crates/backend/tests/api_integration.rs`

**Interfaces:**
- Consumes: `PenggunaTerautentikasi`, `validasi_pemetaan`, `catat_log_perubahan`, `hitung_perubahan`
- Produces:
  - `GET /api/pemetaan` (query params: `q`, `program_studi_id`, `kode_mapel`, `status`) -> `Vec<PemetaanDto>`
  - `GET /api/pemetaan/:id` -> `PemetaanDto`
  - `POST /api/pemetaan` -> `201 PemetaanDto`
  - `PUT /api/pemetaan/:id` -> `200 PemetaanDto`
  - `PATCH /api/pemetaan/:id/status` -> `200 PemetaanDto`
  - `DELETE /api/pemetaan/:id` -> `204`
  - `GET /api/riwayat` (query params: `tabel_target`, `aksi`, `q`; `pengelola` hanya melihat log `pemetaan_mapel`, `administrator` melihat semua) -> `Vec<LogPerubahanDto>`

- [ ] **Step 1: Tambah test integrasi di `crates/backend/tests/api_integration.rs`**

Tulis test:
- `test_crud_pemetaan_pencarian_filter_dan_riwayat`: buat pemetaan, cari dengan `q` dan filter `kode_mapel`/`status`, ubah bobot, toggle status `nonaktif` -> `aktif`, verifikasi `log_perubahan` mencatat `TAMBAH`, `UBAH`, `UBAH_STATUS` lengkap dengan `daftar_perubahan` dan `waktu_perubahan`, lalu hapus & cek `HAPUS` tercatat.
- `test_api_tolak_bobot_mapel_2_non_nol_jika_satu_mapel`: `POST /api/pemetaan` dengan `kode_mapel_2: None` dan `bobot_mapel_2: "10.00"` -> `422`/`400`.
- `test_api_tolak_mapel_duplikat_dan_mapel_non_referensi`: `kode_mapel_1 == kode_mapel_2` atau `kode_mapel` tidak ada di `mata_pelajaran` -> ditolak.

- [ ] **Step 2: Jalankan test untuk memverifikasi gagal**

Run: `cargo test -p backend --test api_integration`
Expected: FAIL.

- [ ] **Step 3: Implementasikan `routes/pemetaan.rs` dan `routes/riwayat.rs`**

Pastikan setiap mutasi berjalan dalam `pool.begin()` transaksi, memeriksa referensi `program_studi` dan `mata_pelajaran` aktif, mengatur `dibuat_oleh`/`diubah_oleh` dan `diubah_pada = now()`, dan menulis entri `log_perubahan` secara atomik sebelum commit.

- [ ] **Step 4: Jalankan test untuk memverifikasi lulus**

Run: `cargo test -p backend`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/backend/
git commit -m "feat(backend): add mapping CRUD, filtering, status toggle, and audit history API"
```

---

### Task 7: API Referensi, Impor CSV Atomik, Manajemen Pengguna, & Pembersihan Data Contoh (`crates/backend`)

**Files:**
- Create: `crates/backend/src/routes/referensi.rs`, `crates/backend/src/routes/pengguna.rs`
- Modify: `crates/backend/src/routes/mod.rs`, `crates/backend/tests/api_integration.rs`

**Interfaces:**
- Consumes: `HanyaAdmin`, `PenggunaTerautentikasi`, `parse_csv_mata_pelajaran`, `parse_csv_program_studi`, `catat_log_perubahan`
- Produces:
  - Read (semua pengguna login): `GET /api/referensi/prodi`, `GET /api/referensi/mapel`
  - Admin CRUD Prodi & Mapel: `POST/PUT/DELETE /api/admin/prodi`, `POST/PUT/DELETE /api/admin/mapel`
  - Admin Impor & Templat CSV: `POST /api/admin/prodi/import`, `POST /api/admin/mapel/import`, `GET /api/admin/prodi/template.csv`, `GET /api/admin/mapel/template.csv`
  - Admin Pengguna: `GET/POST/PUT /api/admin/pengguna`, `DELETE /api/admin/data-contoh`

- [ ] **Step 1: Tambah test integrasi di `crates/backend/tests/api_integration.rs`**

Tulis test:
- `test_impor_mapel_rollback_jika_satu_baris_duplikat`: impor CSV dengan baris 1 valid dan baris 2 ber-`kode_mapel` duplikat -> status `422`, baris 1 **tidak masuk** ke tabel `mata_pelajaran`.
- `test_impor_prodi_dan_mapel_sukses_tercatat_di_log`: impor CSV valid -> data masuk dan `log_perubahan` mencatat aksi `IMPOR`.
- `test_admin_kelola_pengguna_dan_hapus_data_contoh`: buat pengguna baru dengan NIP + PIN + `@gmail.com`, login dengan pengguna baru tersebut, dan uji `DELETE /api/admin/data-contoh` menghapus baris `is_contoh = TRUE` tanpa menyentuh baris `is_contoh = FALSE`.

- [ ] **Step 2: Jalankan test untuk memverifikasi gagal**

Run: `cargo test -p backend --test api_integration`
Expected: FAIL.

- [ ] **Step 3: Implementasikan `routes/referensi.rs` dan `routes/pengguna.rs`**

Lengkapi semua endpoint dengan validasi RBAC `HanyaAdmin`, pesan error berbahasa Indonesia jika terjadi pelanggaran FK saat hapus referensi yang sedang dipakai pemetaan, transaksi atomik pada impor CSV, dan pencatatan `log_perubahan` (tanpa pernah menyimpan hash kata sandi/PIN ke `log_perubahan`!).

- [ ] **Step 4: Jalankan test untuk memverifikasi lulus**

Run: `cargo test -p backend`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/backend/
git commit -m "feat(backend): add reference CRUD, atomic CSV import, user management, and sample cleanup"
```

---

### Task 8: Fondasi Frontend Rust WebAssembly (Leptos + Trunk), Gaya Responsif, & Halaman Login (`crates/frontend`)

**Files:**
- Create: `crates/frontend/Cargo.toml`, `crates/frontend/Trunk.toml`, `crates/frontend/index.html`, `crates/frontend/styles/app.css`
- Create: `crates/frontend/src/main.rs`, `crates/frontend/src/api.rs`, `crates/frontend/src/state.rs`, `crates/frontend/src/components/mod.rs`, `crates/frontend/src/components/navbar.rs`, `crates/frontend/src/components/badge_contoh.rs`, `crates/frontend/src/components/modal_konfirmasi.rs`, `crates/frontend/src/pages/mod.rs`, `crates/frontend/src/pages/login.rs`
- Modify: `Cargo.toml`, `crates/backend/src/routes/mod.rs` (sajikan static files `dist/` dengan SPA fallback)

**Interfaces:**
- Consumes: `shared` DTOs & endpoints `/api/auth/*`
- Produces: aplikasi WASM SPA dengan navigasi berbasis peran, notifikasi toast global, komponen `ModalKonfirmasi`, `BadgeContoh`, dan halaman `/masuk` (NIP + Kata Sandi / PIN + Google `@gmail.com`, tanpa pendaftaran mandiri).

- [ ] **Step 1: Setup `crates/frontend` (Cargo.toml, Trunk.toml, index.html, app.css)**

Gunakan Leptos 0.7 (CSR) + `leptos_router` + `gloo-net` + `web-sys`. Jadikan [DESIGN.md](file:///d:/PROJECTS/AI/SNBP/DESIGN.md) sebagai sumber kebenaran token CSS (`--color-*`, tipografi `Plus Jakarta Sans` & `JetBrains Mono` dengan `tabular-nums`, radius `4px`/`8px`/`12px`/`9999px`, *Live Weight Meter*, *flat-by-default*, dan aturan responsif tabel menjadi kartu di `< 768px`) saat membangun `crates/frontend/styles/app.css`.

- [ ] **Step 2: Implementasikan `api.rs`, `state.rs`, komponen bersama, dan `pages/login.rs`**

Pastikan saat aplikasi memuat, `AppState` memanggil `/api/auth/me` untuk memeriksa sesi; jika `401`, arahkan ke `/masuk`. Pada `/masuk`, sediakan pilihan metode `Kata Sandi` atau `PIN` untuk login NIP, serta tombol `Masuk dengan Google` menuju `/api/auth/google`.

- [ ] **Step 3: Verifikasi build WASM dengan Trunk dan penyajian dari Axum**

Run: `trunk build` (di `crates/frontend`) dan `cargo check -p backend`
Expected: `crates/frontend/dist/` terbentuk dengan berkas `.wasm` dan `.js`, `cargo check -p backend` sukses.

- [ ] **Step 4: Commit**

```bash
git add Cargo.toml crates/frontend/ crates/backend/src/routes/mod.rs
git commit -m "feat(frontend): scaffold Leptos WASM app, responsive styling, and NIP/Google login page"
```

---

### Task 9: Halaman Daftar Pemetaan, Pencarian/Filter, & Formulir Pemetaan Terpandu (`crates/frontend`)

**Files:**
- Create: `crates/frontend/src/pages/pemetaan_list.rs`, `crates/frontend/src/pages/pemetaan_form.rs`
- Modify: `crates/frontend/src/pages/mod.rs`, `crates/frontend/src/main.rs`, `crates/frontend/src/api.rs`

**Interfaces:**
- Consumes: `/api/pemetaan*`, `/api/referensi/prodi`, `/api/referensi/mapel`, `validasi_pemetaan`, `parse_bobot_desimal`, `hitung_total_bobot`
- Produces:
  - `/` (`PemetaanListPage`): pencarian bebas, filter Program Studi, filter Mata Pelajaran, filter Status, banner & badge `DATA CONTOH`, tombol status `Aktifkan`/`Nonaktifkan`, konfirmasi hapus (`ModalKonfirmasi`), kolom lengkap sesuai Spec Bagian 7.2, dan toast notifikasi.
  - `/pemetaan/baru` & `/pemetaan/:id/ubah` (`PemetaanFormPage`): 4 langkah terpandu (Pilih Prodi -> Pilih 1–2 Mapel referensi tanpa duplikasi -> Atur 3 bobot dengan *live sum* & kunci otomatis Mapel 2 = `0,00` saat 1 mapel -> Pratinjau **Ringkasan Pemetaan** sebelum Simpan).

- [ ] **Step 1: Implementasikan `pemetaan_list.rs` dan integrasi API pemetaan di `api.rs`**

Sertakan tabel responsif + tampilan kartu seluler, tautan langsung ke `/riwayat`, dan konfirmasi penghapusan.

- [ ] **Step 2: Implementasikan `pemetaan_form.rs` dengan validasi langsung dan Ringkasan Pemetaan**

Pastikan dropdown Mapel 2 menonaktifkan/menyaring mapel yang sedang dipilih pada Mapel 1 (dan sebaliknya), input bobot memanggil `parse_bobot_desimal` langsung saat mengetik untuk menampilkan *live total* dan pesan kesalahan yang jelas (termasuk selisih kurang/lebih dari `100,00%`), mengunci Mapel 2 ke `0,00` jika hanya 1 mapel dipilih, dan membuka bagian/modal **Ringkasan Pemetaan** sebelum mengirim ke API.

- [ ] **Step 3: Verifikasi kompilasi WASM**

Run: `trunk build` (di `crates/frontend`)
Expected: Build berhasil tanpa warning/error kompilasi Rust/WASM.

- [ ] **Step 4: Commit**

```bash
git add crates/frontend/
git commit -m "feat(frontend): add mapping list with search/filters and 4-step guided mapping form"
```

---

### Task 10: Halaman Panel Administrator (Prodi, Mapel + Impor CSV, Pengguna) & Log Historis (`crates/frontend`)

**Files:**
- Create: `crates/frontend/src/pages/admin_prodi.rs`, `crates/frontend/src/pages/admin_mapel.rs`, `crates/frontend/src/pages/admin_pengguna.rs`, `crates/frontend/src/pages/riwayat.rs`
- Modify: `crates/frontend/src/pages/mod.rs`, `crates/frontend/src/main.rs`, `crates/frontend/src/api.rs`

**Interfaces:**
- Consumes: `/api/admin/*`, `/api/riwayat`, `parse_csv_mata_pelajaran`, `parse_csv_program_studi`
- Produces:
  - `/admin/prodi` & `/admin/mapel`: CRUD tabel referensi + panel **Impor CSV** (pilih berkas `.csv`, pratinjau validasi klien per baris, tombol unduh templat `.csv`, dan kirim transaksional ke server).
  - `/admin/pengguna`: CRUD pengguna (NIP, `email` Google seperti `@gmail.com`, nama, peran, kata sandi/PIN, status aktif) + tombol **Bersihkan Data Contoh (`DATA CONTOH`)** dengan modal konfirmasi.
  - `/riwayat`: tampilan **Log Historis Perubahan** dengan filter tabel target/aksi/pencarian dan detail kolom sebelum → sesudah.

- [ ] **Step 1: Implementasikan `admin_prodi.rs`, `admin_mapel.rs`, `admin_pengguna.rs`, dan `riwayat.rs`**

Pastikan rute `/admin/*` di frontend juga mengarahkan/menampilkan pesan akses ditolak jika pengguna berperan `pengelola` (sebagai pelapis UX di atas proteksi server `403`).

- [ ] **Step 2: Verifikasi build lengkap WASM & workspace Rust**

Run: `trunk build` (di `crates/frontend`) dan `cargo test --workspace`
Expected: `trunk build` sukses, seluruh test Rust `shared` dan `backend` lulus.

- [ ] **Step 3: Commit**

```bash
git add crates/frontend/
git commit -m "feat(frontend): add admin reference CRUD, CSV import, user management, and audit log UI"
```

---

### Task 11: Pengujian End-to-End Playwright Lengkap (`tests/playwright`)

**Files:**
- Create: `tests/playwright/package.json`, `tests/playwright/playwright.config.ts`, `tests/playwright/e2e.spec.ts`

**Interfaces:**
- Consumes: Server Axum berjalan bersama bundel WASM `crates/frontend/dist/` dan database Supabase `snpmb` (dengan data contoh/uji bersih).
- Produces: Suite Playwright terotomasi yang memverifikasi seluruh alur pengguna & review focus secara nyata di browser Chromium.

- [ ] **Step 1: Setup proyek Playwright di `tests/playwright`**

Buat `package.json` (`@playwright/test`) dan `playwright.config.ts` (menjalankan `webServer` Rust backend dengan `ALLOW_MOCK_OAUTH=true` pada port uji atau terhubung ke instance yang dijalankan, serta konfigurasi desktop & mobile viewport). Instal dependensi Playwright dan browser Chromium.

- [ ] **Step 2: Tulis skenario E2E menyeluruh di `tests/playwright/e2e.spec.ts`**

Sertakan uji:
1. Halaman login: tidak ada tautan daftar mandiri; login gagal ditolak; login NIP + Kata Sandi berhasil; login NIP + PIN berhasil; Google OAuth mock `pengelola.contoh@gmail.com` terdaftar berhasil, sedangkan `asing@gmail.com` tidak terdaftar ditolak.
2. Pembatasan peran: `pengelola` tidak melihat menu Admin & mendapat penolakan jika mengakses `/admin/pengguna`.
3. Pengelolaan referensi & Impor CSV (oleh Administrator): unggah CSV valid & cek pesan error saat unggah CSV berbaris tidak valid.
4. Formulir pemetaan terpandu: validasi 3 desimal (`33,333`) ditolak; pilih 1 mapel -> Mapel 2 terkunci `0,00`; pilih 2 mapel -> mapel sama dicegah; *live sum* != `100,00%` mencegah simpan; Ringkasan Pemetaan tampil sebelum simpan; notifikasi sukses setelah simpan.
5. Daftar pemetaan: badge `DATA CONTOH`, pencarian & filter prodi/mapel, toggle status `Aktif` <-> `Nonaktif`, konfirmasi hapus sebelum terhapus.
6. Log Historis Perubahan: verifikasi entri terbaru memuat nama pelaku, waktu, dan rincian nilai sebelum/sesudah.
7. Responsivitas: cek tata letak pada viewport desktop (`1280x800`) dan mobile (`390x844`) tanpa overflow horizontal.

- [ ] **Step 3: Jalankan Playwright dan verifikasi semua skenario lulus**

Run: `npx playwright test` (di `tests/playwright`)
Expected: Seluruh skenario Playwright lulus 100%.

- [ ] **Step 4: Commit**

```bash
git add tests/playwright/
git commit -m "test(e2e): add comprehensive Playwright test suite covering auth, mapping, CSV import, and audit log"
```

---

## Self-Review Summary (Checklist Internal)

- **Spec coverage**: Seluruh bagian Spec (3.1–3.6 tabel DB, 4.1–4.3 NIP/Sandi/PIN + Supabase Auth Google PKCE `@gmail.com`/umum + RBAC, 5 impor referensi CSV, 6 validasi presisi 2 desimal & larangan duplikasi mapel, 7 UI responsif bahasa Indonesia + ringkasan + konfirmasi + status aktif/nonaktif, 8 data contoh `is_contoh`, 9 unit/integrasi Rust + Playwright) tercakup pada Task 1–11.
- **Type consistency**: Seluruh nama fungsi dan DTO (`parse_bobot_desimal`, `validasi_pemetaan`, `HasilParseCsv`, `PenggunaTerautentikasi`, `HanyaAdmin`, `catat_log_perubahan`) konsisten di seluruh task.
- **Review Focus coverage**: Kelima skenario Review Focus tertanam eksplisit sebagai test pada Task 2, 3, 5, 6, 7, 9, dan 11.
