<#
.SYNOPSIS
Builds the Windows release and packs it into dist\.

Creates the zip, its SHA-256 checksum, and the release notes for the current
version, taken from CHANGELOG.md. Needs PowerShell 7 and Rust.
#>

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$root = Split-Path $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
Push-Location $root

try {
    $metadata = cargo metadata --format-version 1 --locked --filter-platform $target | ConvertFrom-Json
    $version = ($metadata.packages | Where-Object name -eq 'copy-for-ai').version
    $name = "copy-for-ai-v$version-windows-x64"

    # Read the notes first, so a missing changelog entry fails before the build.
    $changelog = Get-Content CHANGELOG.md -Raw
    $heading = '^## ' + [regex]::Escape($version) + ' - \d{4}-\d{2}-\d{2}'
    $pattern = '(?ms)' + $heading + '\s*?\n(.*?)(?=^## |\z)'
    if ($changelog -notmatch $pattern) {
        throw "CHANGELOG.md has no dated section for version $version"
    }
    $notes = $Matches[1].Trim()

    # Build the C runtime into the programs, so they also run on PCs without
    # the Visual C++ Redistributable.
    $previousFlags = $env:RUSTFLAGS
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    try {
        cargo build --release --locked --target $target
    }
    finally {
        $env:RUSTFLAGS = $previousFlags
    }

    $dist = Join-Path $root 'dist'
    $package = Join-Path $dist $name
    if (Test-Path $package) {
        Remove-Item $package -Recurse
    }
    New-Item -ItemType Directory $package | Out-Null

    $programs = Join-Path $metadata.target_directory "$target\release"
    Copy-Item "$programs\copy-for-ai.exe", "$programs\copy-for-ai-menu.exe", README.md, LICENSE $package

    # Most library licences require their text to be shipped with the programs.
    $licenses = foreach ($library in $metadata.packages | Where-Object source | Sort-Object name, version) {
        "=" * 80
        "$($library.name) $($library.version)"
        "License: $($library.license)"
        "Source: $($library.repository)"
        Get-ChildItem (Split-Path $library.manifest_path) -File |
            Where-Object Name -Match '^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICENSE)' |
            ForEach-Object { "`n--- $($_.Name) ---`n"; Get-Content $_.FullName -Raw }
    }
    Set-Content "$package\THIRD-PARTY-LICENSES.txt" $licenses

    $zip = Join-Path $dist "$name.zip"
    Compress-Archive $package $zip -Force
    $hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
    Set-Content "$zip.sha256" "$hash  $name.zip"
    Set-Content "$dist\release-notes.md" $notes

    Write-Host "Created $zip"
}
finally {
    Pop-Location
}
