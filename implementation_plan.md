# Implementation Plan

## [Overview]

Membuat tiga prototipe antarmuka **HTML + CSS + JavaScript vanilla** yang interaktif dan informatif untuk Portal Pemetaan Mapel SNBP, disimpan di folder baru `UI-UX/`, lalu menyediakan halaman galeri untuk membandingkan ketiganya secara berdampingan sebelum satu tema dipilih untuk diadopsi ke aplikasi Leptos.

Prototipe ini adalah **eksplorasi desain yang dapat dijalankan**, bukan perubahan pada aplikasi produksi. Tidak ada file Rust, Cargo, Trunk, migrasi, atau test Playwright aplikasi yang diubah pada tahap ini. Setiap tema merupakan demo mandiri dengan lima layar nyata — **Masuk, Daftar Pemetaan, Form Pemetaan, Log Perubahan, dan Administrasi** — sehingga keputusan tema didasarkan pada perilaku nyata, bukan sekadar mockup statis.

Konteks kode saat ini: frontend memakai Leptos 0.7 CSR + Trunk dengan satu stylesheet `crates/frontend/styles/app.css` (2.331 baris), sistem desain "The Academic Ledger" di `DESIGN.md`, komponen `DropdownSelect`, `ModalKonfirmasi`, `AppShell`, dan halaman fungsional untuk pemetaan, riwayat, cetak, serta administrasi. Aplikasi memakai bahasa Indonesia, angka desimal dua digit, `tabular-nums`, status `Aktif/Nonaktif`, penanda `DATA CONTOH`, dan aturan bisnis total bobot **tepat 50,00%** (lihat `crates/shared/src/validation.rs:194-208`). Catatan penting: `DESIGN.md` masih menyebut 100,00%; prototipe wajib mengikuti implementasi aktual **50,00%**, dan koreksi dokumentasi dilakukan hanya setelah tema final dipilih.

Pendekatan tinggi: satu halaman galeri (`UI-UX/index.html`) menampilkan tiga `<iframe>` demo dengan sinkronisasi layar dan mode fokus; setiap tema memakai hash-router sederhana untuk berpindah layar tanpa build tool, berbagi data demo dan utilitas kecil, tetapi memiliki bahasa visual, motion, dan kepadatan informasi yang benar-benar berbeda. Semua tema wajib lolos keyboard navigation, `prefers-reduced-motion`, dan layout 360 px tanpa horizontal scroll.

**Non-goals tahap ini:** integrasi ke `crates/frontend`, perubahan API/backend, penggantian `DESIGN.md`, dan pemilihan pemenang secara otomatis. Keputusan tema dilakukan pengguna setelah meninjau galeri.

## [Design Direction]

Tiga arah dipilih agar perbedaannya bermakna bagi pekerjaan operator, bukan sekadar pergantian warna.

| Aspek | Tema 1 — Karsa | Tema 2 — Observatory | Tema 3 — Klarity |
|---|---|---|---|
| Kepribadian | Editorial akademik hangat, berwibawa, manusiawi | Command center gelap, presisi, analitis | Soft structural, tenang, ramah, mobile-first |
| Palet inti | Kertas krem, tinta arang, kobalt, marigold | Grafit malam, cyan elektrik, lime sinyal, coral | Porselen, indigo, teal, apricot |
| Tipografi | Fraunces (display) + Plus Jakarta Sans + JetBrains Mono | Space Grotesk + JetBrains Mono | Manrope + IBM Plex Mono |
| Layout | Bento asimetris 7/5, rel samping hangat, maks 1320 px | Rail ikon 76 px + kanvas bento padat, maks 1440 px | Sidebar mengambang, bento lembut, bottom-nav mobile, maks 1240 px |
| Data-viz | Sparkline tinta + stacked bar bobot | Donut gauge, ring meter, pulse live, heat strip | Progress ring lembut, area chart, meter bertingkat |
| Microinteraction khas | Underline sweep, hitung naik, hover baris memunculkan aksi | Spotlight kursor, command palette `Ctrl+K`, gauge draw, toast progress ring | Kartu spring, tilt halus, reveal on scroll, morphing segmented control |
| Intensitas motion | Rendah–sedang (150–220 ms) | Sedang (120–240 ms, fokus data) | Sedang (spring 220–320 ms, lembut) |
| Kapan unggul | Kesan institusional dan mudah dipercaya | Kerja harian volume tinggi dan pemantauan angka | Adopsi luas, ponsel, pengguna non-teknis |

### Tema 1 — Karsa (`tema-01-karsa`)
"Ruang baca modern": permukaan kertas krem `#F7F3EA`, panel `#FFFDF9`, tinta `#1E1C18`, aksen kobalt `#2447D6`, marigold `#C97A12`, sage `#2F6B4F`. Header memakai judul serif Fraunces, body Plus Jakarta Sans, angka JetBrains Mono. Bento KPI asimetris, garis tipis hangat, grain SVG sangat halus, bayangan lembut hanya pada elemen mengambang. Fokus pada keterbacaan tabel panjang dan kesan "buku induk" yang tetap modern. Motion: garis bawah navigasi menggambar, panah tombol bergeser 2 px, KPI count-up, baris tabel memunculkan rail aksi, meter bobot berticks.

### Tema 2 — Observatory (`tema-02-observatory`)
"Ruang kendali data": latar `#080E1A`, panel `#101A2C`, garis `#22314A`, tinta `#E8EEF8`, cyan `#2DD4BF`/`#22D3EE`, lime `#B6F36B`, coral `#FB7185`. Tipografi Space Grotesk untuk UI dan JetBrains Mono untuk seluruh angka. Rail ikon sempit, top bar dengan breadcrumb dan status sinkronisasi, bento KPI gelap dengan inner glow tipis, donut total bobot, sparkline TKA, tabel padat. Command palette `Ctrl+K` untuk lompat layar/aksi, `?` untuk daftar shortcut. Motion: cursor spotlight pada kartu (dinonaktifkan saat reduced motion), arc gauge menggambar, pulse status, toast dengan progress ring, modal muncul dari 8 px.

### Tema 3 — Klarity (`tema-03-klarity`)
"Struktur yang bernapas": kanvas `#F7F8FC` dengan mesh gradient indigo–teal sangat redup, panel putih `#FFFFFF`, tinta `#17203A`, indigo `#4338CA`, teal `#0F766E`, apricot `#EA8A4B`. Manrope + IBM Plex Mono, radius 18–24 px, bayangan berlapis lembut, header sticky semi-transparan dengan backdrop blur 12 px. Sidebar mengambang berubah menjadi bottom-nav di bawah 768 px, FAB "Pemetaan Baru". Form memakai floating label dan ringkasan sticky yang menjadi bottom sheet di mobile. Motion: kartu terangkat 3 px, tilt pointer maks 2°, segmented control morph, meter mengisi dengan easing spring, reveal-on-scroll dengan `IntersectionObserver`.

### Aturan lintas tema
- Semua demo memakai data fiktif bertanda `DATA CONTOH`; tidak ada angka yang tampak seperti data resmi.
- Total bobot pada form adalah **50,00%**, bukan 100,00%; label, meter, dan validasi mengikuti aturan ini.
- Setiap tema menampilkan state `default`, `hover`, `focus-visible`, `active`, `disabled`, `loading`, `empty`, dan `error`.
- Motion tidak boleh menunda tugas: maksimum 320 ms, tidak ada animasi masuk beruntun lebih dari 6 elemen, dan semua transisi mati di `@media (prefers-reduced-motion: reduce)`.
- Tidak memakai framework, bundler, atau CDN wajib. Font web dimuat `display=swap` dengan fallback sistem; halaman tetap layak tanpa internet.

## [Types]

Tidak ada type system Rust/TypeScript baru. Kontrak berikut disepakati agar tiga tema konsisten dan mudah diadopsi nanti.

### 1. Token CSS wajib per tema
Setiap `styles.css` mendefinisikan token berikut pada `:root` (nilai berbeda per tema):

```css
--bg, --bg-elevated, --surface, --surface-2, --surface-3,
--ink, --ink-secondary, --ink-muted, --line, --line-strong,
--accent, --accent-hover, --accent-soft, --accent-2, --accent-3,
--success, --success-soft, --warning, --warning-soft,
--danger, --danger-soft, --info, --info-soft,
--font-display, --font-body, --font-mono,
--radius-xs: 6px; --radius-sm: 10px; --radius-md: 14px;
--radius-lg: 20px; --radius-pill: 999px;
--space-1: 4px; --space-2: 8px; --space-3: 12px;
--space-4: 16px; --space-5: 24px; --space-6: 32px; --space-7: 48px;
--shadow-sm, --shadow-md, --shadow-lg,
--ease-out: cubic-bezier(.22,1,.36,1);
--ease-spring: cubic-bezier(.34,1.56,.64,1);
--dur-fast: 140ms; --dur-base: 200ms; --dur-slow: 320ms;
--content-max: 1320px;
```

### 2. Metadata tema (dibaca galeri)
```js
// window.SNBP_THEME
{
  id: "tema-01-karsa",
  nama: "Karsa",
  tagline: "Editorial akademik yang hangat dan presisi",
  mode: "light",
  skor: { keterbacaan: 5, kepadatan: 3, motion: 3, mobile: 4 },
### 3. Data demo bersama (`window.SNBP_DEMO`)
```js
{
  pengguna: { nama, nip, peran: "Administrator" | "Pengelola", fakultas },
  kpi: { total: 128, aktif: 112, sma: 68, smk: 60, tka: 34 },
  prodi: [{ kode, nama, fakultas, jenjang, aktif, isContoh }],
  mapel: [{ kode, nama, kelompok, isContoh }],
  fakultas: [{ kode, nama, dekan }],
  jurusanSmk: [{ kode, nama, kelompok }],
  pemetaan: [{
    id, kodeProdi, namaProdi, fakultas, jenjang,
    jenisSekolah: "SMA" | "SMK", jurusanSmk: string | null,
    mapel1: { kode, nama }, mapel2: { kode, nama } | null,
    bobot1: number, bobot2: number, prestasi: number, // jumlah tepat 50.00
    status: "Aktif" | "Nonaktif",
    tka: boolean, predikatTka1, predikatTka2,
    diubahOleh, waktu, isContoh
  }],
  riwayat: [{
    id, waktu, pelaku, nip, aksi: "TAMBAH"|"UBAH"|"HAPUS"|"UBAH_STATUS"|"IMPOR",
    tabel, recordId, ringkasan,
    diff: [{ field, label, lama, baru }]
  }],
  penggunaAdmin: [{ nama, nip, email, peran, fakultas, status, isContoh }]
}
```

### 4. State runtime per tema (`app.js`)
```js
// @typedef {Object} ThemeState
{
  layar: "masuk" | "daftar" | "form" | "riwayat" | "admin",
  drawerTerbuka: boolean,
  modal: null | { jenis: "hapus" | "ringkasan" | "impor" | "crud", id?: string },
  filter: { q: string, prodi: string, mapel: string, jenis: "semua"|"SMA"|"SMK", status: "semua"|"Aktif"|"Nonaktif" },
  form: {
    kodeProdi: string, mapel1: string, mapel2: string,
    bobot1: string, bobot2: string, prestasi: string,
    status: "Aktif" | "Nonaktif", catatan: string,
    tka: boolean, predikatTka1: string, predikatTka2: string,
    langkahAktif: 1 | 2 | 3 | 4
  },
  adminTab: "fakultas" | "prodi" | "mapel" | "pengguna",
  toast: Array<{ id, jenis: "sukses"|"galat"|"info", pesan }>
}
```

### 5. Kontrak DOM dan URL
- Setiap layar: `<section class="screen" id="layar-daftar" data-screen="daftar" hidden>`.
- Navigasi: `href="#daftar"`, `#form`, `#riwayat`, `#admin`, `#masuk`; router memetakan hash ke `data-screen`.
- Status aktif: `aria-current="page"` pada tautan navigasi, `aria-selected` pada tab.
- Galeri mengirim `postMessage({ type: "snbp:set-screen", screen })`; demo mendengarkan dan berpindah layar. Demo menerima query `?embed=1` untuk menyembunyikan elemen "buka penuh".
- Kelas bersama: `.app-shell`, `.topbar`, `.rail`, `.screen`, `.page-head`, `.bento`, `.kpi-tile`, `.panel`, `.table-wrap`, `.data-table`, `.mobile-cards`, `.btn`, `.field`, `.badge`, `.toast-region`, `.modal-backdrop`.

## [Files]

Semua file di bawah adalah **file baru**. Tidak ada file produksi yang diubah pada tahap prototipe.

```text
UI-UX/
├── index.html                         # Galeri pembanding 3 tema (iframe + kontrol)
├── README.md                          # Cara menjalankan, rasional tema, rubrik keputusan, checklist QA
├── assets/
│   ├── gallery.css                    # Gaya khusus galeri, bukan gaya demo
│   ├── gallery.js                     # Sinkronisasi layar, mode 1-up/3-up, viewport, persist pilihan
│   ├── demo-data.js                   # window.SNBP_DEMO + formatter Indonesia + data fiktif
│   └── proto-core.js                  # Router, toast, modal, drawer, meter, count-up, util a11y
├── tema-01-karsa/
│   ├── index.html                     # 5 layar, markup semantik, inline SVG
│   ├── styles.css                     # Token + komponen + responsive + reduced-motion
│   └── app.js                         # Interaksi khas Karsa
├── tema-02-observatory/
│   ├── index.html
│   ├── styles.css
│   └── app.js
└── tema-03-klarity/
    ├── index.html
    ├── styles.css
    └── app.js
```

### Rincian isi file

**`UI-UX/index.html`**
- Hero ringkas: judul "Tiga arah untuk Portal Pemetaan SNBP", penjelasan singkat, tombol `Buka Mode Fokus`, `Bandingkan 3 Tema`.
- Toolbar: tab layar (`Masuk`, `Daftar`, `Form`, `Riwayat`, `Admin`), pilihan viewport (`360`, `768`, `1024`, `Penuh`), toggle `3-up`/`1-up`, tombol `Reset`.
- Tiga kartu tema berisi `<iframe title="Pratinjau Tema Karsa" src="tema-01-karsa/index.html?embed=1#daftar">`; tinggi 780 px desktop, 640 px mobile; `loading="lazy"` untuk iframe kedua dan ketiga.
- Kartu meta: nama tema, tagline, 3 chip karakter, rating 5 bintang untuk keterbacaan/kepadatan/mobile, tombol `Buka Demo Penuh`.
- Matriks perbandingan: karakter, palet, motion, kelebihan, risiko, dan rekomendasi penggunaan.
- Panel keputusan: pilihan radio `Karsa`/`Observatory`/`Klarity`, tombol `Simpan Pilihan` (hanya `localStorage`, tidak mengubah kode), catatan bahwa adopsi menunggu konfirmasi.
- Fallback `noscript` dan pesan bila iframe gagal dimuat.

**`UI-UX/README.md`**
- Cara menjalankan: `python -m http.server 8080 --directory UI-UX` lalu buka `http://localhost:8080/`; alternatif `npx serve UI-UX`.
- Peringatan: jangan membuka iframe lewat `file://` karena `postMessage` dan font dapat dibatasi browser.
- Ringkasan tiga tema, aturan 50,00%, struktur folder, checklist QA, dan rubrik pemilihan.
- Bagian "Setelah tema dipilih" berisi pemetaan konsep ke `crates/frontend/styles/app.css` dan komponen Leptos, tetapi ditandai belum dieksekusi.

**`UI-UX/assets/demo-data.js`**
- Satu sumber data untuk tiga tema. Minimal 12 baris pemetaan (8 SMA, 4 SMK), 8 prodi, 10 mapel, 6 fakultas, 8 jurusan SMK, 10 riwayat, 6 pengguna.
- Setiap jumlah bobot divalidasi saat load (assert di console) tepat `50.00`; jika tidak, perbaiki data.
- Formatter: `formatBobot(45.5) -> "45,50"`, `formatTanggal("2026-12-11T09:24:00") -> "11 Des 2026, 09.24"`, `parseBobot("45,5") -> 45.5`, `hitungTotal`.
- Data fiktif: prodi `TI-S1`, `SI-S1`, `MAN-S1`, `KED-S1`, `AKT-S1`, `HKM-S1`, `PGSD-S1`, `DKV-S1`; mapel `MAT-L`, `FIS`, `KIM`, `BIO`, `EKO`, `BING`, `IND`, `SOS`, `TIK`, `PJOK`; fakultas `FT`, `FEB`, `FKIP`, `FH`, `FISIP`, `FIK`.
- Semua baris contoh memakai `isContoh: true` pada minimal 3 item agar banner `DATA CONTOH` teruji.

**`UI-UX/assets/proto-core.js`**
- Namespace `window.SNBP` dengan modul tanpa dependensi eksternal.
- `HashRouter`, `ToastManager`, `ModalController`, `DrawerController`, `WeightMeter`, `CountUp`, `format`, `focusTrap`, `prefersReducedMotion`.
- Tidak berisi markup atau warna; setiap tema mengatur presentasi lewat CSS.

**`UI-UX/assets/gallery.css`**
- Gaya galeri yang netral (bukan salah satu tema): kanvas `#0E1117`, kartu gelap, tipografi system-ui, aksen putih.
- Grid 3 kolom >= 1440 px, 2 kolom 1024–1439 px, 1 kolom < 1024 px.
- Bingkai iframe dengan label, rasio 16:10, scroll internal; mode 1-up memakai lebar maksimum 1280 px dan tinggi 820 px.
- Toolbar sticky, responsif, target sentuh 44 px, focus ring jelas.

**`UI-UX/assets/gallery.js`**
- Menyimpan state `{ screen, viewport, mode, pilihan }` di `localStorage` dengan kunci `snbp.uiux.preview`.
- Menyinkronkan layar ke semua iframe melalui `postMessage`; menerima pesan `snbp:ready` dari demo.
- Tombol viewport mengubah lebar iframe (`360px`, `768px`, `1024px`, `100%`) dan menampilkan label lebar saat ini.
- Mode 1-up menyembunyikan dua iframe lain dan menampilkan pemilih tema.
- Tombol `Simpan Pilihan` menampilkan toast galeri dan menyimpan id tema; tidak mengubah `DESIGN.md`.
### Layar wajib di setiap `index.html` tema

**A. Masuk (`#masuk`)**
- Panel kiri (desktop) berisi identitas portal, satu kalimat nilai, dan tiga penanda kepercayaan (`Data referensi terpusat`, `Jejak audit lengkap`, `Validasi bobot presisi`); panel kanan berisi form.
- Form: NIP, segmented `Kata Sandi` / `PIN 6 digit`, input kredensial dengan tombol tampil/sembunyikan, ingat perangkat, tombol `Masuk dengan NIP`, divider, `Masuk dengan Google`.
- State demo: tombol `Isi kredensial demo` mengisi NIP `198704152010011002`; submit valid memindahkan ke `#daftar` dan menampilkan toast sukses; kredensial kosong menampilkan error inline; tautan `Lupa kata sandi?` hanya membuka panel bantuan, bukan alur baru.
- Catatan tegas: tidak ada tautan registrasi mandiri; akun Google harus terdaftar administrator.

**B. Daftar Pemetaan (`#daftar`)**
- Page head: judul, subtitle, tombol `Cetak Matriks` dan `Tambah Pemetaan`.
- Bento KPI: Total Pemetaan `128`, Status Aktif `112 / 128` dengan progress ring, Jalur `68 SMA · 60 SMK` dengan stacked bar, Validator TKA `34` dengan sparkline.
- Banner `DATA CONTOH` amber dengan aksi `Sembunyikan contoh`; chip `DATA CONTOH` pada baris terkait.
- Filter: pencarian, Program Studi, Mata Pelajaran, Jenis Sekolah, Status, tombol `Reset`; filter bekerja real-time dan menampilkan `n dari m pemetaan`.
- Tabel desktop: Prodi, Jenjang, Mapel 1 + bobot, Mapel 2 + bobot, Prestasi, Status, TKA, Diubah, Aksi. Angka `tabular-nums` rata kanan; sticky header.
- Mobile `< 768px`: tabel diganti `.mobile-cards`; setiap kartu memuat prodi, chip kode mapel, bobot, status, TKA, waktu, dan aksi.
- Aksi baris: `Ubah` membuka `#form` dengan data terisi; `Riwayat` membuka `#riwayat` terfilter; `Hapus` membuka modal konfirmasi yang menyebut nama prodi; toggle status memakai switch dan menghasilkan toast.
- Empty state: `Belum ada pemetaan yang cocok` + `Reset Filter`.
- Loading state: tiga skeleton baris; tombol refresh KPI memutar ikon 600 ms.

**C. Form Pemetaan (`#form`)**
- Empat langkah bernomor: 1 `Program Studi`, 2 `Mata Pelajaran`, 3 `Bobot Penilaian`, 4 `Ringkasan`.
- Step 1: dropdown prodi dengan pencarian; memilih prodi menampilkan ringkasan fakultas/jenjang.
- Step 2: Mapel 1 wajib, Mapel 2 opsional; opsi Mapel 1 yang sudah dipilih dinonaktifkan di Mapel 2; jika Mapel 2 kosong, input bobot 2 terkunci `0,00` dengan hint.
- Step 3: tiga input bobot dengan akhiran `%`, menerima koma/titik, maksimal 2 desimal, tidak membulatkan diam-diam; switch `Validator TKA`; dua dropdown predikat minimal (`Baik`, `Sangat Baik`, `Istimewa`) yang hanya tampil saat TKA aktif; status `Aktif`/`Nonaktif`; catatan.
- Panel kanan sticky (desktop): meter bobot langsung target **50,00%**, tiga segmen proporsional, status `Tepat & Valid` / `Kurang X` / `Kelebihan X`, ringkasan prodi + mapel + bobot, dan tombol `Tinjau & Simpan`.
- Mobile: ringkasan menjadi bottom sheet yang dapat dibuka lewat tombol `Lihat Ringkasan (50,00%)`.
- Tombol simpan hanya aktif saat total tepat `50.00`; klik membuka modal ringkasan; konfirmasi memindahkan ke `#daftar` dan menampilkan toast `Pemetaan berhasil disimpan`.
- State error: total `45,00` menampilkan selisih; `33,333` menampilkan pesan presisi; Mapel 2 kosong + bobot 2 > 0 ditolak.

**D. Log Perubahan (`#riwayat`)**
- Filter: pencarian pelaku/ID/isi, Tabel Target, Aksi, rentang waktu, tombol reset.
- Desktop: tabel dengan waktu mono, pelaku + NIP, aksi badge berwarna, tabel target, ringkasan diff `lama → baru`, dan tombol `Detail`.
- Baris diff dapat diperluas (accordion) menampilkan semua field yang berubah, bukan hanya ringkasan.
- Mobile: kartu bertumpuk dengan garis waktu vertikal dan chip aksi.
- Empty state dan skeleton.
- Ekspor CSV hanya simulasi (toast `Ekspor dimulai`) agar tidak menambah dependensi.

**E. Administrasi (`#admin`)**
- Tab referensi: `Fakultas`, `Program Studi`, `Mata Pelajaran`, `Pengguna`; tab aktif memakai indikator geser.
- Toolbar: pencarian, filter status, tombol `Tambah`, `Impor CSV`, `Unduh Template`.
- Tabel per tab dengan kolom relevan; chip `DATA CONTOH`; status aktif/nonaktif; aksi `Ubah`/`Hapus`.
- `Impor CSV` membuka modal dengan dropzone, daftar file, progress bar 0–100%, ringkasan valid/gagal, dan tombol `Konfirmasi Impor`; simulasi selesai menampilkan toast.
- `Tambah`/`Ubah` membuka panel samping (desktop) atau bottom sheet (mobile) dengan form dan validasi inline.
- `Hapus` memakai modal konfirmasi dengan nama entitas spesifik.
- Tab `Pengguna` menampilkan peran, email, fakultas, status, dan aksi nonaktifkan.

### Markup dan aset
- Semua ikon berupa inline SVG 16/18/20/24 px, `stroke="currentColor"`, `aria-hidden="true"` jika dekoratif.
- Tidak memakai gambar eksternal; ilustrasi login dibuat dengan CSS/SVG.
- Font dimuat dari Google Fonts hanya bila tersedia: `Fraunces`, `Space Grotesk`, `Manrope`, `Plus Jakarta Sans`, `JetBrains Mono`, `IBM Plex Mono`; fallback lokal wajib di token.
- Setiap halaman memakai `lang="id"`, meta viewport, meta description, dan `<title>` spesifik tema.

## [Functions]

Tidak ada fungsi Rust yang diubah. Semua fungsi baru berada di JavaScript vanilla dengan signature eksplisit.

### `UI-UX/assets/proto-core.js`

```js
// Router
SNBP.HashRouter({ screens, defaultScreen, onChange }) -> { start(), go(screen), current() }
// Menangani hashchange, validasi nama layar, scroll ke atas, fokus ke <h1> layar, dan menerima postMessage.

// Toast
SNBP.ToastManager({ region, max: 3, duration: 4000 }) -> {
  show(pesan, jenis = "info", opsi = {}),
  dismiss(id),
  pause(id),
  resume(id),
  clear()
}
// Membuat <div role="status">, antrean maksimal 3, progress ring, auto-dismiss yang berhenti saat hover/focus.

// Modal
SNBP.ModalController({ root, onOpen, onClose }) -> { open({ judul, isiHTML, labelKonfirmasi, bahaya }), close(), confirm() }
// Fokus trap, Escape, klik backdrop, mengembalikan fokus ke pemicu, `aria-modal="true"`.

// Drawer
SNBP.DrawerController({ drawer, backdrop, trigger, onToggle }) -> { open(), close(), toggle() }
// Body scroll lock, focus trap mobile, Escape, aria-expanded pada trigger.

// Meter bobot
SNBP.WeightMeter({ root, target = 50, segments, onChange }) -> {
  setValues({ b1, b2, prestasi }),
  values(),
  total(),
  isValid(),
  render()
}
// parseBobot menerima "12,5" dan "12.5"; menolak >2 desimal; segmen width proporsional; status ok/warn/err.

// Count-up
SNBP.CountUp({ element, from = 0, to, duration = 700, format = String }) -> { start(), cancel() }
// Memakai requestAnimationFrame; langsung menampilkan nilai akhir bila reduced motion.

// Utility
SNBP.parseBobot(raw) -> number | null
SNBP.formatBobot(n) -> "45,50"
SNBP.formatTanggal(iso) -> "11 Des 2026, 09.24"
SNBP.hitungTotal({ b1, b2, prestasi }) -> number
SNBP.prefersReducedMotion() -> boolean
SNBP.focusTrap(container) -> () => void
SNBP.debounce(fn, ms) -> Function
SNBP.escapeHTML(str) -> string
```

### `UI-UX/assets/demo-data.js`

```js
SNBP.DEMO = { pengguna, kpi, prodi, mapel, fakultas, jurusanSmk, pemetaan, riwayat, penggunaAdmin }
SNBP.validasiDemo() // melempar Error bila ada bobot yang jumlahnya bukan 50.00
SNBP.cariPemetaan(filter) -> Array<Pemetaan>
SNBP.cariRiwayat(filter) -> Array<Riwayat>
SNBP.cariReferensi(tab, q, status) -> Array
```

### `UI-UX/assets/gallery.js`

```js
initGaleri() // membaca localStorage, memasang toolbar, memuat iframe
setLayar(screen) // postMessage ke semua iframe + update tab aktif
setViewport(px | "penuh") // mengubah style width iframe
setMode("banding" | "fokus")
simpanPilihan(idTema) // localStorage + toast galeri
onIframeSiap(event) // menerima { type: "snbp:ready" } lalu mengirim layar aktif
resetGaleri() // kembali ke daftar, 3-up, viewport penuh
```

### `UI-UX/tema-01-karsa/app.js`

```js
initTemaKarsa()
renderDaftar(filter)          // tabel desktop + kartu mobile
renderRiwayat(filter)         // baris diff yang dapat diperluas
renderAdmin(tab, q, status)   // tabel referensi
pasangEventDaftar()           // filter, toggle status, hapus, navigasi
pasangEventForm()             // stepper, dropdown mapel, bobot, TKA, ringkasan
pasangEventAdmin()            // tab, impor CSV, panel CRUD
pasangMicrointeractions()     // count-up, underline sweep, hover rail, reveal
```

### `UI-UX/tema-02-observatory/app.js`

```js
initTemaObservatory()
renderDaftar(filter)          // tabel padat + sparkline + donut
renderRiwayat(filter)
renderAdmin(tab, q, status)
pasangCommandPalette()        // Ctrl+K, panah, Enter, Escape, daftar aksi
pasangSpotlight()             // pointer glow pada .kpi-tile dan .panel
pasangGauge()                 // animasi stroke-dasharray untuk total bobot
pasangEventForm()             // logika bobot sama dengan tema lain
```

### `UI-UX/tema-03-klarity/app.js`

```js
initTemaKlarity()
renderDaftar(filter)
renderRiwayat(filter)
renderAdmin(tab, q, status)
pasangBottomSheet()           // ringkasan form di mobile
pasangRevealOnScroll()        // IntersectionObserver, hormati reduced motion
pasangTilt()                  // transform maks 2 derajat pada kartu KPI
pasangEventForm()
```

### Fungsi yang tidak diubah
- Tidak ada fungsi Rust yang dimodifikasi atau dihapus.
- `crates/frontend/src/pages/*`, `components/*`, `state.rs`, `api.rs`, `styles/app.css`, dan `DESIGN.md` tidak disentuh.

## [Classes]

Tidak ada kelas Rust yang ditambah, diubah, atau dihapus. "Class" di sini mencakup kelas CSS dan konstruktor JavaScript.

### Kelas CSS baru (per tema, nama sama agar mudah dibandingkan)

| Kelompok | Kelas | Tanggung jawab |
|---|---|---|
| Shell | `.app-shell`, `.topbar`, `.brand`, `.rail`, `.rail-link`, `.shell-body`, `.main`, `.page` | Kerangka aplikasi, navigasi desktop/mobile |
| Layar | `.screen`, `.screen[hidden]`, `.page-head`, `.page-title`, `.page-sub`, `.page-actions` | Perpindahan layar dan judul |
| Bento | `.bento`, `.kpi-tile`, `.kpi-tile--wide`, `.kpi-label`, `.kpi-value`, `.kpi-delta`, `.sparkline`, `.ring` | Ringkasan statistik |
| Panel | `.panel`, `.panel-head`, `.panel-title`, `.panel-body`, `.toolbar` | Wadah konten |
| Filter | `.filter-bar`, `.filter-field`, `.search-field`, `.chip-filter`, `.filter-meta` | Pencarian dan filter |
| Tabel | `.table-wrap`, `.data-table`, `.num`, `.row-actions`, `.status-cell`, `.tka-badge` | Tabel desktop |
| Kartu mobile | `.mobile-cards`, `.data-card`, `.card-row`, `.card-actions` | Tabel adaptif |
| Form | `.form-grid`, `.field`, `.field-label`, `.input`, `.select`, `.textarea`, `.field-hint`, `.field-error`, `.input-wrap`, `.suffix` | Kontrol form |
| Dropdown | `.dropdown`, `.dropdown-trigger`, `.dropdown-popover`, `.dropdown-option`, `.dropdown-search` | Dropdown kustom dengan keyboard |
| Pilihan | `.segmented`, `.segmented-thumb`, `.segment`, `.choice-pill`, `.toggle` | Tab dan switch |
| Meter | `.meter`, `.meter-head`, `.meter-bar`, `.meter-seg-1`, `.meter-seg-2`, `.meter-seg-p`, `.meter-status`, `.meter-ticks` | Visual bobot 50,00% |
| Ringkasan | `.summary`, `.summary-row`, `.summary-total`, `.summary-sticky`, `.sheet` | Panel ringkasan form |
| Status | `.badge`, `.badge--aktif`, `.badge--nonaktif`, `.badge--contoh`, `.badge--tka`, `.aksi-badge` | Status dan audit |
| Diff | `.diff`, `.diff-row`, `.diff-old`, `.diff-new`, `.diff-arrow` | Perbandingan nilai audit |
| Overlay | `.modal-backdrop`, `.modal`, `.modal-head`, `.modal-actions`, `.drawer`, `.backdrop`, `.toast-region`, `.toast` | Modal, drawer, toast |
| Feedback | `.skeleton`, `.empty`, `.banner`, `.banner--warning`, `.banner--danger`, `.banner--success` | Loading, kosong, peringatan |
| Utilitas | `.mono`, `.num`, `.muted`, `.sr-only`, `.stack`, `.cluster`, `.grid-2`, `.grid-3` | Tipografi dan layout |
| Motion | `.reveal`, `.is-visible`, `.pressed`, `.is-loading`, `.is-saved` | Hook animasi |

### Konstruktor JavaScript baru (pola fungsi pabrik, bukan `class` ES untuk menjaga kompatibilitas)

| Nama | File | Metode kunci |
|---|---|---|
| `SNBP.HashRouter` | `assets/proto-core.js` | `start`, `go`, `current` |
| `SNBP.ToastManager` | `assets/proto-core.js` | `show`, `dismiss`, `pause`, `resume`, `clear` |
| `SNBP.ModalController` | `assets/proto-core.js` | `open`, `close`, `confirm` |
| `SNBP.DrawerController` | `assets/proto-core.js` | `open`, `close`, `toggle` |
| `SNBP.WeightMeter` | `assets/proto-core.js` | `setValues`, `values`, `total`, `isValid`, `render` |
| `SNBP.CountUp` | `assets/proto-core.js` | `start`, `cancel` |
| `Galeri` | `assets/gallery.js` | `init`, `setLayar`, `setViewport`, `setMode`, `simpanPilihan`, `reset` |
| `TemaKarsa` | `tema-01-karsa/app.js` | `init`, `renderDaftar`, `renderRiwayat`, `renderAdmin` |
| `TemaObservatory` | `tema-02-observatory/app.js` | `init`, `renderDaftar`, `renderRiwayat`, `renderAdmin`, `openPalette` |
| `TemaKlarity` | `tema-03-klarity/app.js` | `init`, `renderDaftar`, `renderRiwayat`, `renderAdmin`, `openSheet` |

### Kelas yang tidak diubah
- Tidak ada kelas CSS produksi di `crates/frontend/styles/app.css` yang diubah.
- Tidak ada komponen Leptos (`AppShell`, `DropdownSelect`, `ModalKonfirmasi`, `BadgeContoh`) yang diubah pada tahap ini.

## [Dependencies]

**Tidak ada dependency baru** untuk Rust, Cargo, npm, atau Trunk. Prototipe harus berjalan dengan membuka file melalui server statis sederhana.

- **Runtime:** browser modern (Chrome/Edge 120+, Firefox 120+, Safari 17+) dengan dukungan CSS custom properties, `:has()` opsional, `dialog` tidak diwajibkan, `IntersectionObserver`, dan `postMessage`.
- **Font:** Google Fonts opsional melalui `<link rel="preconnect">` dan `display=swap`; fallback wajib:
  - Karsa: `Fraunces, Georgia, serif`; `Plus Jakarta Sans, Segoe UI, sans-serif`; `JetBrains Mono, Cascadia Mono, monospace`.
  - Observatory: `Space Grotesk, Segoe UI, sans-serif`; `JetBrains Mono, Cascadia Mono, monospace`.
  - Klarity: `Manrope, Segoe UI, sans-serif`; `IBM Plex Mono, Cascadia Mono, monospace`.
- **Ikon:** inline SVG; tidak memakai paket ikon.
- **Data:** `assets/demo-data.js`; tidak ada API, database, atau autentikasi nyata.
- **Server statis:** `python -m http.server` (Python 3.14 tersedia di environment) atau `npx serve`; tidak menambah `package.json`.
- **Playwright** yang sudah ada di `tests/playwright/node_modules` hanya dipakai untuk verifikasi ad-hoc; tidak ada test baru yang dijalankan otomatis oleh `playwright.config.ts` aplikasi.
- **Tidak boleh** menambah `package.json`, `node_modules`, `Cargo.toml`, atau mengubah `Cargo.lock`.

## [Testing]

### 1. Menjalankan prototipe
```powershell
# dari root repository
python -m http.server 8080 --directory UI-UX
# buka http://localhost:8080/
```
Validasi juga setiap tema langsung:
- `http://localhost:8080/tema-01-karsa/index.html`
- `http://localhost:8080/tema-02-observatory/index.html`
- `http://localhost:8080/tema-03-klarity/index.html`

### 2. Matriks fungsional wajib per tema
| Skenario | Kriteria lulus |
|---|---|
| Navigasi hash | Lima layar dapat dibuka via nav, tombol back/forward browser bekerja, judul layar menerima fokus |
| Login | Segmented Kata Sandi/PIN berganti, toggle lihat sandi bekerja, submit valid -> `#daftar` + toast, submit kosong -> error inline |
| Filter daftar | Pencarian + 4 filter mempersempit baris, counter `n dari m` benar, reset memulihkan semua |
| Aksi daftar | Toggle status mengubah badge + toast; hapus membuka modal dan hanya menghapus setelah konfirmasi; `Ubah` mengisi form |
| Form langkah | Stepper menandai langkah selesai; Mapel 2 kosong mengunci bobot 2 = `0,00`; mapel duplikat ditolak |
| Validasi bobot | `12,5` diterima; `12,333` ditolak dengan pesan; total `45,00` menampilkan kekurangan `5,00`; total `50,00` mengaktifkan simpan |
| Simpan | Modal ringkasan menampilkan prodi, mapel, bobot, status, total `50,00`; konfirmasi -> daftar + toast sukses |
| Riwayat | Filter bekerja; baris diff dapat diperluas; format waktu dan NIP memakai mono |
| Admin | Empat tab berganti; impor CSV simulasi mencapai 100%; panel CRUD dapat dibuka/ditutup; hapus memakai konfirmasi |
| Mobile | Di 360 px, tabel berubah menjadi kartu, drawer/bottom-nav dapat dibuka, tidak ada horizontal scroll |
| Embed | `?embed=1` menyembunyikan elemen demo-only; pesan `snbp:ready` diterima galeri; `postMessage` mengganti layar |

### 3. Matriks responsif
Uji setiap tema pada lebar: `360`, `390`, `414`, `768`, `1024`, `1280`, `1440`, `1920`.
- 360–767: satu kolom, bottom-nav/drawer, kartu, tombol target minimal 44 px, padding 16 px.
- 768–1023: dua kolom bento, filter 2 kolom, sidebar menjadi drawer/rail ringkas.
- >= 1024: sidebar/rail tetap, panel ringkasan form sticky, tabel penuh.
- Tidak boleh ada `overflow-x` pada `document.documentElement` di semua lebar.

### 4. Aksesibilitas
- Semua kontrol dapat dijangkau `Tab`, urutan fokus logis, `focus-visible` terlihat (ring minimal 2 px + offset).
- `Escape` menutup modal/drawer/command palette; fokus kembali ke pemicu.
- `aria-expanded`, `aria-controls`, `aria-selected`, `aria-current`, `aria-live` pada meter/toast, `role="dialog"` + `aria-modal="true"`.
- Kontras teks body >= 4.5:1 dan teks besar >= 3:1 pada ketiga tema, termasuk mode gelap Observatory.
- `prefers-reduced-motion: reduce` mematikan count-up, spotlight, tilt, reveal, gauge, dan transisi; konten tetap tampil.
- Form memakai `<label for>` nyata, bukan placeholder sebagai label; error dihubungkan dengan `aria-describedby` dan `aria-invalid`.
- Uji dengan keyboard saja dan zoom 200%.

### 5. Performa dan ketahanan
- Budget: CSS per tema <= 45 KB, JS per tema <= 30 KB (source, tanpa minify), total aset non-font <= 250 KB.
- Tidak ada layout shift saat font gagal dimuat; fallback terukur.
- Tidak ada error di console; tidak ada request 404; tidak ada dependensi jaringan selain Google Fonts opsional.
- Uji dengan cache dinonaktifkan dan dengan font diblokir; layout tetap utuh.

### 6. Verifikasi otomatis ad-hoc (tanpa dependency baru)
Gunakan Playwright yang sudah terpasang di `tests/playwright/node_modules` lewat skrip sementara di `%TEMP%`:
- Buka galeri dan tiga tema, tunggu `networkidle`.
- Assert tidak ada `console.error` dan `pageerror`.
- Screenshot `360x800`, `768x1024`, `1440x900` untuk setiap tema dan layar.
- Klik tab layar galeri, pastikan iframe berganti (`#daftar` -> `#form`).
- Evaluasi `document.documentElement.scrollWidth <= window.innerWidth + 1`.
- Uji `reducedMotion: "reduce"` dan pastikan elemen utama tetap terlihat.
Skrip dan screenshot sementara tidak dikomit; hasilnya dilampirkan pada ringkasan implementasi.

### 7. Regression aplikasi produksi
- Jalankan `cargo check` setelah prototipe selesai untuk memastikan tidak ada file Rust yang tersentuh secara tidak sengaja.
- Jalankan `git status --short` dan pastikan hanya folder `UI-UX/` serta `implementation_plan.md` yang berubah.
- Test Playwright aplikasi yang ada tidak dijalankan ulang karena tidak ada perubahan pada aplikasi; jika ada perubahan tak terduga, jalankan `npm test` di `tests/playwright`.

## [Implementation Order]

1. **Siapkan kerangka dan data.** Buat `UI-UX/`, `assets/demo-data.js`, dan `assets/proto-core.js`; validasi semua total bobot demo tepat `50.00` dan formatter Indonesia.
2. **Bangun galeri.** Buat `UI-UX/index.html`, `assets/gallery.css`, dan `assets/gallery.js` dengan tiga iframe placeholder, toolbar sinkronisasi, mode 3-up/1-up, dan persist pilihan.
3. **Tema 1 — Karsa.** Implementasikan markup lima layar, token dan komponen CSS, lalu interaksi: router, login, filter, form meter, riwayat, admin.
4. **Tema 2 — Observatory.** Implementasikan shell rail, bento gelap, tabel padat, command palette, spotlight, gauge, dan seluruh alur fungsional yang sama.
5. **Tema 3 — Klarity.** Implementasikan sidebar mengambang, bottom-nav, bottom sheet, floating label, reveal, tilt, dan seluruh alur fungsional.
6. **Satukan microinteraction.** Pastikan toast, modal, drawer, meter, count-up, dan focus management konsisten; tambahkan `prefers-reduced-motion` di ketiga tema.
7. **Isi `UI-UX/README.md`.** Dokumentasikan cara menjalankan, rasional tema, rubrik keputusan, checklist QA, dan catatan 50,00%.
8. **QA responsif dan aksesibilitas.** Uji matriks 360–1920 px, keyboard, kontras, reduced motion, dan jalankan smoke Playwright ad-hoc.
9. **Perbaikan akhir.** Hilangkan error console, overflow, teks terpotong, target sentuh < 44 px, dan perbedaan perilaku antar-tema.
10. **Serahkan keputusan.** Tampilkan galeri, rangkum trade-off, dan minta pengguna memilih tema. Setelah tema dipilih, baru susun rencana adopsi terpisah ke `crates/frontend` (tidak dieksekusi pada plan ini).

### Estimasi dan risiko
- **Volume:** 15 file baru, sekitar 5.000–7.000 baris total (HTML 3×~700, CSS 3×~900, JS 3×~350, shared ~700).
- **Risiko utama:** duplikasi logika bobot di tiga `app.js`. Mitigasi: `proto-core.js` sebagai satu-satunya implementasi `WeightMeter` dan parser.
- **Risiko iframe:** `postMessage` gagal di `file://`. Mitigasi: README mewajibkan server statis; galeri menampilkan fallback tautan langsung.
- **Risiko font:** koneksi lambat membuat judul bergeser. Mitigasi: `font-display: swap`, fallback metrik mirip, dan `preconnect`.
- **Risiko motion berlebihan:** mitigasi dengan batas durasi, maksimal 6 elemen stagger, dan reduced-motion wajib.
- **Risiko cakupan:** lima layar per tema bisa melebar. Mitigasi: fitur non-inti (cetak, ekspor nyata, upload nyata) hanya simulasi/toast dan ditandai di README.

## [Decision Rubric]

Setelah ketiga tema dapat dibuka, nilai pada skala 1–5:

| Kriteria | Bobot | Pertanyaan kunci |
|---|---|---|
| Kejelasan data | 30% | Apakah bobot, status, dan diff audit langsung terbaca tanpa usaha? |
| Kepercayaan institusional | 20% | Apakah terasa layak untuk portal resmi universitas? |
| Efisiensi kerja harian | 20% | Apakah filter, simpan, dan audit lebih cepat daripada tampilan sekarang? |
| Responsivitas & mobile | 15% | Apakah 360 px tetap nyaman dan tanpa scroll horizontal? |
| Microinteraction yang membantu | 10% | Apakah animasi memperjelas state, bukan menunda? |
| Biaya adopsi ke Leptos | 5% | Seberapa mudah token dan komponen dipetakan ke `app.css`? |

Rekomendasi awal untuk didiskusikan: **Karsa** bila prioritasnya citra institusional dan keterbacaan; **Observatory** bila pengguna adalah operator data harian; **Klarity** bila adopsi mobile dan pengguna non-teknis menjadi prioritas. Keputusan akhir tetap milik pengguna setelah melihat galeri.
