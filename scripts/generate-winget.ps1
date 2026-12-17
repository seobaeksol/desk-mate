param(
    [string]$Version = "",
    [string]$MsiPath = ""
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

    if ([string]::IsNullOrWhiteSpace($MsiPath)) {
        $MsiPath = Join-Path $repoRoot "dist\desk-mate-v$cleanVersion-x64.msi"
    }

    $sha256 = "<REPLACE_WITH_MSI_SHA256>"
    $productCode = "{REPLACE-WITH-MSI-PRODUCT-CODE}"
    if (Test-Path $MsiPath) {
        $sha256 = (Get-FileHash -Path $MsiPath -Algorithm SHA256).Hash
        try {
            $installer = New-Object -ComObject WindowsInstaller.Installer
            $db = $installer.OpenDatabase($MsiPath, 0)
            $view = $db.OpenView("SELECT `Value` FROM `Property` WHERE `Property` = 'ProductCode'")
            $view.Execute()
            $record = $view.Fetch()
            if ($record) {
                $productCode = $record.StringData(1)
            }
            $view.Close()
        } catch {
            Write-Warning "Could not read ProductCode from MSI: $_"
        }
    } else {
        Write-Warning "MSI not found at $MsiPath. Generating template manifests with placeholder SHA256/ProductCode."
    }

    $outDir = Join-Path $repoRoot "dist\winget\$cleanVersion"
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null

    $pkgId = "seobaeksol.DeskMate"
    $installerUrl = "https://github.com/seobaeksol/desk-mate/releases/download/v$cleanVersion/desk-mate-v$cleanVersion-x64.msi"

    $versionYaml = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.version.1.6.0.schema.json
PackageIdentifier: $pkgId
PackageVersion: $cleanVersion
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.6.0
"@

    $installerYaml = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.installer.1.6.0.schema.json
PackageIdentifier: $pkgId
PackageVersion: $cleanVersion
InstallerType: msi
Scope: user
InstallModes:
  - interactive
  - silent
  - silentWithProgress
UpgradeBehavior: install
FileExtensions:
  - dmskin
Installers:
  - Architecture: x64
    InstallerUrl: $installerUrl
    InstallerSha256: $sha256
    ProductCode: '$productCode'
ManifestType: installer
ManifestVersion: 1.6.0
"@

    $enYaml = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.defaultLocale.1.6.0.schema.json
PackageIdentifier: $pkgId
PackageVersion: $cleanVersion
PackageLocale: en-US
Publisher: seobaeksol
PublisherUrl: https://github.com/seobaeksol/desk-mate
PublisherSupportUrl: https://github.com/seobaeksol/desk-mate/issues
Author: seobaeksol
PackageName: Desk Mate
PackageUrl: https://github.com/seobaeksol/desk-mate
License: MIT
LicenseUrl: https://github.com/seobaeksol/desk-mate/blob/main/LICENSE
ShortDescription: Lightweight, privacy-first Windows desktop typing companion with spring physics and a built-in GUI skin editor.
Tags:
  - desktop-companion
  - typing
  - mascot
  - skin-editor
ReleaseNotesUrl: https://github.com/seobaeksol/desk-mate/releases/tag/v$cleanVersion
ManifestType: defaultLocale
ManifestVersion: 1.6.0
"@

    $koYaml = @"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.locale.1.6.0.schema.json
PackageIdentifier: $pkgId
PackageVersion: $cleanVersion
PackageLocale: ko-KR
Publisher: seobaeksol
PublisherUrl: https://github.com/seobaeksol/desk-mate
PublisherSupportUrl: https://github.com/seobaeksol/desk-mate/issues
Author: seobaeksol
PackageName: Desk Mate
PackageUrl: https://github.com/seobaeksol/desk-mate
License: MIT
LicenseUrl: https://github.com/seobaeksol/desk-mate/blob/main/LICENSE
ShortDescription: 키보드 타이핑에 맞춰 스프링 물리 효과로 반응하는 경량·프라이버시 우선 Windows 데스크톱 컴패니언.
ReleaseNotesUrl: https://github.com/seobaeksol/desk-mate/releases/tag/v$cleanVersion
ManifestType: locale
ManifestVersion: 1.6.0
"@

    Set-Content -Path (Join-Path $outDir "$pkgId.yaml") -Value $versionYaml -Encoding UTF8
    Set-Content -Path (Join-Path $outDir "$pkgId.installer.yaml") -Value $installerYaml -Encoding UTF8
    Set-Content -Path (Join-Path $outDir "$pkgId.locale.en-US.yaml") -Value $enYaml -Encoding UTF8
    Set-Content -Path (Join-Path $outDir "$pkgId.locale.ko-KR.yaml") -Value $koYaml -Encoding UTF8

    Write-Host "WinGet manifests created in: $outDir"
} finally {
    Pop-Location
}
