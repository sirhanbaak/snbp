---
name: "SNBP BAK UNTAN â€” Bento & Command Bar"
description: "Sistem desain Bento & Command Bar berbahasa Indonesia untuk Biro Akademik dan Kemahasiswaan Universitas Tanjungpura (SNBP BAK UNTAN): permukaan cool-slate, kartu bento putih terangkat dengan aksen Cobalt/Mint/Violet/Amber, mode Light & Dark, Top-Nav Command Bar (âŒ˜K), dan tipografi Plus Jakarta Sans + JetBrains Mono."
colors:
  light:
    primary: "#1d4ed8"
    primary-hover: "#1e40af"
    primary-tint: "#eff6ff"
    on-primary: "#ffffff"
    secondary: "#0f766e"
    secondary-tint: "#ccfbf1"
    on-secondary-container: "#0f5149"
    violet: "#6d28d9"
    violet-tint: "#ede9fe"
    on-violet-container: "#4c1d95"
    tertiary: "#8e0026"
    tertiary-tint: "#ffe4e6"
    surface-canvas: "#f4f6fb"
    surface-panel: "#ffffff"
    surface-subtle: "#edf1f8"
    border-hairline: "#e2e8f0"
    border-strong: "#cbd5e1"
    ink-primary: "#0f172a"
    ink-secondary: "#475569"
    ink-muted: "#64748b"
    success: "#0f766e"
    success-tint: "#ccfbf1"
    warning: "#b45309"
    warning-tint: "#fef3c7"
    danger: "#ba1a1a"
    danger-tint: "#ffdad6"
    neutral-status: "#475569"
    neutral-status-tint: "#edf1f8"
  dark:
    primary: "#b7c4ff"
    primary-hover: "#cad3ff"
    primary-tint: "rgba(29, 78, 216, 0.28)"
    on-primary: "#002682"
    secondary: "#6bd8cb"
    secondary-tint: "rgba(41, 161, 149, 0.22)"
    violet: "#c4b5fd"
    violet-tint: "rgba(109, 40, 217, 0.28)"
    surface-canvas: "#11131b"
    surface-panel: "#1a1b23"
    surface-subtle: "#282932"
    border-hairline: "#2e3240"
    border-strong: "#434655"
    ink-primary: "#e2e1ed"
    ink-secondary: "#c4c5d7"
    ink-muted: "#8e90a0"
    warning: "#fbbf24"
    danger: "#ffb4ab"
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
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  pill: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "24px"
  xl: "32px"
---

# Sistem Desain: SNBP BAK UNTAN â€” Bento & Command Bar (`snbp`)

## Overview

**Creative North Star: "Bento & Command Bar" (Google Stitch Edition)**

Portal Pemetaan Mata Pelajaran SNBP untuk Biro Akademik dan Kemahasiswaan Universitas Tanjungpura (BAK UNTAN) memadukan ketelitian administrasi akademik dengan bahasa visual **Bento & Command Bar**: latar belakang *cool-slate* (`#f4f6fb`) membingkai kartu bento putih terangkat (`#ffffff`) beradius `12px`â€“`20px`, bilah perintah atas yang lengket (**Top-Nav Command Bar `âŒ˜K`**), tombol ganti tema **Light / Dark**, serta aksen warna kontras tinggi â€” **Cobalt (`#1d4ed8`)**, **Mint (`#0f766e`)**, **Violet (`#6d28d9`)**, dan **Amber (`#b45309`)** â€” agar metrik progres, distribusi bobot `50,00%`, predikat Validator TKA, dan penanda `DATA CONTOH` terbaca seketika.

Seluruh aturan bisnis inti tetap berlaku ketat:
- Total pembobotan wajib **tepat `50,00%`** (`Bobot Mapel 1 + Bobot Mapel 2 + Bobot Prestasi = 50,00%`, maksimal 2 angka di belakang koma tanpa pembulatan diam-diam).
- Filter kelompok mata pelajaran otomatis mengikuti jalur: `UMUM + kelompok jurusan` untuk SMA/MA Kurtilas; seluruh mapel kecuali kelompok `AGAMA` untuk jalur SMK; dan seluruh mapel untuk Tanpa Jurusan / Kurikulum Merdeka. Halaman daftar pemetaan tidak lagi menyediakan filter per mata pelajaran (cukup pencarian, prodi, jenis sekolah, status).
- Validator TKA opsional dengan predikat minimal (`Non Prasyarat`, `Kurang`, `Memadai`, `Baik`, `Istimewa`) yang hanya aktif untuk mapel berstatus `Mapel TKA Wajib` atau `Mapel TKA Pilihan`.
- Kewenangan per fakultas untuk peran pimpinan/staff fakultas (`Dekan`, `Wakil Dekan`, `Kepala Jurusan`, `Kepala Program Studi`, `Staff`) dan akses penuh untuk `Administrator`.

## Colors

### Light Mode (Default)
- **Primary Cobalt (`#1d4ed8` / `#1e40af` hover / `#eff6ff` tint):** Tombol aksi utama (*Masuk dengan NIP*, *Simpan Pemetaan*, *Konfirmasi Impor*), kartu Bento Hero Progres, indikator langkah aktif, segmen Mapel 1, dan ring fokus.
- **Secondary / Success Mint (`#0f766e` / `#ccfbf1` tint):** Status `Aktif`, indikator total bobot tepat `50,00%`, segmen Prestasi, pill tahun `SNBP 2027`, serta kartu Bento Kurikulum.
- **Violet (`#6d28d9` / `#ede9fe` tint):** Avatar inisial pengguna, badge `Mapel TKA Pilihan`, serta segmen Mapel 2 pada visual split weighting bar.
- **Warning Amber (`#b45309` / `#fef3c7` tint):** Lencana dan banner `DATA CONTOH`, kartu Bento Validator TKA, serta peringatan bobot belum `50,00%`.
- **Danger (`#ba1a1a` / `#ffdad6` tint):** Galat validasi input, penolakan autentikasi, serta tombol konfirmasi hapus.
- **Netral:** Kanvas `#f4f6fb`, panel `#ffffff`, subtabel `#edf1f8`, garis batas `#e2e8f0` / `#cbd5e1`, tinta `#0f172a` / `#475569` / `#64748b`.

### Dark Mode (`:root[data-theme="dark"]`)
- Diaktifkan melalui tombol toggle tema di Top-Nav atau halaman Masuk dan disimpan di `localStorage` (`snbp_theme`).
- Kanvas `#11131b`, panel `#1a1b23`, permukaan sekunder `#282932`, teks `#e2e1ed` / `#c4c5d7`, primer `#b7c4ff`, sekunder `#6bd8cb`, garis batas `#2e3240` / `#434655`.
- Mode `@media print` secara otomatis memaksa kembali palet terang `#ffffff` / `#0f172a` agar hasil cetak matriks A4 lanskap tetap tajam dan hemat tinta.

## Typography

- **UI & Body Font:** `Plus Jakarta Sans` (dengan fallback `Segoe UI, system-ui, sans-serif`)
- **Data & Code Font:** `JetBrains Mono` (`tabular-nums`, fallback `Cascadia Mono, ui-monospace, monospace`)
- Seluruh NIP, kode prodi, kode mapel, persentase bobot (`25,00%`), stempel waktu audit, dan pintasan `âŒ˜K` memakai `JetBrains Mono` berjajar vertikal (`tabular-nums`).

## Layout, Navigation & Responsive Behavior

- **Top-Nav Command Bar (`.topbar`):** Sticky di atas (`min-height: 64px`), berisi logo `SN` + `SNBP UNTAN / Biro Akademik dan Kemahasiswaan`, pill navigasi cepat (`Pemetaan`, `Cetak`, `Riwayat`, `Prodi`), tombol pemicu **Command Palette (`âŒ˜K` / `Ctrl+K`)**, tombol toggle tema Light/Dark, chip pengguna ber-avatar inisial Violet + label peran + nama fakultas, dan tombol **Keluar**.
- **Bento Sidebar Rail (`aside.sidebar`):** Di desktop (`>= 1024px`) tampil sebagai kartu Bento melayang di kiri (`width: 232px`, `border-radius: 16px`, `box-shadow: var(--shadow-md)`) memuat seluruh menu *Pemetaan* (*Daftar Pemetaan*, *Buat Pemetaan Baru*, *Cetak Matriks*, *Log Perubahan*) serta menu *Administrasi* untuk `Administrator` (*Fakultas*, *Jurusan SMK*, *Program Studi*, *Mata Pelajaran*, *Pengguna*). Di `< 1024px`, beralih menjadi drawer samping.
- **Mobile (`<= 767px`):** Tabel beralih ke kartu seluler (`.mobile-card-list`) dan navigasi bawah tetap (`.mobile-bottom-nav`) muncul di bagian bawah layar (`Pemetaan`, `Tambah`, `Cetak`, `Riwayat`), disertai padding bawah memadai dan nol *horizontal overflow*.
- **Halaman Masuk (`/masuk`):** Bingkai Bento penuh (`.login-topbar` dengan badge `SNBP 2027`, `.login-card` terpusat dengan pil `"OTENTIKASI PORTAL"`, tab `NIP + Kata Sandi` / `NIP + PIN`, tombol toggle visibilitas kata sandi, tombol **Masuk dengan Google**, catatan pembatasan pendaftaran mandiri, dan `.login-footer`).
- **Daftar Pemetaan (`/`):** Header aksi + **Bento KPI Grid** 12-kolom (Hero Card Cobalt progres prodi aktif, Kartu Mint Kurikulum Merdeka/K13/SMK, Kartu Amber Validator TKA) + bilah filter + tabel data / kartu mobile lengkap dengan **Visual Split Weighting Bar** 3 segmen (`Mapel 1` Cobalt, `Mapel 2` Violet, `Prestasi` Mint) terhadap batas `50,00%`.

## Formulir Admin â€” Tema "Inlay Fields"

Formulir tambah/ubah pada halaman khusus admin (*Kelola Fakultas*, *Jurusan SMK*, *Program Studi*, *Mata Pelajaran*, *Pengguna*) beserta panel impor CSV-nya memakai lapisan tema sendiri yang dibatasi kelas `.form-admin` pada `<section class="panel">`, sehingga formulir lain (halaman Masuk, formulir Pemetaan) tetap memakai bidang standar.

- **Label di dalam bidang:** `.field-label` diposisikan absolut di kiri atas bidang (`0.8125rem`, `600`, `--color-ink-secondary`) sehingga label, isi, dan pesan bantuan selalu terbaca tanpa menambah tinggi baris; label berubah ke `--color-primary` saat bidang fokus (`:focus-within`) dan ke `--color-ink-muted` saat bidang terkunci (`:has(:disabled)`).
- **Penanda wajib otomatis:** `.form-field:has(:required) .field-label::after` menambahkan `*` berwarna `--color-danger`, mengikuti atribut `required` pada kontrol.
- **Bidang:** tinggi minimum `58px`, radius `14px`, isian `--color-surface-subtle` dengan garis `--color-border-hairline`; hover menebalkan garis ke `--color-border-strong`; fokus memakai garis `--color-primary`, latar `--color-surface-panel`, dan cincin `4px` `--color-primary-ring`. Di panel mode sunting (`.panel.is-editing`) bidang kembali berlatar putih panel agar batasnya tetap terbaca. Bidang terkunci memakai garis putus-putus. Dropdown memakai permukaan yang sama (`.dropdown-trigger`).
- **Bidang unggah berkas:** `.file-input` menjadi zona bergaris putus-putus (`58px`, radius `14px`) dengan label di atas bidang.
- **Tata letak adaptif:** `.form-grid` dua kolom di `>= 768px` dan satu kolom di bawahnya; bidang yang membawa `.field-hint` mengambil satu baris penuh (`grid-column: 1 / -1`).
- **Baris aksi (`.form-admin-footer`):** dipisahkan garis rambut atas, tombol utama (`min-height: 44px`) rata kanan di desktop dan bertumpuk penuh-lebar di layar sempit.
- **Naskah rancangan:** `docs/superpowers/specs/2026-12-22-tema-form-admin-design.md`.

## Shapes, Elevation & Motion

- **Radius:** Kontrol `8px` (`--radius-sm`), kartu/tombol/input `12px` (`--radius-md`), panel & kartu Bento `16px` (`--radius-lg`), kontainer besar `20px` (`--radius-xl`), dan pill status `9999px`.
- **Elevation:** Ambient shadow berlapis ringan (`--shadow-sm`, `--shadow-md`, `--shadow-lg`) pada panel, kartu Bento, modal, dan Command Palette.
- **Motion:** Transisi cepat dan mekanis (`100msâ€“180ms`), dimatikan penuh pada `@media (prefers-reduced-motion: reduce)`.
- **Cetak A4 Lanskap (`@media print`):** Menyembunyikan `.topbar`, `.sidebar`, `.mobile-bottom-nav`, `.cmd-palette-backdrop`, `.toast-stack`, dan `.no-print`; memisahkan lembar matriks **SMA/MA** dan **SMK** per fakultas dengan penandatangan **DEKAN FAKULTAS** otomatis dari peran `Dekan`.

## Ketahanan Jaringan (Frontend)

- `api.rs`: kegagalan transport (`TypeError: Failed to fetch`) dipetakan ke pesan ramah *"Server tidak dapat dijangkau. Periksa koneksi Anda, lalu coba lagi."* dengan penanda `ClientError.jaringan`. Permintaan **GET** diulang otomatis maksimal 2× (jeda 400 ms lalu 900 ms) agar restart server/cold-start sesaat tidak memunculkan galat; mutasi (POST/PUT/PATCH/DELETE) tidak pernah diulang.
- `pemetaan_list` & `cetak_laporan`: referensi (prodi, mapel, jurusan SMK, fakultas) hanya di-fetch bila cache `ctx.cache_*` kosong — perpindahan halaman dengan cache penuh nol request referensi. Refresh daftar yang gagal saat data lama masih tampil hanya memunculkan toast, bukan banner; banner galat (saat data kosong) menyediakan tombol **"Coba lagi"**.

## Pengaturan Akun & Penyesuaian Cetak

- **Tombol Akun (sidebar):** di samping tombol *Keluar* (`.sidebar-actions`, grid 2 kolom) terdapat tombol *Akun* (`#btn-akun`) yang membuka modal `ModalAkun` ("Pengaturan Akun") untuk reset **Email Google**, **Kata Sandi Baru**, dan **PIN Baru**. Perubahan dikonfirmasi dengan kata sandi/PIN saat ini kecuali akun yang hanya masuk lewat Google. Endpoint `POST /api/auth/akun` (wajib sesi) memvalidasi `validasi_email`/`validasi_pin`, minimal 8 karakter, menolak tanpa perubahan, mengosongkan `google_sub` saat email berubah, mencatat `log_perubahan` (Ubah, pelaku pengguna sendiri) dan menghapus cache sesi. Pengguna tanpa metode masuk akan ditolak (wajib minimal satu: kata sandi, PIN, atau email Google).
- **Cetak A4 Lanskap:** `@page { size: A4 landscape; margin: 6mm; }` (margin sempit atas/bawah/kiri/kanan). Pada `@media print` seluruh token permukaan dipaksa `#ffffff` (`--color-surface-subtle`, `--color-surface-hover`, `--color-primary-tint`, `--color-neutral-status-tint`), sehingga latar tabel (thead, sel, baris zebra), lembar, footer, pill meta, dan kotak tanda tangan selalu putih; `.modal-backdrop` ikut disembunyikan saat mencetak. Blok cetak juga memaksa `color-scheme: light !important` pada akar agar browser (Chromium/Firefox) tidak mewarnai pita margin halaman (`@page`) dengan kanvas gelap bawaan saat tema gelap aktif.