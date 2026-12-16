param(
    [string]$Version = "",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $cargoToml = Get-Content -Raw "Cargo.toml"
        if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
            $Version = $Matches[1]
        } else {
            throw "Could not determine version from Cargo.toml"
        }
    }

    $cleanVersion = $Version.TrimStart('v')

    if (-not $SkipBuild) {
        Write-Host "Building release binary..."
        cargo build --release
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release failed"
        }
    }

    $exePath = Join-Path $repoRoot "target\release\desk-mate.exe"
    if (-not (Test-Path $exePath)) {
        throw "Release binary not found at $exePath"
    }

    Write-Host "Running self-test..."
    $proc = Start-Process -FilePath $exePath -ArgumentList "--self-test" -Wait -PassThru -NoNewWindow
    if ($proc.ExitCode -ne 0) {
        throw "desk-mate --self-test failed with exit code $($proc.ExitCode)"
    }

    $pkgName = "desk-mate-v$cleanVersion-win64"
    $distRoot = Join-Path $repoRoot "dist"
    $stageDir = Join-Path $distRoot $pkgName
    $zipPath = Join-Path $distRoot "$pkgName.zip"

    if (Test-Path $stageDir) {
        Remove-Item -Recurse -Force $stageDir
    }
    if (Test-Path $zipPath) {
        Remove-Item -Force $zipPath
    }

    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null
    Copy-Item $exePath (Join-Path $stageDir "desk-mate.exe")
    Copy-Item "README.md" (Join-Path $stageDir "README.md")
    Copy-Item "README.ko.md" (Join-Path $stageDir "README.ko.md")
    Copy-Item "LICENSE" (Join-Path $stageDir "LICENSE")
    Copy-Item "docs\SKIN_GUIDE.md" (Join-Path $stageDir "SKIN_GUIDE.md")
    Copy-Item "docs\SKIN_GUIDE.ko.md" (Join-Path $stageDir "SKIN_GUIDE.ko.md")

    Compress-Archive -Path (Join-Path $stageDir "*") -DestinationPath $zipPath -CompressionLevel Optimal
    $sizeMb = [math]::Round((Get-Item $zipPath).Length / 1MB, 2)
    Write-Host "Package created: $zipPath ($sizeMb MB)"
} finally {
    Pop-Location
}
