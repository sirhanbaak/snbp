# Alur Kerja Cepat Frontend SNBP

Panduan ini menjelaskan cara melihat perubahan kode `crates/frontend` dalam hitungan detik,
bukan menit, beserta angka pengukuran nyata di mesin pengembangan (Intel Core Ultra 7 155H,
22 logical core, 31 GB RAM, Windows + PowerShell 5.1).

## 1. Angka pengukuran (sebelum vs sesudah optimasi)

| Skenario | Sebelum | Sesudah |
|---|---|---|
| `trunk build --release` setelah ubah **1 file `.rs`** | **706,8 dtk (±11,8 menit)** | **16,8 dtk** (pakai `--cargo-profile release-fast`) |
| `trunk build` (dev) setelah ubah **1 file `.rs`** | 9–14 dtk, tetapi WASM `dist` **320,7 MB** | **8,7 dtk**, WASM **46,6 MB** (`data-no-demangle`) |
| `trunk build` (dev) setelah ubah **CSS saja** | ±10 dtk | **9,7 dtk** |
| Build dev **cold** (setelah cache debug terhapus) | **418,8 dtk (7 menit)** | tidak terjadi lagi (cache debug tidak dihapus) |
| `trunk serve` auto-rebuild saat file disimpan | — | **2,7 dtk** (release-fast, WASM 3,1 MB, auto-reload) |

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
| `Cargo.toml` | Tambah `[profile.release-fast]` (`inherits = "release"`, `incremental = true`) khusus build lokal berulang. `[profile.release]` tidak diubah, jadi build Vercel/produksi tetap identik. |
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
otomatis (±2,7 dtk). Permintaan `/api/*` diteruskan ke backend 8080 (lihat `[[proxy]]` di
`crates/frontend/Trunk.toml`). Output masuk `crates/frontend/dist-dev` sehingga **tidak**
menimpa `dist` yang dipakai backend 8080.

> Opsi `-DevBuild` pada skrip memakai build debug biasa jika sedang menelusuri panic/stacktrace
> WASM. WASM debug kini 46,6 MB (bukan 320 MB) berkat `data-no-demangle`.

### B. Ingin mengecek lewat backend 8080 (seperti pratinjau produksi)

```powershell
cd d:\PROJECTS\AI\SNBP-Deep\crates\frontend
trunk build --release --cargo-profile release-fast
```

Rebuild setelah ubah 1 file: ±17 detik (vs ±12 menit sebelumnya). Hasilnya bundel WASM 3,1 MB
yang langsung disajikan backend 8080 (tidak perlu restart backend — `ServeDir` membaca berkas
dari disk). Lakukan *hard refresh* `Ctrl+Shift+R` di browser.

### C. Sebelum commit / E2E / deploy

Gunakan perintah standar tanpa profil khusus (tetap seperti `AGENTS.md`):

```powershell
cd d:\PROJECTS\AI\SNBP-Deep\crates\frontend
trunk build --release
```

Ini tetap ±12 menit, tetapi hanya perlu dilakukan pada gate akhir, bukan setiap simpan.

## 4. Catatan penting

- `trunk serve` menulis ke folder `--dist`. Skrip ini memakai `dist-dev` agar `dist` (dipakai
  backend 8080) aman.
- Cache `target/wasm32-unknown-unknown/{debug,release-fast}` dan `target/wasm-bindgen/*` akan
  tumbuh. Bersihkan sesekali bila disk menipis:
  `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\clean-target.ps1` (tanpa `-Full`).
- `Dockerfile.vercel` tidak diubah: build produksi tetap memakai `trunk build --release` biasa.
- `data-no-demangle` hanya mempengaruhi penamaan simbol (tidak wajib untuk debugging baris),
  dipakai di build dev maupun release; tidak ada perubahan perilaku aplikasi.
- Jika muncul error koneksi DB/pooler, bersihkan variabel proxy lebih dulu
  (sudah dilakukan skrip): `Remove-Item Env:http_proxy,Env:https_proxy,Env:HTTP_PROXY,Env:HTTPS_PROXY`.
