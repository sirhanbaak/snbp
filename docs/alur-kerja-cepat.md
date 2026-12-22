# Alur Kerja Cepat Frontend SNBP

Panduan ini menjelaskan cara melihat perubahan kode `crates/frontend` dalam hitungan detik,
bukan menit, beserta angka pengukuran nyata di mesin pengembangan (Intel Core Ultra 7 155H,
22 logical core, 31 GB RAM, Windows + PowerShell 5.1).

## 1. Angka pengukuran (sebelum vs sesudah optimasi)

| Skenario | Sebelum | Sesudah |
|---|---|---|
| `trunk build --release` setelah ubah **1 file `.rs`** | **706,8 dtk (±11,8 menit)** | **16,8 dtk** (`--cargo-profile release-fast`); kini **±25–40 dtk** untuk target produksi `index.html` (`data-wasm-opt="z"`) dan **8,3 dtk** untuk `index-dev.html` (`data-wasm-opt="1"`) — lihat §5 |
| Ukuran bundel WASM produksi | 3,1 MB (sebelum batch §5) | **2,12 MB** mentah (profil `release`), **2,24 MB** untuk `release-fast`, **657 KB** saat dikirim dengan brotli |
| `trunk serve` auto-rebuild saat file disimpan | — | **2,7 dtk** (dev build) / **8,3 dtk** (release-fast + `index-dev.html`) |
| `trunk build` (dev) setelah ubah **1 file `.rs`** | 9–14 dtk, tetapi WASM `dist` **320,7 MB** | **8,7 dtk**, WASM **46,6 MB** (`data-no-demangle`) |
| `trunk build` (dev) setelah ubah **CSS saja** | ±10 dtk | **9,7 dtk** |
| Build dev **cold** (setelah cache debug terhapus) | **418,8 dtk (7 menit)** | tidak terjadi lagi (cache debug tidak dihapus) |

Penyebab utama lambatnya sebelumnya:

1. `trunk build --release` (dan `Dockerfile.vercel`) memakai `[profile.release]` yang **tanpa**
   `incremental`, sehingga compiler meng-opt ulang seluruh crate `frontend` (Leptos + leptos_router
   + halaman) setiap kali satu file berubah → ±12 menit.
2. `crates/frontend/build.rs` lama menghapus `target/wasm32-unknown-unknown/debug` dan
   `target/wasm-bindgen/debug` setiap kali `PROFILE=release`, sehingga kembali ke mode dev selalu
   menjadi *cold build* ±7 menit.
3. Build dev tanpa `data-no-demangle` menghasilkan WASM **320,7 MB** (custom section `name`
   312,6 MB) → halaman lambat dimuat dan E2E timeout.

## 2. Yang diubah

| Berkas | Perubahan |
|---|---|
| `Cargo.toml` | (a) `[profile.release-fast]` (`inherits = "release"`, `incremental = true`, `lto = false`, `codegen-units = 16`) khusus build lokal berulang; (b) `[profile.release]` kini dioptimasi untuk bundel WASM (LTO fat, 1 unit kode, `opt-level = "s"`, `panic = "abort"`); (c) `[profile.backend-release]` untuk binary server (opt-level 3, LTO tipis, `panic = "unwind"`) — lihat §5. |
| `crates/frontend/build.rs` | Tidak lagi menghapus cache debug (`wasm32-unknown-unknown/debug`, `wasm-bindgen/debug`) saat `PROFILE=release`. |
| `crates/frontend/index.html` | `<link data-trunk rel="rust" data-no-demangle />` → WASM dev 320,7 MB → 46,6 MB. |
| `scripts/dev-frontend.ps1` | Skrip bantu `trunk serve` mode cepat. |
| `.gitignore` | Tambah `crates/frontend/dist-dev/`. |

## 3. Cara pakai sehari-hari

### A. Sedang mengubah kode frontend (paling cepat, ±3 dtk/reload)

Terminal 1 — backend (sekali saja, biarkan berjalan):

```powershell
cd d:\PROJECTS\AI\SNBP-Deep
.\target\debug\backend.exe --serve
```

Terminal 2 — dev server dengan auto-reload:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\dev-frontend.ps1
```

Buka **http://127.0.0.1:8081**. Setiap simpan file di `crates/frontend` → rebuild + reload
otomatis. Skrip default memakai target `index-dev.html` (cermin `index.html` dengan
`data-wasm-opt="1"`) + profil `release-fast`: reload **±8 dtk** dengan WASM **±2,6 MB**, jadi
tetap ringan seperti pratinjau produksi. Untuk siklus tercepat pakai `-DevBuild` (**±3 dtk**,
WASM debug 46,6 MB). Permintaan `/api/*` diteruskan ke backend 8080 (lihat `[[proxy]]` di
`crates/frontend/Trunk.toml`). Output masuk `crates/frontend/dist-dev` sehingga **tidak**
menimpa `dist` yang dipakai backend 8080.

> Opsi `-DevBuild` pada skrip memakai build debug biasa jika sedang menelusuri panic/stacktrace
> WASM. WASM debug kini 46,6 MB (bukan 320 MB) berkat `data-no-demangle`.

### B. Ingin mengecek lewat backend 8080 (seperti pratinjau produksi)

```powershell
cd d:\PROJECTS\AI\SNBP-Deep\crates\frontend
trunk build --release --cargo-profile release-fast
```

Rebuild setelah ubah 1 file: **±25–40 dtk** karena target `index.html` memakai `wasm-opt -Oz`
(produksi). Hasilnya bundel WASM **2,24 MB** yang langsung disajikan backend 8080 (tidak perlu
restart backend — `ServeDir` membaca berkas dari disk). Lakukan *hard refresh* `Ctrl+Shift+R` di
browser. Untuk iterasi cepat pakai §3A (`index-dev.html`), bukan perintah ini.

### C. Sebelum commit / E2E / deploy

Gunakan perintah standar tanpa profil khusus (tetap seperti `AGENTS.md`):

```powershell
cd d:\PROJECTS\AI\SNBP-Deep\crates\frontend
trunk build --release
```

Profil `release` memakai LTO fat + satu unit kode + `wasm-opt -Oz`; terukur **618,6 dtk
(10 mnt 19 dtk)** dari cold (profil berubah), termasuk unduhan binaryen saat pertama kali. Karena
profil ini tanpa `incremental`, setiap perubahan kode memaksa kompilasi ulang penuh — jalankan
hanya pada gate akhir, bukan setiap simpan.

## 4. Catatan penting

- `trunk serve` menulis ke folder `--dist`. Skrip ini memakai `dist-dev` agar `dist` (dipakai
  backend 8080) aman.
- Cache `target/wasm32-unknown-unknown/{debug,release-fast}` dan `target/wasm-bindgen/*` akan
  tumbuh. Bersihkan sesekali bila disk menipis:
  `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\clean-target.ps1` (tanpa `-Full`).
- `Dockerfile.vercel` memakai `trunk build --release` (untuk WASM) dan `cargo build --profile backend-release`
  (untuk binary server); keduanya dijelaskan di §5.
- `data-no-demangle` hanya mempengaruhi penamaan simbol (tidak wajib untuk debugging baris),
  dipakai di build dev maupun release; tidak ada perubahan perilaku aplikasi.
- `target/` tidak menggunung lagi: hook `post_build` Trunk (khusus Windows) memanggil
  `scripts/prune-target.ps1` setiap rebuild dan membuang `deps` tanpa pasangan `.fingerprint`
  serta folder `incremental/<crate>-<hash>` lama. `scripts/clean-target.ps1` (akhir fase) kini
  mencakup semua profil (`debug`, `release`, `release-fast`, `backend-release`,
  `wasm32-unknown-unknown/*`); `-Full` menghapus semuanya kecuali `target/debug/drop_schema.exe`.
  Terukur 22 Des 2026: `target/` 8.468 MB → `prune-target` 3.654 MB → hapus profil lokal
  (`target/release` + `target/backend-release`) → `clean-target` 2.627 MB ⇒ **1.303 MB**;
  setelah `trunk build --release` penuh naik lagi ke **1.770 MB** (`debug` 748, `wasm32` 503,
  `release` 336 untuk proc-macro host, `release-fast` 175). Hook menambah ±0,6 dtk per build.

  Catatan: `target/release` muncul kembali setelah `trunk build --release` karena proc-macro
  host ikut dikompilasi dengan profil `release`; `target/backend-release` hanya dibuat build
  Docker/Vercel, jadi aman dihapus lokal.


- Jika muncul error koneksi DB/pooler, bersihkan variabel proxy lebih dulu
  (sudah dilakukan skrip): `Remove-Item Env:http_proxy,Env:https_proxy,Env:HTTP_PROXY,Env:HTTPS_PROXY`.
## 5. Optimasi ukuran bundel, cache, dan respons API

Batch ini menurunkan waktu muat pertama dan menghilangkan permintaan API berlebih, tanpa
menambah dependensi baru di frontend.

| Berkas | Perubahan |
|---|---|
| `Cargo.toml` | `[profile.release]`: `lto = "fat"`, `codegen-units = 1`, `opt-level = "s"`, `panic = "abort"` → WASM lebih kecil. |
| `Cargo.toml` | `[profile.backend-release]` (`inherits = "release"`, `opt-level = 3`, `lto = "thin"`, `codegen-units = 16`, `panic = "unwind"`) untuk binary server, agar satu panic hanya menggagalkan satu permintaan dan build Docker tidak memakai LTO fat. |
| `crates/frontend/index.html` | `<link data-trunk rel="rust" ... data-wasm-opt="z" />` → tahap `wasm-opt -Oz` pada build release produksi. |
| `crates/frontend/index-dev.html` | Target pengembangan (cermin `index.html`) dengan `data-wasm-opt="1"` → rebuild lokal ±8 dtk, WASM ±2,56 MB. |
| `crates/frontend/Trunk.toml` | `[tools] wasm_opt = "version_123"` mematok versi binaryen; `[build] html_output = "index.html"` agar target dev juga menulis `index.html`; `[[proxy]] no_redirect = true` agar redirect 307 backend (mis. `/api/auth/google`) diikuti browser, bukan proxy. |
| `crates/backend/Cargo.toml` | `tower-http` menambah fitur `compression-br`. |
| `crates/backend/src/lib.rs` | `CompressionLayer::quality(CompressionLevel::Precise(4))` (brotli/gzip kualitas 4) dan `Cache-Control: public, max-age=31536000, immutable` untuk aset Trunk ber-hash (`aset_berhash`). HTML tetap `no-cache, no-store, must-revalidate`. |
| `crates/frontend/src/pages/pemetaan_list.rs` | Pencarian di-debounce `DEBOUNCE_PENCARIAN_MS = 250` ms, jadi satu permintaan per jeda ketik, bukan per ketikan. |

Catatan operasional:

- Build release pertama setelah perubahan ini mengunduh binaryen (`version_123`, ±40 MB) ke cache
  Trunk (`%LOCALAPPDATA%\trunkrs\trunk\cache\wasm-opt-version_123` di Windows). Build Docker/Vercel
  juga mengunduh sekali per build, jadi tahap `trunk build --release` butuh akses internet.
- `scripts/dev-frontend.ps1` memakai target `index-dev.html`, jadi rebuild lokal tetap hitungan
  detik (`data-wasm-opt="1"`). Trunk **tidak** melewatkan wasm-opt hanya karena atribut dihapus —
  tanpa atribut ia menjalankan `-O` (±28 dtk); untuk mematikannya harus `data-wasm-opt="0"`
  (WASM 10,14 MB). `release-fast` menimpa `lto = false` dan `codegen-units = 16` agar cache
  inkremental tetap bekerja; hanya target produksi yang memakai LTO fat + `-Oz`.
- Aset ber-hash kini di-cache browser selama 1 tahun. Jika `dist` diganti manual (mis. bundel dev
  menimpa bundel release), lakukan *hard refresh* `Ctrl+Shift+R`; nama berkas baru otomatis
  membatalkan cache.
- Verifikasi cepat: `cargo test -p backend aset_berhash` (unit test `aset_berhash`) dan
  `trunk build` (dev) di `crates/frontend`.

Hasil verifikasi batch ini (22 Des 2026, mesin pengembangan):

| Pemeriksaan | Hasil |
|---|---|
| `cargo test -p backend aset_berhash` | 1 lulus |
| `cargo clippy -p backend --all-targets -- -D warnings` | bersih |
| `cargo check -p backend --profile backend-release` | selesai 33 dtk |
| `trunk build --release --cargo-profile release-fast` (cold, profil berubah) | 10 mnt 34 dtk |
| `trunk build --release` (produksi, cold, profil berubah) | **10 mnt 19 dtk** (618,6 dtk), WASM **2,12 MB** |
| `cargo clippy --workspace --all-targets -- -D warnings` | bersih |
| Rebuild release-fast tanpa perubahan kode | 39 dtk (cargo 0,28 dtk) |
| Rebuild release-fast setelah ubah 1 file | 25,3 dtk (cargo 3,2 dtk) |
| `dist/*_bg.wasm` (release-fast) | 2,24 MB mentah |
| Respons live `/frontend-*_bg.wasm` (release-fast) | 200, `Content-Encoding: br`, 719.552 byte, `immutable` |
| Respons live `/frontend-*_bg.wasm` (produksi) | 200, `Content-Encoding: br`, **672.569 byte**, `immutable` |
| Respons live `/` (HTML) | 200, `no-cache, no-store`, CSP aktif |
| `npx playwright test` (8 skenario, bundel release-fast) | 8 lulus (1,9 menit) |
| `drop_schema.exe` lalu `npx playwright test` (bundel produksi) | 8 lulus (1,5 menit) — run tanpa `drop_schema` lebih dulu gagal di skenario 6 karena data uji run sebelumnya masih ada |

Pengukuran target `index-dev.html` (profil `release-fast`, ubah 1 file):

| `data-wasm-opt` | Waktu rebuild | WASM |
|---|---|---|
| `"0"` (wasm-opt mati) | 4,3 dtk | 10,14 MB |
| `"1"` (dipakai `index-dev.html`) | 8,3 dtk | 2,56 MB |
| `"2"` | 26,8 dtk | 2,41 MB |
| `"z"` (dipakai `index.html`) | ±35 dtk | 2,24 MB |

`trunk serve index-dev.html` juga sudah diverifikasi: `GET http://127.0.0.1:8081/` → 200 dan
`index.html` di `dist-dev` memuat `frontend-*.js` + `frontend-*_bg.wasm`.
