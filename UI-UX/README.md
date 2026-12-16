# UI-UX · Tiga Arah Desain Portal Pemetaan SNBP

Folder ini berisi tiga prototipe antarmuka **HTML + CSS + JavaScript vanilla** yang dapat dijalankan untuk Portal Pemetaan Mata Pelajaran & Bobot SNBP, plus galeri pembanding. Tujuannya memilih satu arah visual sebelum adopsi ke aplikasi Leptos di `crates/frontend`.

## Menjalankan

Dari root repository:

```powershell
python -m http.server 8080 --directory UI-UX
# buka http://localhost:8080/
```

Alternatif: `npx serve UI-UX`, atau server statis apa pun.

> **Jangan membuka file lewat `file://`.** Galeri memakai `<iframe>` dan `postMessage` untuk menyinkronkan layar; beberapa peramban membatasi keduanya pada protokol file. Font Google hanya opsional — fallback sistem sudah diatur di token.

Demo langsung per tema:
- `http://localhost:8080/tema-01-karsa/index.html`
- `http://localhost:8080/tema-02-observatory/index.html`
- `http://localhost:8080/tema-03-klarity/index.html`

Setiap demo menerima hash `#masuk`, `#daftar`, `#form`, `#riwayat`, `#admin` dan parameter `?embed=1` untuk mode tertanam.

## Tiga Tema

| Tema | Kepribadian | Tipografi | Kekuatan | Cocok bila |
|---|---|---|---|---|
| **Karsa** | Editorial akademik hangat, "buku induk modern" | Fraunces + Plus Jakarta Sans + JetBrains Mono | Keterbacaan tabel panjang, kesan institusional | Prioritas citra resmi universitas |
| **Observatory** | Command center gelap, analitis | Space Grotesk + JetBrains Mono | Kepadatan data, command palette `Ctrl+K`, spotlight | Operator data kerja harian |
| **Klarity** | Soft structural, tenang, mobile-first | Manrope + IBM Plex Mono | Bottom-nav mobile, kartu lembut, reveal halus | Adopsi luas dan pengguna non-teknis |

### Karsa
Kertas krem, tinta arang, kobalt dan marigold. Bento KPI asimetris dengan aksen garis tepi, tabel bergaris tipis hangat, dan underline navigasi yang menggambar saat hover. Motion 150–220 ms; fokus pada angka yang tenang dan mudah dipindai.

### Observatory
Latar grafit malam dengan rail ikon, panel bento bercahaya tipis, donut/ring, dan status sinkron. Aksen cyan, lime, dan amber. Microinteraction khas: palet perintah `⌘K`, spotlight kursor pada kartu (dimatikan otomatis saat reduced motion), dan breadcrumb yang mengikuti layar.

### Klarity
Porselen lembut dengan mesh gradient indigo–teal redup, kartu radius 18–20 px, ikon membulat, dan FAB navigasi bawah pada mobile. Aksen indigo, teal, apricot. Microinteraction khas: reveal saat menggulir (`IntersectionObserver`), tilt kartu maksimal ±1°, dan segmen pil yang morph.

## Aturan Data

- Seluruh entitas adalah **data fiktif** dan ditandai `DATA CONTOH`. Tidak ada data mahasiswa atau peserta SNBP sungguhan.
- **Total bobot wajib tepat 50,00%** (sesuai `crates/shared/src/validation.rs`), bukan 100,00%. `assets/demo-data.js` memvalidasi setiap baris saat dimuat dan melaporkan ke console bila ada yang tidak 50,00.
- Bobot menerima koma Indonesia (`12,5`) maupun titik (`12.5`), maksimal dua desimal, dan tidak pernah dibulatkan diam-diam.
- Bila hanya satu mata pelajaran dipilih, bobot Mapel 2 terkunci `0,00%`.

## Struktur

```text
UI-UX/
├── index.html                 Galeri pembanding
├── README.md
├── assets/
│   ├── gallery.css            Gaya galeri
│   ├── gallery.js             Sinkronisasi layar, mode 3-up/fokus, viewport, localStorage
│   ├── demo-data.js           Data fiktif, formatter Indonesia, pencarian/filter
│   ├── proto-core.js          Router, toast, modal, validasi bobot, render tabel
│   └── proto-components.css   Lapisan komponen bersama (memakai token tiap tema)
├── tema-01-karsa/             index.html · styles.css · app.js
├── tema-02-observatory/       index.html · styles.css · app.js
└── tema-03-klarity/           index.html · styles.css · app.js
```

Setiap tema memuat urutan skrip yang sama: `demo-data.js` → `proto-core.js` → `app.js`.

## Lima Layar per Tema

1. **Masuk** (`#masuk`) — NIP + kata sandi/PIN, toggle tampilkan sandi, isi kredensial demo, tombol Google. Tidak ada pendaftaran mandiri.
2. **Daftar Pemetaan** (`#daftar`) — KPI, banner data contoh, pencarian + empat filter, tabel desktop, kartu mobile, toggle status, hapus dengan konfirmasi.
3. **Form Pemetaan** (`#form`) — empat langkah, drop-down prodi dan mapel, kunci bobot Mapel 2, meter bobot langsung menuju 50,00%, validasi desimal, switch TKA, ringkasan sebelum simpan.
4. **Log Perubahan** (`#riwayat`) — filter pelaku/tabel/aksi, diff lama → baru yang dapat diperluas, kartu mobile.
5. **Administrasi** (`#admin`) — tab Fakultas, Program Studi, Mata Pelajaran, Pengguna; tambah, impor CSV simulasi, hapus dengan konfirmasi.

## Rubrik Memilih Tema

Nilai 1–5:

| Kriteria | Bobot | Pertanyaan kunci |
|---|---|---|
| Kejelasan data | 30% | Apakah bobot, status, dan diff audit langsung terbaca? |
| Kepercayaan institusional | 20% | Apakah terasa layak untuk portal resmi universitas? |
| Efisiensi kerja harian | 20% | Apakah filter, simpan, dan audit lebih cepat? |
| Responsivitas & mobile | 15% | Apakah 360 px tetap nyaman tanpa scroll horizontal? |
| Microinteraction yang membantu | 10% | Apakah animasi memperjelas state, bukan menunda? |
| Biaya adopsi ke Leptos | 5% | Seberapa mudah token dipetakan ke `app.css`? |

## Checklist QA (sudah diuji saat pembuatan)

- [x] Tidak ada error console / `pageerror` di galeri dan ketiga tema.
- [x] Tidak ada horizontal overflow pada 1440 px dan 390 px (uji otomatis), layout 360 px (uji interaksi).
- [x] Filter pencarian dan status mempersempit baris dengan benar.
- [x] Toggle status mengubah badge dan memunculkan toast.
- [x] Hapus membuka modal dan batal mempertahankan baris.
- [x] Diff audit dapat diperluas.
- [x] Form: total 50,00 mengaktifkan simpan; 45,00 menampilkan "Kurang 5,00"; lebih dari 2 desimal ditolak.
- [x] Simpan menampilkan ringkasan lalu kembali ke daftar.
- [x] Tab admin berganti header dan jumlah baris.
- [x] Mobile: tabel tersembunyi, kartu tampil.
- [x] Galeri menyinkronkan layar ke ketiga iframe; mode fokus menampilkan satu tema.
- [x] `prefers-reduced-motion` mematikan reveal, tilt, spotlight, dan hitung naik.
- [x] Navigasi keyboard dan `aria-current`/`aria-selected`/`aria-expanded` terpasang.

## Setelah Tema Dipilih (belum dieksekusi)

Langkah adopsi berikutnya adalah pekerjaan terpisah dan memerlukan konfirmasi:

1. Pindahkan token pemenang ke `:root` `crates/frontend/styles/app.css` atau file token baru.
2. Petakan komponen bersama ke markup Leptos (`AppShell`, `DropdownSelect`, `ModalKonfirmasi`, halaman-halaman).
3. Perbarui `DESIGN.md` (termasuk koreksi target bobot 50,00%) dan tambahkan catatan migrasi.
4. Jalankan ulang test Playwright aplikasi di `tests/playwright/e2e.spec.ts`.