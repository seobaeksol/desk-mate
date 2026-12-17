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

    $wixCmd = Get-Command wix -ErrorAction SilentlyContinue
    if (-not $wixCmd) {
        throw "WiX CLI ('wix') not found. Install with: dotnet tool install --global wix --version 5.0.0"
    }

    $extList = (wix extension list -g 2>$null | Out-String)
    foreach ($ext in @("WixToolset.UI.wixext", "WixToolset.Util.wixext")) {
        if ($extList -notmatch [regex]::Escape($ext)) {
            Write-Host "Installing WiX extension $ext/5.0.0..."
            wix extension add -g "$ext/5.0.0"
            if ($LASTEXITCODE -ne 0) {
                throw "Failed to install WiX extension $ext"
            }
        }
    }

    $distRoot = Join-Path $repoRoot "dist"
    New-Item -ItemType Directory -Force -Path $distRoot | Out-Null

    $msiPath = Join-Path $distRoot "desk-mate-v$cleanVersion-x64.msi"
    if (Test-Path $msiPath) {
        Remove-Item -Force $msiPath
    }

    Write-Host "Building MSI installer..."
    wix build "installer\desk-mate.wxs" `
        -ext WixToolset.UI.wixext `
        -ext WixToolset.Util.wixext `
        -arch x64 `
        -d ProductVersion="$cleanVersion" `
        -d ExePath="$exePath" `
        -d RepoRoot="$repoRoot" `
        -o "$msiPath"
    if ($LASTEXITCODE -ne 0) {
        throw "wix build failed with exit code $LASTEXITCODE"
    }

    $sizeMb = [math]::Round((Get-Item $msiPath).Length / 1MB, 2)
    Write-Host "MSI installer created: $msiPath ($sizeMb MB)"
} finally {
    Pop-Location
}
