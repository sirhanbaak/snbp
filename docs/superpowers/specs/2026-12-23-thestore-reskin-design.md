# Re-skin Visual Frontend Mengacu thestore.cloud

Tanggal: 2026-12-23 · Status: disetujui (opsi "re-skin visual penuh, struktur tetap" dipilih pengguna)

## Intent
Mengadopsi bahasa visual thestore.cloud (storefront gelap beraksen lime) ke portal
akademik SNBP UNTAN, tanpa mengubah struktur/layout halaman dan tanpa mengubah
mekanisme dark/light mode yang sudah ada (`data-theme="dark"` + localStorage `snbp_theme`).

## Goals
- Palet gelap nyaris hitam (nuansa hijau zaitun) + aksen lime; mode terang kertas hangat + lime tua yang terbaca.
- Tombol utama lime dengan teks gelap di kedua tema (khas thestore).
- Heading memakai Space Grotesk (display), body Plus Jakarta Sans, angka/chip JetBrains Mono.
- Kartu hero KPI gelap dengan aksen lime di kedua tema; badge pil berbingkai tipis.
- Warna 3 jalur kurikulum (Kurtilas/KM/SMK) jadi token `--color-track-1/2/3` dan konsisten
  antara donut SVG, swatch legend, meter bar, dan mini weight bar.

## Non-goals / Anti-goals
- Tidak meniru struktur storefront (katalog produk, QRIS, hero marketing).
- Tidak mengubah routing, logika, API, atau mekanisme tema di `state.rs`.
- Tidak mengubah layout/responsive breakpoint; cetak A4 lanskap tetap hitam-putih terbaca.

## Constraints
- Leptos CSR + Trunk; seluruh gaya terpusat di `crates/frontend/styles/app.css`.
- `var()` tidak valid di atribut presentasi SVG → pakai atribut `style` untuk stroke token.
- Verifikasi tiered AGENTS.md: perubahan frontend saja → `trunk build` dev.

## Keputusan desain
- Light: canvas `#f4f6ec`, panel `#ffffff`, ink `#171b0d`, primary (teks/tautan) `#4d7c0f`,
  accent (isi) `#a3e635` + on-accent `#1a2005`.
- Dark: canvas `#0b0d08`, panel `#14170e`, ink `#eef2e2`, primary/accent `#c8f169`
  + on-accent `#1a2005`.
- Track: light `#65a30d` / `#6d28d9` / `#0f766e`; dark `#a3e635` / `#a78bfa` / `#2dd4bf`
  dengan token `--color-on-track-*` untuk teks di atas segmen meter.
- Hero KPI: latar tetap `#12150c` (kedua tema), kicker/progress lime `#c8f169`.
- Cetak: override `--color-primary: #3f6212`, tint `#f1f6e3`, accent `#3f6212`.
- Success tetap teal agar terbedakan dari aksen lime; warning amber & danger merah tetap.

## Sisa untuk implementer
Tidak ada keputusan terbuka; detail nilai shadow/ring mengikuti token di atas.

## Tambahan 2026-12-23 — Login split screen + partikel
- Layout login menjadi grid dua kolom: kartu form kiri, tipografi display "SN"/"BP"
  (Space Grotesk 700, leading 0.85, "BP" menjorok satu langkah) memenuhi kolom kanan,
  dengan caption mono + garis lime. Hero disembunyikan <1024px (form kembali centered).
- Masking dalam glif: dua lapis `background-clip: text` — gradien lime→teal yang
  menyapu + kisi titik putih yang hanyut (kelipatan 22px agar loop mulus), menggemakan
  partikel latar. Animasi: entrance stagger, apung pelan, drift masking.
- Partikel: komponen `LatarPartikel` (canvas fixed z-0, konten z-1), 36–90 titik
  mengikuti luas layar, interval 33ms (~30fps), warna mengikuti tema via signal
  `tema_gelap`, berhenti saat tab hidden, satu frame statis untuk
  `prefers-reduced-motion`, cleanup interval + listener saat unmount.
- Topbar/footer/kartu login dibuat glassy (color-mix + backdrop-blur) agar partikel
  tembus samar tanpa menutupi konten.
- Revisi: default aplikasi mode gelap (`tema_gelap` awal `true`, `data-theme="dark"`
  di HTML agar tanpa kilatan terang). Preferensi disimpan di kunci localStorage
  `snbp_theme_v2` sehingga nilai "light" lama dari sesi uji tidak menimpa default;
  `color-scheme` CSS mengikuti tema.
  Split screen dicerminkan: hero SN/BP di kiri (rata kanan menghadap form, "BP" menjorok
  kiri), kartu form di kanan. Font hero diganti ke Unbounded 900 (lebih tebal & lebar)
  dengan kisi titik 2px/26px agar masking di dalam glif terbaca jelas.
- Partikel revisi: gerak berbasis sudut (melengkung + kejutan belok acak, kecepatan
  0.35–1.8 px/frame ≈ 3× lebih cepat), jejak ekor komet mengikuti laju sesaat,
  jumlah 48–120 titik (1 per 16.000 px²), kedip lebih cepat.