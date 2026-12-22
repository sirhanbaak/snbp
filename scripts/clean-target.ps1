param(
    [switch]$Full,
    [switch]$Quiet
)

$ErrorActionPreference = "Continue"

$repoRoot = Split-Path -Parent $PSScriptRoot
$targetDir = Join-Path $repoRoot "target"
$pruneScript = Join-Path $PSScriptRoot "prune-target.ps1"

function Get-DirSizeMB {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path)) {
        return 0.0
    }
    $sum = (Get-ChildItem -LiteralPath $Path -Recurse -File -Force -ErrorAction SilentlyContinue |
        Measure-Object -Property Length -Sum).Sum
    if ($null -eq $sum) { return 0.0 }
    return [math]::Round(($sum / 1MB), 1)
}

function Remove-DirSafe {
    param([string]$Path)
    if (Test-Path -LiteralPath $Path) {
        Remove-Item -LiteralPath $Path -Recurse -Force -ErrorAction SilentlyContinue
    }
}

function Get-ProfileDirs {
    param([string]$Root)

    $found = New-Object System.Collections.ArrayList
    Get-ChildItem -LiteralPath $Root -Directory -ErrorAction SilentlyContinue | ForEach-Object {
        if ($_.Name -eq "wasm32-unknown-unknown") {
            Get-ChildItem -LiteralPath $_.FullName -Directory -ErrorAction SilentlyContinue | ForEach-Object {
                [void]$found.Add($_)
            }
        }
        elseif (Test-Path -LiteralPath (Join-Path $_.FullName "deps")) {
            [void]$found.Add($_)
        }
    }
    return $found
}

function Prune-DepsDir {
    param(
        [string]$DepsDir,
        [string[]]$WorkspacePrefixes,
        [datetime]$Cutoff
    )
    if (-not (Test-Path -LiteralPath $DepsDir)) {
        return
    }

    $groups = @{}
    $files = Get-ChildItem -LiteralPath $DepsDir -File -Force -ErrorAction SilentlyContinue
    foreach ($f in $files) {
        if ($f.Name -match '^([^\.]+?)-([0-9a-f]{16})(\..+)?$') {
            $prefix = $Matches[1]
            $ext = if ($Matches[3]) { $Matches[3] } else { "" }
            $key = "$prefix|$ext"
            if (-not $groups.ContainsKey($key)) {
                $groups[$key] = New-Object System.Collections.ArrayList
            }
            [void]$groups[$key].Add($f)
        }
    }

    foreach ($key in $groups.Keys) {
        $items = @($groups[$key] | Sort-Object LastWriteTime, Name)
        if ($items.Count -le 1) {
            continue
        }
        $prefix = ($key -split '\|', 2)[0]
        $isWorkspace = $WorkspacePrefixes -contains $prefix
        $candidates = @($items[0..($items.Count - 2)])
        foreach ($old in $candidates) {
            if ($isWorkspace -or $old.LastWriteTime -lt $Cutoff) {
                Remove-Item -LiteralPath $old.FullName -Force -ErrorAction SilentlyContinue
            }
        }
    }
}

if (-not (Test-Path -LiteralPath $targetDir)) {
    if (-not $Quiet) {
        Write-Output "target/ does not exist (0 MB)."
    }
    exit 0
}

$beforeMB = Get-DirSizeMB -Path $targetDir

if ($Full) {
    $dropSchemaPath = Join-Path $targetDir "debug\drop_schema.exe"
    $backupPath = Join-Path $env:TEMP ("snbp_preserve_drop_schema_" + [guid]::NewGuid().ToString("N") + ".exe")
    $hasDropSchema = Test-Path -LiteralPath $dropSchemaPath

    if ($hasDropSchema) {
        Copy-Item -LiteralPath $dropSchemaPath -Destination $backupPath -Force
    }

    foreach ($sub in @("debug", "release", "release-fast", "backend-release", "wasm32-unknown-unknown", "wasm-bindgen", "wasm-opt", "tmp")) {
        Remove-DirSafe -Path (Join-Path $targetDir $sub)
    }

    if ($hasDropSchema -and (Test-Path -LiteralPath $backupPath)) {
        $debugDir = Join-Path $targetDir "debug"
        if (-not (Test-Path -LiteralPath $debugDir)) {
            New-Item -ItemType Directory -Path $debugDir -Force | Out-Null
        }
        Move-Item -LiteralPath $backupPath -Destination $dropSchemaPath -Force
    }
} else {
    # 1) Buang yang sudah basi: berkas `deps` tanpa pasangan `.fingerprint` dan cache
    #    `incremental/<crate>-<hash>` lama (logika sama dengan hook Trunk post_build).
    if (Test-Path -LiteralPath $pruneScript) {
        & $pruneScript -Quiet
    }

    $workspacePrefixes = @(
        "backend",
        "libbackend",
        "shared",
        "libshared",
        "frontend",
        "libfrontend",
        "api_integration"
    )
    $cutoff = (Get-Date).AddDays(-1)

    Remove-DirSafe -Path (Join-Path $targetDir "tmp")

    # 2) Pembersihan lebih dalam untuk akhir fase: semua profil (debug, release,
    #    release-fast, backend-release, dan semua target wasm32) kehilangan folder
    #    `incremental/` serta `.pdb`, dan duplikat `deps` lama dipangkas.
    foreach ($profile in (Get-ProfileDirs -Root $targetDir)) {
        Remove-DirSafe -Path (Join-Path $profile.FullName "incremental")
        Prune-DepsDir -DepsDir (Join-Path $profile.FullName "deps") -WorkspacePrefixes $workspacePrefixes -Cutoff $cutoff

        Get-ChildItem -LiteralPath $profile.FullName -Filter "*.pdb" -File -Force -ErrorAction SilentlyContinue |
            Remove-Item -Force -ErrorAction SilentlyContinue
        $depsDir = Join-Path $profile.FullName "deps"
        if (Test-Path -LiteralPath $depsDir) {
            Get-ChildItem -LiteralPath $depsDir -Filter "*.pdb" -File -Force -ErrorAction SilentlyContinue |
                Remove-Item -Force -ErrorAction SilentlyContinue
        }
    }

    # 3) Jika bundel WASM release sudah ada, cache debug WASM (ratusan MB) dikorbankan.
    $wasmRoot = Join-Path $targetDir "wasm32-unknown-unknown"
    if (Test-Path -LiteralPath (Join-Path $wasmRoot "release")) {
        Remove-DirSafe -Path (Join-Path $wasmRoot "debug")
        Remove-DirSafe -Path (Join-Path $targetDir "wasm-bindgen\debug")
    }
}

$afterMB = Get-DirSizeMB -Path $targetDir
$freedMB = [math]::Round(($beforeMB - $afterMB), 1)

if (-not $Quiet) {
    Write-Output "target cleanup complete: before=${beforeMB} MB, after=${afterMB} MB, freed=${freedMB} MB"
}

