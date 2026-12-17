param(
    [Parameter(Mandatory = $true)]
    [string]$Version,
    [string]$OutputPath = "dist/release-notes.md",
    [string]$ChangelogPath = "CHANGELOG.md",
    [string]$Repo = "seobaeksol/desk-mate",
    [string]$PreviousTag = ""
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    $cleanVersion = $Version.TrimStart('v')
    $currentTag = "v$cleanVersion"

    if ([string]::IsNullOrWhiteSpace($PreviousTag)) {
        $tags = @(git tag --sort=-v:refname 2>$null | Where-Object { $_ -match '^v\d+\.\d+\.\d+' })
        $foundCurrent = $false
        foreach ($t in $tags) {
            if ($t -eq $currentTag) {
                $foundCurrent = $true
                continue
            }
            if ($foundCurrent -or -not ($tags -contains $currentTag)) {
                $PreviousTag = $t
                break
            }
        }
    }

    $bodyLines = @()
    $extractedFromChangelog = $false

    if (Test-Path $ChangelogPath) {
        $lines = Get-Content -Path $ChangelogPath -Encoding UTF8
        $inSection = $false
        $headerPattern = "^##\s+\[?$([regex]::Escape($cleanVersion))\]?(\s|$)"

        foreach ($line in $lines) {
            if ($inSection) {
                if ($line -match '^##\s+') {
                    break
                }
                # Promote ### -> ## and #### -> ### so sections render as top-level headings in GitHub Releases
                if ($line -match '^###(#*)\s+(.*)$') {
                    $bodyLines += "##$($Matches[1]) $($Matches[2])"
                } else {
                    $bodyLines += $line
                }
            } elseif ($line -match $headerPattern) {
                $inSection = $true
                $extractedFromChangelog = $true
            }
        }
    }

    # Trim leading/trailing blank lines
    while ($bodyLines.Count -gt 0 -and [string]::IsNullOrWhiteSpace($bodyLines[0])) {
        $bodyLines = $bodyLines[1..($bodyLines.Count - 1)]
    }
    while ($bodyLines.Count -gt 0 -and [string]::IsNullOrWhiteSpace($bodyLines[$bodyLines.Count - 1])) {
        $bodyLines = $bodyLines[0..($bodyLines.Count - 2)]
    }

    if (-not $extractedFromChangelog -or $bodyLines.Count -eq 0) {
        Write-Warning "Version $cleanVersion not found in $ChangelogPath; falling back to git commit log."
        $range = if ([string]::IsNullOrWhiteSpace($PreviousTag)) { "HEAD" } else { "$PreviousTag..HEAD" }
        $commits = @(git log $range --no-merges --pretty=format:"- %s (%h)" 2>$null)
        $bodyLines = @("## Changes", "") + $commits
    }

    if (-not [string]::IsNullOrWhiteSpace($PreviousTag) -and -not [string]::IsNullOrWhiteSpace($Repo)) {
        $bodyLines += ""
        $bodyLines += "---"
        $bodyLines += "**Full Changelog**: https://github.com/$Repo/compare/$PreviousTag...$currentTag"
    }

    $outDir = Split-Path -Parent $OutputPath
    if (-not [string]::IsNullOrWhiteSpace($outDir)) {
        New-Item -ItemType Directory -Force -Path $outDir | Out-Null
    }

    $content = ($bodyLines -join "`n") + "`n"
    [System.IO.File]::WriteAllText((Join-Path $repoRoot $OutputPath), $content, (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "Release notes written to: $OutputPath"
} finally {
    Pop-Location
}
