<#
.SYNOPSIS
    Pangkas artefak build yang sudah tidak terpakai di `target/` agar folder tidak menggunung.

.DESCRIPTION
    Skrip ini ringan dan aman dijalankan berulang (default juga dipanggil otomatis oleh
    hook `post_build` Trunk di crates/frontend/Trunk.toml setiap kali `trunk build` /
    `trunk serve` selesai membangun ulang).

    Yang dibuang:
    - `target/tmp`.
    - Berkas di `<profil>/deps` yang hash-nya tidak lagi punya direktori `.fingerprint`
      pasangan (sisa build lama: artefak `.rlib`/`.rmeta`/`.d`/`.pdb` yang tidak akan
      dipakai lagi oleh cargo).
    - Direktori `<profil>/incremental/<crate>-<hash>` lama: hanya hash terbaru per crate
      yang dipertahankan, karena cargo memakai satu hash incremental untuk konfigurasi
      build yang sedang aktif. Cache inkremental yang aktif tidak disentuh.

    Yang TIDAK dilakukan (pakai scripts/clean-target.ps1 untuk itu):
    - Tidak menghapus direktori profil utuh, tidak menghapus `incremental` yang aktif,
      dan tidak menyentuh `crates/frontend/dist*`.

.PARAMETER Quiet
    Tidak menampilkan ringkasan keluaran (dipakai hook Trunk).

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\prune-target.ps1
#>
param(
    [switch]$Quiet
)

$ErrorActionPreference = "Continue"

$repoRoot = Split-Path -Parent $PSScriptRoot
$targetDir = Join-Path $repoRoot "target"

if (-not (Test-Path -LiteralPath $targetDir)) {
    exit 0
}

function Get-ProfileDirs {
    param([string]$Root)

    $found = New-Object System.Collections.ArrayList
    Get-ChildItem -LiteralPath $Root -Directory -ErrorAction SilentlyContinue | ForEach-Object {
        if ($_.Name -eq "wasm32-unknown-unknown") {
            Get-ChildItem -LiteralPath $_.FullName -Directory -ErrorAction SilentlyContinue | ForEach-Object {
                if (Test-Path -LiteralPath (Join-Path $_.FullName "deps")) {
                    [void]$found.Add($_)
                }
            }
        }
        elseif (Test-Path -LiteralPath (Join-Path $_.FullName "deps")) {
            [void]$found.Add($_)
        }
    }
    return $found
}

function Get-FingerprintKeys {
    param([string]$ProfileDir)

    $keys = @{}
    $fpDir = Join-Path $ProfileDir ".fingerprint"
    if (Test-Path -LiteralPath $fpDir) {
        Get-ChildItem -LiteralPath $fpDir -Directory -ErrorAction SilentlyContinue | ForEach-Object {
            # Nama crate di `deps` memakai garis bawah (thiserror_impl-<hash>.dll) sedangkan
            # direktori `.fingerprint` memakai nama paket bertanda hubung (thiserror-impl-<hash>).
            # Samakan dulu agar artefak yang masih dipakai tidak salah dianggap basi.
            $keys[$_.Name.Replace("_", "-")] = $true
        }
    }
    return $keys
}

function Get-DirSizeBytes {
    param([string]$Path)

    $sum = (Get-ChildItem -LiteralPath $Path -Recurse -File -Force -ErrorAction SilentlyContinue |
        Measure-Object -Property Length -Sum).Sum
    if ($null -eq $sum) { return 0.0 }
    return [double]$sum
}

$freedDeps = 0.0
$freedIncremental = 0.0
$removedDepsFiles = 0
$removedIncDirs = 0

foreach ($profile in (Get-ProfileDirs -Root $targetDir)) {
    $fpKeys = Get-FingerprintKeys -ProfileDir $profile.FullName

    $depsDir = Join-Path $profile.FullName "deps"
    Get-ChildItem -LiteralPath $depsDir -File -Force -ErrorAction SilentlyContinue | ForEach-Object {
        $fileName = $_.Name
        if ($fileName -match "^(.+?)-([0-9a-f]{16})(\..+)?$") {
            $base = $Matches[1]
            $hash = $Matches[2]
            if ($base.StartsWith("lib")) { $base = $base.Substring(3) }
            $key = "$base-$hash".Replace("_", "-")
            if (-not $fpKeys.ContainsKey($key)) {
                $script:freedDeps += $_.Length
                $script:removedDepsFiles++
                Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
            }
        }
    }

    $incDir = Join-Path $profile.FullName "incremental"
    if (Test-Path -LiteralPath $incDir) {
        $groups = @{}
        Get-ChildItem -LiteralPath $incDir -Directory -ErrorAction SilentlyContinue | ForEach-Object {
            $name = $_.Name
            $cut = $name.LastIndexOf("-")
            $crate = if ($cut -gt 0) { $name.Substring(0, $cut) } else { $name }
            if (-not $groups.ContainsKey($crate)) { $groups[$crate] = New-Object System.Collections.ArrayList }
            [void]$groups[$crate].Add($_)
        }
        foreach ($crate in $groups.Keys) {
            $items = @($groups[$crate] | Sort-Object LastWriteTime -Descending)
            if ($items.Count -le 1) { continue }
            foreach ($old in $items[1..($items.Count - 1)]) {
                if (-not $Quiet) { $script:freedIncremental += (Get-DirSizeBytes -Path $old.FullName) }
                $script:removedIncDirs++
                Remove-Item -LiteralPath $old.FullName -Recurse -Force -ErrorAction SilentlyContinue
            }
        }
    }
}

$tmpDir = Join-Path $targetDir "tmp"
if (Test-Path -LiteralPath $tmpDir) {
    Remove-Item -LiteralPath $tmpDir -Recurse -Force -ErrorAction SilentlyContinue
}

if (-not $Quiet) {
    $depsMB = [math]::Round($freedDeps / 1MB, 1)
    $incMB = [math]::Round($freedIncremental / 1MB, 1)
    Write-Output ("prune-target: buang {0} berkas deps basi ({1} MB) dan {2} cache incremental lama ({3} MB); total {4} MB" -f `
            $removedDepsFiles, $depsMB, $removedIncDirs, $incMB, [math]::Round($depsMB + $incMB, 1))
}

exit 0
