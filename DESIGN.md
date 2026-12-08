---
name: "Portal Pemetaan Mapel SNBP (snpmb)"
description: "Sistem desain Operate-mode berbahasa Indonesia yang presisi, tenang, dan berwibawa untuk pemetaan mata pelajaran rapor SMA/SMK dan bobot penilaian SNBP."
colors:
  primary: "#1b4965"
  primary-hover: "#14374d"
  primary-tint: "#e6f0f5"
  surface-canvas: "#f4f6f9"
  surface-panel: "#ffffff"
  surface-subtle: "#eaeff5"
  border-hairline: "#d6dee8"
  border-strong: "#9fb0c4"
  ink-primary: "#102138"
  ink-secondary: "#475a72"
  ink-muted: "#697b91"
  success: "#166534"
  success-tint: "#e8f5ee"
  warning: "#9a5b00"
  warning-tint: "#fef3dc"
  danger: "#b42318"
  danger-tint: "#fdeceb"
  neutral-status: "#475569"
  neutral-status-tint: "#e8edf3"
typography:
  page-title:
    fontFamily: "Plus Jakarta Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "1.5rem"
    fontWeight: 600
    lineHeight: 1.25
    letterSpacing: "-0.015em"
  section-title:
    fontFamily: "Plus Jakarta Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "1.125rem"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "-0.01em"
  card-title:
    fontFamily: "Plus Jakarta Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 600
    lineHeight: 1.35
    letterSpacing: "0em"
  body:
    fontFamily: "Plus Jakarta Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.5
    letterSpacing: "0em"
  label:
    fontFamily: "Plus Jakarta Sans, Segoe UI, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 600
    lineHeight: 1.35
    letterSpacing: "0em"
  data-mono:
    fontFamily: "JetBrains Mono, Cascadia Mono, ui-monospace, monospace"
    fontSize: "0.875rem"
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: "0em"
rounded:
  sm: "4px"
  md: "8px"
  lg: "12px"
  pill: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "24px"
  xl: "32px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.surface-panel}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "10px 18px"
    height: "40px"
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.surface-panel}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "10px 18px"
    height: "40px"
  button-secondary:
    backgroundColor: "{colors.surface-panel}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "10px 16px"
    height: "40px"
  button-danger:
    backgroundColor: "{colors.danger}"
    textColor: "{colors.surface-panel}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "10px 16px"
    height: "40px"
  input-field:
    backgroundColor: "{colors.surface-panel}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    padding: "9px 12px"
    height: "40px"
  badge-aktif:
    backgroundColor: "{colors.success-tint}"
    textColor: "{colors.success}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "3px 10px"
  badge-nonaktif:
    backgroundColor: "{colors.neutral-status-tint}"
    textColor: "{colors.neutral-status}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "3px 10px"
  badge-contoh:
    backgroundColor: "{colors.warning-tint}"
    textColor: "{colors.warning}"
    typography: "{typography.label}"
    rounded: "{rounded.sm}"
    padding: "3px 8px"
  card-panel:
    backgroundColor: "{colors.surface-panel}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.lg}"
    padding: "24px"
---

# Sistem Desain: Portal Pemetaan Mapel SNBP (`snpmb`)

## Overview

**Creative North Star: "The Academic Ledger" (Buku Induk Akademik)**

Portal Pemetaan Mata Pelajaran SNBP beroperasi dalam **Operate mode** untuk administrator dan pengelola penerimaan mahasiswa perguruan tinggi. Pengalaman pengguna terinspirasi oleh buku induk registrasi akademik modern: tenang, terstruktur, bebas hiasan yang mengalihkan perhatian, dan menjunjung ketelitian angka bobot desimal hingga dua angka di belakang koma (`0,00%`–`100,00%`).

Antarmuka ini menghindari estetika kartu SaaS generik bergradien dan animasi dekoratif. Setiap elemen visual menjalankan tugas fungsional yang jelas: memandu pengelola melewati 4 langkah pemetaan tanpa kesalahan hitung, menampakkan jejak audit siapa mengubah apa dan kapan, serta memastikan data pratinjau (`DATA CONTOH`) langsung terbedakan dari data resmi universitas.

**Key Characteristics:**
- **Ketelitian Buku Induk:** Angka NIP, kode program studi, kode mata pelajaran, dan bobot persentase selalu tampil sejajar menggunakan tipografi monospasial `tabular-nums`.
- **Hierarki Datar Berlapis Tonal:** Pemisahan panel menggunakan perbedaan warna latar netral dingin dan garis tipis `1px`, bukan tumpukan bayangan berat.
- **Kejelasan Status & Validasi Langsung:** Umpan balik instan untuk jumlah bobot `100,00%`, penguncian bobot Mapel 2 menjadi `0,00` saat hanya 1 mapel dipilih, serta penanda tegas pada `DATA CONTOH`.
- **Konsistensi Dua Peran:** Menu dan aksi beradaptasi bersih antara **Administrator** (referensi, impor CSV, pengguna, seluruh riwayat) dan **Pengelola** (pemetaan dan riwayat pemetaan).

## Colors

Palet warna bersifat **Restrained** dengan dominasi warna netral kertas arsip yang sejuk dan satu warna primer biru-slate akademik agar fokus mata tertuju pada data pemetaan dan status validasi.

### Primary
- **Indigo Akademik** (`primary` / `#1b4965`): Digunakan pada tombol aksi utama (*Simpan Pemetaan*, *Masuk*, *Konfirmasi Impor*), indikator langkah aktif, tautan navigasi terpilih, dan batas fokus keyboard.
- **Indigo Gelap** (`primary-hover` / `#14374d`): Status *hover* dan tekan pada aksi utama.
- **Kabut Indigo** (`primary-tint` / `#e6f0f5`): Latar penanda baris navigasi aktif, segmen terpilih, dan sorotan ringan pada panel ringkasan.

### Semantic
- **Hijau Valid 100%** (`success` / `#166534` di atas `success-tint` / `#e8f5ee`): Menandai status pemetaan `Aktif`, indikator total bobot tepat `100,00%`, hasil impor CSV valid, dan toast sukses.
- **Amber Pratinjau Contoh** (`warning` / `#9a5b00` di atas `warning-tint` / `#fef3dc`): Dikhususkan untuk lencana dan banner **`DATA CONTOH`** serta peringatan bahwa total bobot masih kurang/belum `100,00%`.
- **Merah Galat Validasi** (`danger` / `#b42318` di atas `danger-tint` / `#fdeceb`): Menandai kesalahan input bobot (>2 desimal, di luar `0,00–100,00`, total >`100,00%`), pemilihan mapel kembar, penolakan login, galat baris CSV, dan tombol konfirmasi penghapusan.
- **Slate Netral Status** (`neutral-status` / `#475569` di atas `neutral-status-tint` / `#e8edf3`): Menandai status pemetaan `Nonaktif` dan kolom `Bobot Mapel 2` yang terkunci di `0,00` saat hanya 1 mapel dipilih.

### Neutral
- **Kertas Arsip Dingin** (`surface-canvas` / `#f4f6f9`): Latar belakang utama halaman kerja agar mata tidak cepat lelah saat meninjau tabel panjang.
- **Putih Panel** (`surface-panel` / `#ffffff`): Permukaan utama kartu, tabel data, formulir, dan dialog konfirmasi.
- **Panel Sekunder** (`surface-subtle` / `#eaeff5`): Latar kepala tabel, bilah filter, sidebar/drawer, serta baris ringkasan nilai sebelum-sesudah.
- **Garis Tipis & Tegas** (`border-hairline` / `#d6dee8`, `border-strong` / `#9fb0c4`): Pembatas antar-sel tabel, tepi kartu, dan batas input formulir.
- **Tinta Teks** (`ink-primary` / `#102138`, `ink-secondary` / `#475a72`, `ink-muted` / `#697b91`): Hierarki teks utama, label pendukung, dan metadata waktu/pembuat dengan rasio kontras minimal WCAG AA (4.5:1).

### Named Rules
**Aturan Satu Suara Aksen (The One-Accent Rule).** Warna primer Indigo Akademik hanya boleh muncul pada ≤10% area layar yang terlihat—eksklusif untuk tombol aksi utama, status navigasi aktif, dan indikator fokus—bukan untuk latar dekoratif kartu atau header bergradien.

**Aturan Pemisahan Data Contoh.** Nada Amber Pratinjau Contoh hanya dipakai untuk lencana/banner `DATA CONTOH` serta peringatan validasi bobot kurang dari `100,00%`, sehingga data pratinjau tidak pernah tersamarkan sebagai data resmi perguruan tinggi.

## Typography

**UI & Body Font:** `Plus Jakarta Sans` (dengan fallback `Segoe UI, system-ui, sans-serif`)
**Data & Mono Font:** `JetBrains Mono` (dengan fallback `Cascadia Mono, ui-monospace, monospace`)

**Character:** *Plus Jakarta Sans* memiliki bukaan huruf lebar yang jernih untuk label berbahasa Indonesia, sementara *JetBrains Mono* dengan `font-variant-numeric: tabular-nums` menjaga seluruh kode mata pelajaran, NIP, dan angka persentase desimal sejajar sempurna secara vertikal.

### Hierarchy
- **Page Title** (`600`, `1.5rem` / `24px`, `line-height: 1.25`, `letter-spacing: -0.015em`): Judul utama tiap halaman (*Daftar Pemetaan Mata Pelajaran*, *Log Historis Perubahan*).
- **Section Title** (`600`, `1.125rem` / `18px`, `line-height: 1.3`, `letter-spacing: -0.01em`): Kepala langkah formulir dan sub-panel administrasi.
- **Card Title** (`600`, `1rem` / `16px`, `line-height: 1.35`): Judul kartu ringkasan, dialog konfirmasi, dan kartu pemetaan versi seluler.
- **Body** (`400`, `0.9375rem` / `15px`, `line-height: 1.5`): Teks formulir, nama program studi, pesan bantuan, dan isi tabel (panjang baris teks prose dibatasi `65–75ch`).
- **Label** (`600`, `0.8125rem` / `13px`, `line-height: 1.35`): Label field formulir (sentence case, bukan huruf kapital semua), header tabel, dan teks tombol/lencana.
- **Data Mono** (`500`, `0.875rem` / `14px`, `line-height: 1.4`, `tabular-nums`): NIP, `kode_prodi`, `kode_mapel`, nilai persentase bobot (`45,50%`), dan stempel waktu audit.

### Named Rules
**Aturan Skala Tetap Operate.** Gunakan ukuran `rem` tetap untuk seluruh judul dan label UI alih-alih `clamp()` fluid, agar kepadatan tabel dan tinggi kontrol tetap konsisten di layar desktop kerja.

**Aturan Angka Lurus (The Tabular Precision Rule).** Setiap sel bobot persentase, input angka bobot, NIP, dan kode referensi wajib memakai `data-mono` dengan `font-variant-numeric: tabular-nums`, serta rata kanan pada kolom angka tabel agar selisih `0,01%` mudah dipindai.

## Layout

Aplikasi memakai struktur *App Shell* responsif yang dibangun di atas grid spasi kelipatan `4px` (`4px`, `8px`, `16px`, `24px`, `32px`):

- **Halaman Masuk (`/masuk`)**: Kartu tunggal terpusat (`max-width: 440px`) di atas latar `surface-canvas` dengan jarak napas luas (`32px`), berisi tab **Masuk dengan NIP** (pilihan Kata Sandi atau PIN) serta tombol **Masuk dengan Google** (mendukung `@gmail.com` dan email terdaftar lainnya tanpa tautan pendaftaran mandiri).
- **Desktop (`>= 1024px`)**: Bilah navigasi atas setinggi `60px` (identitas portal, indikator peran `Administrator`/`Pengelola`, tombol Keluar) + navigasi samping kiri selebar `248px` di atas area konten utama (`max-width: 1280px`, padding `24px`–`32px`).
- **Tablet & Seluler (`< 1024px` & `< 768px`)**: Navigasi samping beralih ke tombol menu drawer di bilah atas. Pada `< 768px`, tabel daftar pemetaan dan tabel log historis berubah secara struktural menjadi **tumpukan kartu terstruktur** berjarak `12px` tanpa *horizontal scroll* pada halaman.
- **Formulir Pemetaan Terpandu**: Tata letak 2 kolom pada desktop (`>= 1024px`)—kolom kiri (`minmax(0, 1fr)`) memuat Langkah 1–3, dan panel kanan (`360px`, *sticky*) memuat **Meteran Bobot Langsung** + **Ringkasan Pemetaan** sebelum simpan; pada `< 1024px` panel ringkasan tersusun berurutan di bawah Langkah 3.

## Elevation & Depth

Sistem ini menganut **Flat-by-Default / Tonal Layering**: saat diam, komponen tidak mengandalkan bayangan agar tabel padat data tetap bersih dan ringan dibaca. Kedalaman dibentuk oleh kontras permukaan (`surface-canvas` -> `surface-panel` -> `surface-subtle`) dan garis batas `1px solid` (`border-hairline`).

### Shadow Vocabulary
- **Floating Modal & Ringkasan Konfirmasi** (`box-shadow: 0 12px 32px rgba(16, 33, 56, 0.14)`): Dipakai eksklusif pada dialog konfirmasi penghapusan dan modal konfirmasi impor/ringkasan di atas backdrop gelap ringan (`rgba(16, 33, 56, 0.45)`).
- **Toast Notifikasi & Dropdown Popover** (`box-shadow: 0 4px 12px rgba(16, 33, 56, 0.10)`): Dipakai pada notifikasi mengambang pojok kanan atas dan menu dropdown mengambang (`position: fixed` / `<dialog>` agar tidak terpotong `overflow: hidden`).

### Named Rules
**Aturan Datar Saat Diam (The Flat-By-Default Rule).** Kartu, baris tabel, dan panel formulir tidak boleh diberi `box-shadow` dalam keadaan statis; bayangan hanya sah untuk elemen mengambang (modal, popover, toast) dengan durasi transisi `150–200ms ease` dan wajib menghormati `@media (prefers-reduced-motion: reduce)`.

## Shapes

Bahasa bentuk bersifat tegas dan fungsional dengan empat tingkatan sudut yang konsisten:
- **Tag, Kode & Lencana Data Contoh (`4px`)**: Sudut kecil menyerupai stempel arsip untuk `DATA CONTOH`, kode mapel (`MAT-L`), dan kode prodi (`TI-S1`).
- **Kontrol Interaktif (`8px`)**: Berlaku seragam pada seluruh tombol, input teks/angka, dropdown select, dan baris filter.
- **Panel & Dialog (`12px`)**: Digunakan pada kartu formulir, kontainer tabel utama, panel ringkasan, dan modal konfirmasi.
- **Pill Status (`9999px`)**: Khusus untuk lencana status `Aktif` / `Nonaktif` dan penanda nomor langkah aktif (`1`–`4`).

## Components

Setiap komponen interaktif wajib mengimplementasikan seluruh state: `default`, `hover`, `focus-visible` (`outline: 2px solid #1b4965; outline-offset: 2px`), `active`, `disabled`, `loading`, dan `error`.

### Buttons
- **Shape:** Sudut membulat sedang (`8px`), tinggi standar `40px` (atau `34px` untuk aksi kompak dalam baris tabel), ikon SVG sejajar `8px` dari teks.
- **Primary:** Latar Indigo Akademik (`#1b4965`), teks putih, `padding: 10px 18px`. Hover bergeser ke `#14374d`; disabled memakai opacity `0.55` dengan `cursor: not-allowed` tanpa menyembunyikan alasan nonaktif (mis. tooltip/teks penjelas bila total bobot belum `100,00%`).
- **Secondary / Ghost:** Latar putih dengan garis batas `1px solid #d6dee8` (hover ke `#eaeff5` & `#9fb0c4`).
- **Danger:** Latar `#b42318` untuk konfirmasi hapus permanen di dalam modal; di dalam baris tabel cukup memakai varian *ghost-danger* agar tabel tidak penuh warna merah.
- **Masuk dengan Google:** Tombol sekunder putih berlogo Google resmi (`18px`) dengan teks jelas **"Masuk dengan Google"** dan catatan singkat bahwa akun Google (mis. `@gmail.com`) harus sudah didaftarkan administrator.

### Inputs & Weight Controls
- **Style:** Latar putih, garis batas `1px solid #9fb0c4`, sudut `8px`, tinggi `40px`. Label selalu berada di atas field (`margin-bottom: 6px`), tidak pernah menggantikan label dengan *placeholder*.
- **Focus & Error:** Saat fokus, border berubah menjadi `#1b4965` dengan ring lembut `0 0 0 3px rgba(27, 73, 101, 0.16)`. Saat error, border `#b42318` dan teks galat berbahasa Indonesia tampil tepat di bawah field (`aria-invalid="true"`, `aria-describedby`).
- **Weight Field Khusus:** Menampilkan akhiran `%` di sisi kanan dalam kotak input, memakai `data-mono` (`tabular-nums`), menerima koma `,` maupun titik `.`. Jika **Mata Pelajaran 2** kosong, input **Bobot Mapel 2** otomatis berubah ke mode `disabled` dengan latar `#eaeff5`, nilai terkunci `0,00`, dan keterangan *"Otomatis 0,00% karena hanya 1 mata pelajaran"*.

### Signature Component: Meteran Bobot Langsung (`Live Weight Meter 100,00%`)
- Ditampilkan di Langkah 3 & panel Ringkasan Pemetaan.
- Memuat batang progres terbagi 3 segmen proporsional (Mapel 1: `#1b4965`, Mapel 2: `#2c7da0`, Prestasi: `#6290c8`) yang bergerak halus (`180ms`) saat angka valid diketik.
- Di bawah batang tampil status eksak:
  - Total `= 100,00%`: lencana hijau *"Total Bobot: 100,00% (Tepat & Valid)"*.
  - Total `< 100,00%`: lencana amber *"Total Bobot: XX,XX% (Kurang YY,YY%)"*.
  - Total `> 100,00%`: lencana merah *"Total Bobot: XX,XX% (Kelebihan YY,YY%)"*.

### Signature Component: Formulir Pemetaan Terpandu & Panel Ringkasan
- Menggunakan penanda bernomor `1`–`4` (`Pilih Program Studi` -> `Pilih 1–2 Mata Pelajaran` -> `Atur Bobot Penilaian` -> `Tinjau Ringkasan & Simpan`) karena urutan langkah bersifat sekuensial nyata.
- Pada dropdown Mata Pelajaran 2, mata pelajaran yang sedang dipilih di Mata Pelajaran 1 dinonaktifkan (*disabled*) dengan label `"(Sudah dipilih sebagai Mapel 1)"` untuk mencegah duplikasi sejak awal.
- Tombol **Simpan Pemetaan** terbuka/aktif setelah pengguna meninjau **Ringkasan Pemetaan** (menampilkan Prodi, Kode & Nama Mapel 1 + bobot, Kode & Nama Mapel 2 + bobot, Bobot Prestasi, Status `Aktif`/`Nonaktif`, dan Total `100,00%`).

### Signature Component: Banner & Lencana `DATA CONTOH`
- Jika daftar memuat baris dengan `is_contoh = true`, tampilkan banner peringatan Amber (`#fef3dc`, border `1px solid #f59e0b`) di atas daftar: *"Menampilkan data contoh pratinjau bertanda DATA CONTOH agar tidak tercampur dengan data resmi."*
- Setiap baris pemetaan, prodi, mapel, atau akun pengguna contoh wajib menyandang chip `DATA CONTOH` bersudut `4px`.

### Data Table, Audit Diff Table, & Empty/Loading States
- **Data Table:** Header lengket (*sticky*) berlatar `#eaeff5`, padding sel `12px 16px`, baris bergantian sangat halus saat *hover* (`#f8fafc`). Dilengkapi bar pencarian & filter inline (`Cari Prodi/Mapel`, `Filter Prodi`, `Filter Mapel`, `Status`) serta toggle cepat `Aktifkan`/`Nonaktifkan`.
- **Audit Diff Table (`Log Historis Perubahan`):** Menampilkan pelaku (Nama + NIP), waktu perubahan (`data-mono`), aksi (`TAMBAH`, `UBAH`, `HAPUS`, `UBAH_STATUS`, `IMPOR`), dan daftar rincian perubahan kolom dalam format dua kolom nilai: nilai lama dengan gaya netral/coret halus `→` nilai baru disorot.
- **Loading & Empty States:** Memuat data menggunakan *skeleton placeholder* berdenyut lembut (bukan spinner di tengah layar kosong). Jika hasil filter kosong, tampilkan pesan yang membimbing aksi (*"Belum ada pemetaan yang cocok dengan filter ini"* + tombol *"Reset Filter"* atau *"Tambah Pemetaan Baru"*).

### Overlays (Modal Konfirmasi & Toast Notifikasi)
- Menggunakan elemen `<dialog>` / lapisan `position: fixed` agar tidak pernah terpotong kontainer `overflow`.
- **Modal Konfirmasi Hapus:** Menyebutkan nama program studi yang akan dihapus secara spesifik, dengan tombol sekunder **Batal** dan tombol bahaya **Ya, Hapus Pemetaan**.
- **Toast Notifikasi:** Muncul di pojok kanan atas (`role="status"`, `aria-live="polite"`) selama 4 detik setelah pemetaan disimpan, diperbarui, diubah statusnya, dihapus, atau selesai diimpor.

### Navigation
- **Administrator** melihat 5 menu utama: *Daftar Pemetaan*, *Program Studi* (CRUD + Impor CSV), *Mata Pelajaran* (CRUD + Impor CSV), *Pengguna*, dan *Log Perubahan*.
- **Pengelola** hanya melihat 2 menu utama: *Daftar Pemetaan* dan *Log Perubahan*.

## Do's and Don'ts

### Do:
- **Do** gunakan istilah bahasa Indonesia yang konsisten antara tombol dan toast notifikasi (tombol **"Simpan Pemetaan"** menghasilkan toast **"Pemetaan berhasil disimpan"**; **"Hapus Pemetaan"** menghasilkan **"Pemetaan berhasil dihapus"**).
- **Do** tampilkan pesan galat validasi bobot secara spesifik dan langsung di dekat input (mis. *"Maksimal 2 angka di belakang koma (contoh: 33,33). Nilai 33,333 tidak dapat dibulatkan diam-diam."*).
- **Do** pertahankan ring fokus keyboard (`2px solid #1b4965`, `outline-offset: 2px`) pada setiap tombol, link, baris toggle status, dan input agar lolos audit aksesibilitas.
- **Do** ubah tabel data menjadi kartu terstruktur pada lebar layar `< 768px` sehingga seluruh kolom (prodi, mapel 1 & 2, bobot, status, pembuat, waktu ubah, aksi) terbaca utuh di ponsel.
- **Do** pertahankan tabel `mata_pelajaran` sebagai sumber tunggal pilihan dropdown; jangan pernah membuat daftar mata pelajaran statis terpisah di frontend.

### Don't:
- **Don't** menambahkan tautan *"Daftar Akun"*, *"Registrasi"*, atau formulir pembuatan akun mandiri di halaman `/masuk`.
- **Don't** membatasi tombol **Masuk dengan Google** hanya untuk Google Workspace atau domain tertentu; terima akun Google valid seperti `@gmail.com` selama terdaftar aktif di tabel `pengguna`.
- **Don't** memakai huruf kapital semua (`text-transform: uppercase`) pada semua label formulir atau judul kartu—sisakan huruf kapital penuh hanya untuk lencana tegas **`DATA CONTOH`** dan singkatan baku (`NIP`, `PIN`, `CSV`, `SNBP`).
- **Don't** membulatkan nilai desimal secara diam-diam di frontend maupun backend saat pengguna mengetik lebih dari dua angka desimal.
- **Don't** menambahkan gradien warna-warni, efek glassmorphism berlebihan, atau animasi *fade-up* beruntun saat halaman dibuka; prioritaskan kecepatan masuk ke tugas (*Operate mode*).
