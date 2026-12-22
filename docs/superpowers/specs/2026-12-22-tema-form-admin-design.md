# Dokumen Rancangan: Tema Baru Formulir Halaman Admin — "Inlay Fields"

Tanggal: 2026-12-22
Status: Diimplementasikan
Cakupan: formulir tambah/ubah pada halaman khusus admin — Kelola Fakultas, Jurusan SMK,
Program Studi, Mata Pelajaran, Pengguna — termasuk panel impor CSV di dalamnya.

## 1. Masalah

Formulir admin masih memakai pola field kotak putih + label di atas bidang (gaya yang sama
dengan formulir lain di aplikasi). Label memakan satu baris tinggi sendiri, bidang hanya
40px, dan baris aksi memakai `style` inline sehingga tidak adaptif di layar sempit.

## 2. Arah Tema

**Inlay Fields** — bidang isian dengan label menempel di dalam bidang (label selalu
terbaca, tidak pernah hilang seperti floating label), bidang isian lembut, sudut 14px,
tinggi 56px, dan cincin fokus 4px. Elemen visual paling menonjol hanya satu: posisi label
di dalam bidang; sisanya dibuat tenang agar formulir tetap informatif.

Keputusan kunci:

- **Ruang lingkup**: kelas `.form-admin` pada `<section class="panel">` formulir admin.
  Formulir login dan pemetaan tidak berubah.
- **Label selalu terlihat**: laporan Material 3 *filled field*, bukan floating label yang
  menghilang saat kosong — keterbacaan lebih penting daripada efek.
- **Informatif**: penanda wajib `*` otomatis dari atribut `required` (CSS `:has()`),
  label ikut berubah warna saat fokus, `disabled` diberi garis putus-putus, pesan bantuan
  (`field-hint`) yang berada di dalam `.form-field` mengambil satu baris penuh grid.
- **Adaptif**: grid 2 kolom → 1 kolom di bawah 768px; baris aksi rata kanan di desktop dan
  bertumpuk penuh-lebar dengan tombol utama di bawah pada layar sempit.
- **Kontras**: label dan placeholder memakai `--color-ink-secondary` (≥ 4,5:1 pada
  `--color-surface-subtle` terang maupun gelap); tidak ada efek kaca, gradien teks, atau
  bayangan offset keras.
- **Kompatibel E2E**: seluruh `id`, kelas (`.panel`, `.is-editing`, `.editing-pill`,
  `.form-grid`, `.form-field`, `.field-label`, `.field-error`, `.dropdown-trigger--active`)
  dan komponen `DropdownSelect` dipertahankan; hanya kelas `form-admin` dan
  `form-admin-footer` yang ditambahkan.

## 3. Perubahan Berkas

- `crates/frontend/styles/app.css`: blok baru `Tema Form Admin — Inlay Fields` di akhir
  berkas (semua selektor diawali `.form-admin`), termasuk media query ≤ 767px.
- `crates/frontend/src/pages/admin_fakultas.rs`, `admin_jurusan_smk.rs`, `admin_mapel.rs`,
  `admin_prodi.rs`, `admin_pengguna.rs`: kelas `form-admin` pada section formulir,
  `form-admin` pada section impor CSV (mapel & prodi), dan penggantian `div` ber-`style`
  inline pada baris aksi menjadi `<div class="form-admin-footer">`.

## 4. Verifikasi

- `trunk build` (mode dev) di `crates/frontend`.
- `.\target\debug\drop_schema.exe` lalu `npx playwright test` di `tests/playwright`
  (8 skenario) sebelum gerbang rilis.
