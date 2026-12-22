<#
.SYNOPSIS
    Mode pengembangan cepat frontend SNBP: watch + auto-reload tanpa menimpa dist produksi.

.DESCRIPTION
    Menjalankan `trunk serve index-dev.html` dengan profil `release-fast` (identik dengan
    release tetapi memakai cache inkremental) ke folder `crates/frontend/dist-dev`
    sehingga `crates/frontend/dist` (yang disajikan backend di port 8080) tidak tertimpa.
    `index-dev.html` memakai `data-wasm-opt="1"` (produksi memakai "z"), jadi rebuild ~8
    detik dan WASM ~2,6 MB. Pakai `-DevBuild` untuk siklus tercepat (~3 detik, WASM ~46 MB).

    Prasyarat: backend sudah berjalan di http://127.0.0.1:8080 (mis.
        cd d:\PROJECTS\AI\SNBP-Deep; .\target\debug\backend.exe --serve
    )

    Buka http://127.0.0.1:8081 di browser. Setiap perubahan file di crates/frontend
    memicu rebuild + reload otomatis. Panggilan /api/* diteruskan ke backend 8080
    melalui [[proxy]] di Trunk.toml.

.PARAMETER DevBuild
    Pakai build debug biasa (WASM ~46 MB karena data-no-demangle, tanpa wasm-opt).
    Default: false (memakai release-fast + index-dev.html: WASM ~2,6 MB, reload ~8-10 detik).

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\dev-frontend.ps1
#>
param(
    [switch]$DevBuild
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$frontendDir = Join-Path $repoRoot "crates\frontend"

Remove-Item Env:http_proxy,Env:https_proxy,Env:HTTP_PROXY,Env:HTTPS_PROXY -ErrorAction SilentlyContinue
$env:NO_PROXY = "127.0.0.1,localhost"

$trunkArgs = @("serve", "index-dev.html", "--dist", "dist-dev")
if (-not $DevBuild) {
    $trunkArgs += @("--release", "--cargo-profile", "release-fast")
}

Write-Host "Menjalankan trunk $($trunkArgs -join ' ') di $frontendDir" -ForegroundColor Cyan
Write-Host "Buka http://127.0.0.1:8081 setelah baris 'serving' muncul." -ForegroundColor Cyan
Write-Host "Pastikan backend berjalan di http://127.0.0.1:8080 agar /api/* berfungsi." -ForegroundColor DarkGray

Push-Location $frontendDir
try {
    & trunk @trunkArgs
} finally {
    Pop-Location
}
