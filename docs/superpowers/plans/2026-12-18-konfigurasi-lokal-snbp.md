# Rencana Implementasi: Penyempurnaan Konfigurasi Lokal SNBP

> **Untuk agen pelaksana:** gunakan sub-skill `superpowers:executing-plans` atau `subagent-driven-development`. Lacak progres dengan checkbox (`- [x]`).

**Tanggal:** 2026-12-18
**Repo:** `d:\PROJECTS\AI\SNBP-Deep` (branch `feat/pemetaan-mapel-snbp`)
**Ruang lingkup:** konfigurasi lokal, tooling build, dan determinisme E2E.
**Di luar lingkup (eksplisit):** konfigurasi deploy Vercel (`Dockerfile.vercel`, `.dockerignore` untuk deploy) — TIDAK diubah.

## Ringkasan Keputusan

| Topik | Keputusan |
|---|---|
| Database | Tanpa Docker. Migrasi/seed/test/E2E langsung ke Supabase Postgres via `DATABASE_URL`. Arsitektur ini sudah berjalan; tidak ada perubahan. |
| Deploy Vercel | Tidak diubah. `Dockerfile.vercel` dikenali resmi Vercel (docs Container Runtime, 2026-12-05: "A `Dockerfile.vercel` or `Containerfile.vercel` file selects the Container preset when that preset should win over another detected framework"). Isinya sudah sesuai binary `backend`. |
| Cache build | `Cargo.toml` memakai `incremental = true`; penghapusan `incremental` di kedua `build.rs` dihapus agar konsisten. |
| Higiene Git | Tambah `.gitattributes` (line ending) dan perbaiki `.gitignore`. |

## Temuan Audit (dengan bukti)

1. **Konflik cache build.** `Cargo.toml` (`[profile.dev]`, `[profile.test]`) menyetel `incremental = true`, tetapi `crates/backend/build.rs:32` dan `crates/frontend/build.rs:20,29` memanggil `fs::remove_dir_all(.../incremental)` setiap build script jalan (`cargo:rerun-if-changed=src`). Akibatnya cache inkremental selalu hilang dan `incremental = true` tidak efektif — bertentangan dengan `AGENTS.md` §2.
2. **`Trunk.toml` belum lengkap untuk pengembangan.** Hanya berisi `[build]`. Default `serve.port = 8080` bentrok dengan backend (`PORT=8080`), dan tidak ada proxy `/api` padahal `crates/frontend/src/api.rs` memanggil path relatif `/api/...`. Key tervalidasi via `trunk config show` (Trunk 0.21.14).
3. **Daemon port 8080 berasal dari folder lain.** PID 29888 = `D:\PROJECTS\AI\SNBP\target\debug\backend.exe --serve` (folder duplikat identik). Perubahan di `SNBP-Deep` tidak terlihat di `http://127.0.0.1:8080` sebelum proses itu dihentikan.
4. **`drop_schema.exe` yatim.** `target\debug\drop_schema.exe` ada (string di dalamnya: `DROP SCHEMA IF EXISTS "e2e_snbp_test" CASCADE`) dan dirujuk `AGENTS.md` §1 serta `scripts/clean-target.ps1:79`, tetapi **tidak ada sumbernya** di repo (`crates/backend/src/bin/` tidak ada). Build bersih tidak akan menghasilkannya.
5. **`.gitignore` mengabaikan `.env.example`.** Baris `.env*` cocok dengan `.env.example` (`git check-ignore --no-index` membuktikan). Ada duplikasi entri `.vercel/` vs `.vercel`, `.env` vs `.env*`.
6. **Risiko CRLF.** `core.autocrlf=true` tanpa `.gitattributes`. `Dockerfile.vercel` saat ini LF dan memakai `RUN` multi-baris (`\`) — checkout ulang di Windows berpotensi mengubahnya jadi CRLF.
7. **Minor.** `.env.example` belum mencantumkan variabel opsional yang dibaca `config.rs` (`HOST`, `FRONTEND_DIST_DIR`, `AUTH_RATE_LIMIT_MAX`, `APP_ENV`); `playwright.config.ts` belum menyetel `AUTH_RATE_LIMIT_MAX` (default 20/15 menit, mepet untuk 8 test yang berulang login).

## Task 1: Higiene Git (`.gitignore`, `.gitattributes`)

**Berkas:** `d:\PROJECTS\AI\SNBP-Deep\.gitignore`, `d:\PROJECTS\AI\SNBP-Deep\.gitattributes` (baru)

- [x] 1.1 Ganti blok akhir `.gitignore` menjadi:

```gitignore
.env
.env.*
!.env.example
```

- [x] 1.2 Buat `.gitattributes` (hanya rule spesifik, tanpa `* text=auto` agar tidak memicu renormalisasi massal):

```gitattributes
Dockerfile.vercel text eol=lf
*.sh text eol=lf
*.ps1 text eol=crlf
*.wasm binary
*.exe binary
```

- [x] 1.3 Verifikasi: `git check-ignore -v --no-index .env.example` tidak menghasilkan output, dan `git ls-files` tetap memuat `.env.example`.

## Task 2: Konsistensi cache build

**Berkas:** `crates\backend\build.rs`, `crates\frontend\build.rs`

- [x] 2.1 `crates/backend/build.rs`: hapus baris `let _ = fs::remove_dir_all(profile_dir.join("incremental"));` (baris 32). Pertahankan `remove_pdb_files` (debug) dan `prune_workspace_deps` (artefak > 10 menit).
- [x] 2.2 `crates/frontend/build.rs`: hapus `let _ = fs::remove_dir_all(target_dir.join("debug").join("incremental"));` (baris 20) dan `let _ = fs::remove_dir_all(profile_dir.join("incremental"));` (baris 29). Pertahankan prune deps dan pembersihan `wasm-bindgen/debug` saat `PROFILE=release`.
- [x] 2.3 Verifikasi: `cargo check -p backend` bersih; build dua kali dan pastikan `target\debug\incremental` tetap ada setelah build kedua.

## Task 3: Dev server Trunk (`crates/frontend/Trunk.toml`)

- [x] 3.1 Isi `Trunk.toml` menjadi:

```toml
[build]
target = "index.html"
dist = "dist"
public_url = "/"

[serve]
addresses = ["127.0.0.1"]
port = 8081
open = false
disable_csp = true

[[proxy]]
backend = "http://127.0.0.1:8080/api/"
no_system_proxy = true
```

Alasan: `address` serta `proxy_backend`/`proxy_no_system_proxy` di bawah `[serve]` sudah **deprecated** di Trunk 0.21 (lihat `src/config/models/serve.rs`); gunakan `addresses` dan blok `[[proxy]]` (`Proxies` punya `#[serde(alias = "proxy")]`, field `backend`, `rewrite`, `no_system_proxy`). `disable_csp = true` khusus dev karena CSP bawaan Trunk memakai nonce dan memblokir font Google di `index.html`.
- [x] 3.2 Verifikasi: `cd crates\frontend; trunk config show` → `addresses: ["127.0.0.1"]`, `port: 8081`, `disable_csp: true`, dan `proxies: [Proxy { backend: "http://127.0.0.1:8080/api/", ... }]`.

## Task 4: Kelengkapan `.env.example`

- [x] 4.1 Tambahkan variabel opsional (jangan ubah `.env`/`.env.local` milik pengguna):

```env
# Opsional
HOST=127.0.0.1
FRONTEND_DIST_DIR=crates/frontend/dist
AUTH_RATE_LIMIT_MAX=20
```

## Task 5: Kembalikan `drop_schema.exe` menjadi artefak reproducible

**Berkas baru:** `crates\backend\src\bin\drop_schema.rs` (Cargo mendeteksi `src/bin/*.rs` otomatis; `Cargo.toml` tidak perlu diubah).

- [x] 5.1 Buat biner dengan spesifikasi:
  - `#[tokio::main]`; `let _ = dotenvy::dotenv();`
  - Baca `DATABASE_URL` dari env; error jelas bila kosong.
  - Argumen opsional `--schema <nama>`; default `e2e_snbp_test`.
  - Guard: tolak skema `public`, `information_schema`, atau berawalan `pg_` (exit non-zero dengan pesan) karena DB Supabase dipakai bersama data produksi; validasi nama dengan `backend::config::validasi_nama_skema`.
  - Konek dengan `sqlx::PgPool::connect`, lalu `DROP SCHEMA IF EXISTS "<schema>" CASCADE` (identifier di-quote ganda; aman karena nama sudah divalidasi alfanumerik + underscore).
  - Cetak ringkasan hasil, exit 0.
- [x] 5.2 Verifikasi build: `cargo build -p backend --bin backend` lalu `cargo build -p backend --bin drop_schema`; pastikan kedua `target\debug\backend.exe` dan `target\debug\drop_schema.exe` ada.
- [x] 5.3 Guard test: `target\debug\drop_schema.exe --schema public` wajib gagal tanpa menyentuh DB.

**Catatan keamanan:** test Rust memakai skema `test_snbp_<uuid>` yang di-drop sendiri di `api_integration.rs`; E2E memakai `e2e_snbp_test`. Tahap 7 (setelah E2E) wajib menjalankan `drop_schema.exe` agar run berikutnya deterministik.

## Task 6: Determinisme E2E (`tests/playwright/playwright.config.ts`)

- [x] 6.1 Tambahkan `AUTH_RATE_LIMIT_MAX: '200'` pada `webServer.env` (di samping `PORT`, `APP_BASE_URL`, `ALLOW_MOCK_OAUTH`, `SUPABASE_DB_SCHEMA`, `FRONTEND_DIST_DIR`) agar 8 test yang berulang kali login tidak menabrak batas default 20 percobaan/15 menit.
- [x] 6.2 Pertahankan struktur `webServer` yang ada (`backend.exe --migrate --seed-contoh --serve`, port 28080, `reuseExistingServer: false`) dan langkah manual `drop_schema.exe` sesuai `AGENTS.md`.

## Task 7: Verifikasi (Act mode)

1. [x] `cargo check -p backend`
2. [x] `cargo build -p backend --bin backend` dan `cargo build -p backend --bin drop_schema`
3. [x] `cd crates\frontend; trunk build` (dev, tanpa `--release`). Periksa ukuran `crates\frontend\dist\*_bg.wasm`: saat audit tercatat **336 MB** (tidak wajar; bandingkan `target\wasm32-unknown-unknown\debug\deps` = 49 MB dan `release` = 10.4 MB). Bila tetap tidak wajar, laporkan sebagai temuan terpisah.
4. [x] `cargo test -p backend --lib` (unit test tanpa DB, termasuk `test_buat_http_client_berhasil`)
5. [x] Daemon `D:\PROJECTS\AI\SNBP\target\debug\backend.exe` (PID 29888) sudah tidak berjalan saat verifikasi sehingga port 8080 bebas. Server dijalankan dari root `SNBP-Deep` (`target\debug\backend.exe --serve`); `http://127.0.0.1:8080/api/health` → `{"status":"ok"}` (200) dan `GET /` → 200 (1429 byte, `index.html` release). Proses uji dihentikan kembali setelah verifikasi.
6. [x] E2E: `cd tests\playwright; npx playwright test` (8 test; pastikan `node_modules` tersedia — Playwright 1.65.2 + Chromium rev 1255 sudah terpasang di mesin). Bila muncul error koneksi pooler (`too many clients`/timeout), jalankan `cargo test -p backend -- --test-threads=4`; ini mitigasi, bukan perubahan kode.
7. [x] `target\debug\drop_schema.exe` setelah E2E
8. [ ] `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\clean-target.ps1` bila perlu menghemat disk

**Lingkungan PowerShell 5.1 (AGENTS.md §3):** sebelum perintah DB/Playwright/HTTP lokal jalankan:

```powershell
Remove-Item Env:http_proxy,Env:https_proxy,Env:HTTP_PROXY,Env:HTTPS_PROXY -ErrorAction SilentlyContinue; $env:NO_PROXY='127.0.0.1,localhost'
```

## Hasil Eksekusi (2026-12-18)

Seluruh Task 1-6 selesai dan tervalidasi. Task 7 langkah 1-7 selesai; langkah 8 (`clean-target.ps1`) opsional dan belum dijalankan.

| Task | Status | Bukti |
|---|---|---|
| 1. Higiene Git | Selesai | `git check-ignore -v --no-index .env.example` -> cocok dengan aturan negasi `.gitignore:3:!.env.example` (kini bisa di-`git add`); `.env` dan `.vercel/project.json` tetap terabaikan; `.gitattributes` dibuat (5 rule) |
| 2. Cache build | Selesai | Baris `remove_dir_all(.../incremental)` dihapus di `crates/backend/build.rs` (1 baris) dan `crates/frontend/build.rs` (2 baris). Setelah `cargo build -p backend --bins`, `target\debug\incremental` tetap ada |
| 3. Dev server Trunk | Selesai | `trunk config show` -> `addresses: [127.0.0.1]`, `port: 8081`, `disable_csp: true`, `proxies: [Proxy { backend: "http://127.0.0.1:8080/api/", no_system_proxy: true }]` |
| 4. `.env.example` | Selesai | 3 variabel opsional ditambahkan dengan komentar; `.env`/`.env.local` tidak disentuh |
| 5. `drop_schema.rs` | Selesai | `cargo build -p backend --bins` exit 0 menghasilkan `target\debug\backend.exe` + `target\debug\drop_schema.exe`. Guard teruji: `--schema public`, `--schema information_schema`, `--schema pg_catalog` -> exit 2 tanpa menyentuh DB. Drop default -> exit 0, "Skema uji `e2e_snbp_test` berhasil dihapus" |
| 6. `playwright.config.ts` | Selesai | `AUTH_RATE_LIMIT_MAX: '200'` ditambahkan pada `webServer.env` |
| 7. Verifikasi | Sebagian | Lihat rincian di bawah |

### Rincian verifikasi

- `cargo check -p backend --bins` -> Finished (exit 0).
- `cargo build -p backend --bins` -> exit 0.
- `cargo test -p backend --lib` -> **6 passed; 0 failed** (`test_audit`, `test_cache_*`, `test_rate_limit_*`, `test_buat_http_client_berhasil`).
- `trunk build` (dev) -> exit 0, tetapi WASM `dist` tetap **336.261.345 byte (320,7 MB)**. Penyebab ditemukan: custom section `name` berukuran **312,6 MB** pada artefak debug (input `target/wasm32-unknown-unknown/debug/deps/frontend-*.wasm` hanya 49,1 MB / 51,4 MB; section terbesar di input hanya 8,7 MB). Versi `wasm-bindgen` CLI sudah cocok dengan crate (0.2.130).
- `trunk build --release` -> exit 0; `dist` menjadi **3,2 MB** (`frontend-2de7c46e8d27299_bg.wasm`).
- **Temuan penting:** E2E yang dijalankan dengan `dist` hasil `trunk build` (dev, 336 MB) mengalami flake: test 1 timeout menunggu `role=alert` (alert sebenarnya ada di snapshot), lalu test 4 timeout menunggu `.data-table` di `/riwayat` (snapshot: halaman terender dengan "Menampilkan 0 catatan perubahan" karena data belum selesai dimuat). Dengan `dist` release (3,2 MB), **8/8 test lulus dalam 2,8 menit**. Ini mengonfirmasi bahwa `AGENTS.md` langkah 3 (`trunk build --release` sebelum Playwright) wajib diikuti; `trunk build` mode dev tidak cocok untuk E2E.
- `drop_schema.exe` dijalankan sebelum dan sesudah E2E (exit 0 keduanya).
- Daemon lama PID 29888 (folder `SNBP`) sudah tidak berjalan; port 8080 bebas. Uji live dari build `SNBP-Deep` lulus: `/api/health` 200 dan `/` 200. Proses uji sudah dihentikan kembali; port 8080/8081/28080 bebas.
- Belum dijalankan: `scripts\clean-target.ps1` (opsional, untuk menghemat disk akhir fase).

### Catatan tambahan

- **Task 3 tervalidasi live:** `trunk serve` (build dev, 10m 02s pada build WASM debug pertama) melayani `http://127.0.0.1:8081/` -> 200 dan proxy `http://127.0.0.1:8081/api/health` -> 200 `{"status":"ok"}` ke backend 8080. Proses sudah dihentikan dan port 8080/8081/28080 bebas.
- `dist` saat ini berisi bundel **release** (hasil `trunk build --release`, 3,2 MB). Perhatian: `trunk serve` (port 8081, proxy `/api/` ke 8080) juga menulis ke `dist`, sehingga akan menimpa bundel release dengan build dev (diamati: 320,7 MB). Setelah sesi `trunk serve`, jalankan ulang `trunk build --release` bila backend perlu menyajikan `dist` atau sebelum E2E.
- `crates/frontend/build.rs` masih menghapus `target/wasm-bindgen/debug` saat `PROFILE=release`; ini tidak melanggar `incremental = true` dan dipertahankan sesuai rencana.

## Risiko & Catatan

- **DB bersama Supabase.** Data E2E/test berada di project Supabase yang sama dengan produksi (`<project-ref>` di `.env`), terpisah hanya oleh nama skema. Guard `drop_schema` (Task 5) dan skema non-`public` wajib dipertahankan.
- **Latensi pooler.** Semua query melewati jaringan (ap-south-1); suite menjadi lebih lambat. Pool sudah di-tune (`max_connections(10)`, `min_connections(0)`, `test_before_acquire(true)`, `retry_read_once`).
- **Migrasi di deploy.** `CMD` container hanya `--serve`; migrasi tetap dijalankan manual (`backend --migrate`) ke Supabase.
- **Variabel Vercel (dashboard, di luar repo).** Wajib: `DATABASE_URL`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`, `SESSION_SECRET` (>=32 karakter; wajib karena `VERCEL_ENV=production`). Opsional: `APP_BASE_URL` (fallback `VERCEL_PROJECT_PRODUCTION_URL`).
- **Lihat juga:** `AGENTS.md` (tiered verification), `docs/superpowers/plans/2026-12-02-pemetaan-mapel-snbp.md` (rencana utama aplikasi).
