# Panduan Optimasi Build & Verifikasi SNBP

Gunakan alur **verifikasi bertingkat** agar iterasi pengembangan tetap cepat tanpa mengorbankan kualitas rilis.

## 1. Aturan Verifikasi Bertingkat (Tiered Verification)

- **Perubahan `backend` saja:**
  - Cukup jalankan `cargo check -p backend` atau tes spesifik `cargo test -p backend <nama_tes>`.
  - Lewati `trunk build`, `cargo clippy --workspace --all-targets`, dan full Playwright.
  - Jalankan `cargo build -p backend --bin backend` **hanya** saat perlu me-restart server pratinjau lokal atau menjalankan E2E.
- **Perubahan `frontend` saja:**
  - Cukup jalankan `trunk build` (mode dev, **tanpa** `--release`) di `crates/frontend`.
  - Jika perlu verifikasi UI, jalankan tes Playwright spesifik: `npx playwright test -g "<pola>"` di `tests/playwright`.
  - Lewati `trunk build --release` dan full 8-test Playwright saat iterasi cepat.
- **Perubahan `shared` / lintas crate:**
  - Jalankan `cargo test -p shared`, tes `backend` terkait, dan `trunk build` (mode dev).
- **Full Release Gate** (jalankan **hanya** sebelum commit/push/deploy ke Vercel, setelah perubahan lintas modul besar, atau jika diminta eksplisit):
  1. `cargo clippy --workspace --all-targets -- -D warnings`
  2. `cargo build -p backend --bin backend` (hentikan daemon `backend.exe` dulu jika sedang berjalan)
  3. `trunk build --release` (di `crates/frontend`; memakai LTO fat + `wasm-opt -Oz` dan pada build pertama mengunduh binaryen, jadi jauh lebih lama daripada rebuild harian — lihat `docs/alur-kerja-cepat.md` §5)
  4. `npx playwright test` (di `tests/playwright`) diikuti `.\target\debug\drop_schema.exe`
  5. `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\clean-target.ps1`

## 2. Kebijakan Pembersihan `target/`

- **Otomatis setiap rebuild:** hook `post_build` di `crates/frontend/Trunk.toml` menjalankan
  `scripts/prune-target.ps1 -Quiet` setelah tiap `trunk build`/`trunk serve` selesai. Hook hanya
  aktif di Windows; di Linux/macOS (termasuk build Docker/Vercel) perintahnya `true` (tanpa efek).
  Skrip ini hanya membuang yang basi: berkas `deps` tanpa pasangan `.fingerprint` dan folder
  `incremental/<crate>-<hash>` lama — cache inkremental yang sedang aktif tidak disentuh.
- **Jangan** menjalankan `scripts/clean-target.ps1` setelah setiap edit kecil karena menghapus folder `incremental/` dan cache debug WASM.
- Jalankan `scripts/clean-target.ps1` hanya di akhir fase, menjelang commit/deploy, atau saat perlu menghemat ruang disk. Skrip ini mencakup semua profil (`debug`, `release`, `release-fast`, `backend-release`, `wasm32-unknown-unknown/*`); `-Full` menghapus semuanya kecuali `target/debug/drop_schema.exe` yang disimpan ulang.

## 3. Lingkungan Windows PowerShell 5.1

- Selalu bersihkan variabel proxy sebelum menjalankan perintah DB, Playwright, atau request lokal ke `127.0.0.1`:
  ```powershell
  Remove-Item Env:http_proxy,Env:https_proxy,Env:HTTP_PROXY,HTTPS_PROXY -ErrorAction SilentlyContinue; $env:NO_PROXY='127.0.0.1,localhost'
  ```

## 4. Guardrail Git & Deployment

- Jangan melakukan `git commit`, `git push` ke GitHub, atau deploy ke Vercel tanpa perintah eksplisit dari pengguna.
