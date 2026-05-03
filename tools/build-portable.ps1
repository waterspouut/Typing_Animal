param(
    [switch]$SkipBuild,
    [switch]$StrictAssets,
    [switch]$IncludeUserAssets,
    [string]$OutputRoot = ""
)

$ErrorActionPreference = "Stop"

$scriptRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$repoRoot = (Resolve-Path (Join-Path $scriptRoot "..")).Path
if ([string]::IsNullOrWhiteSpace($OutputRoot)) {
    $OutputRoot = Join-Path $repoRoot "dist"
}

$packageDir = Join-Path $OutputRoot "TypingPet"
$requiredDirs = @("assets", "resources", "config")
$defaultAnimals = @("cat", "dog", "hedgehog")

function Assert-UnderRoot {
    param(
        [string]$Path,
        [string]$Root
    )

    $rootFull = [System.IO.Path]::GetFullPath($Root).TrimEnd('\')
    $pathFull = [System.IO.Path]::GetFullPath($Path).TrimEnd('\')
    if (-not ($pathFull.Equals($rootFull, [System.StringComparison]::OrdinalIgnoreCase) -or
            $pathFull.StartsWith($rootFull + "\", [System.StringComparison]::OrdinalIgnoreCase))) {
        throw "Refusing to write outside the workspace: $pathFull"
    }
}

function Find-Cargo {
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cargo) {
        return $cargo.Source
    }

    $fallback = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    if (Test-Path -LiteralPath $fallback -PathType Leaf) {
        return $fallback
    }

    throw "cargo.exe was not found. Install Rust first."
}

function Copy-DirectoryContents {
    param(
        [string]$Source,
        [string]$Destination,
        [string[]]$Include = @("*")
    )

    New-Item -ItemType Directory -Force -Path $Destination | Out-Null
    if (Test-Path -LiteralPath $Source -PathType Container) {
        foreach ($pattern in $Include) {
            $items = @(Get-ChildItem -Path (Join-Path $Source $pattern) -Force -ErrorAction SilentlyContinue)
            foreach ($item in $items) {
                Copy-Item -LiteralPath $item.FullName -Destination $Destination -Recurse -Force
            }
        }
    }
}

Assert-UnderRoot -Path $OutputRoot -Root $repoRoot
Assert-UnderRoot -Path $packageDir -Root $repoRoot

if (-not $SkipBuild) {
    $cargo = Find-Cargo
    Push-Location $repoRoot
    try {
        & $cargo build --release
        if ($LASTEXITCODE -ne 0) {
            throw "Release build failed."
        }
    } finally {
        Pop-Location
    }
}

$exePath = Join-Path $repoRoot "target\release\TypingPet.exe"
if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
    throw "TypingPet.exe was not found. Build the release binary first."
}

if (Test-Path -LiteralPath $packageDir) {
    Assert-UnderRoot -Path $packageDir -Root $repoRoot
    Remove-Item -LiteralPath $packageDir -Recurse -Force
}

New-Item -ItemType Directory -Force -Path $packageDir | Out-Null
foreach ($dir in $requiredDirs) {
    New-Item -ItemType Directory -Force -Path (Join-Path $packageDir $dir) | Out-Null
}

Copy-Item -LiteralPath $exePath -Destination (Join-Path $packageDir "TypingPet.exe") -Force

$resourcesSource = Join-Path $repoRoot "resources"
$resourcesDest = Join-Path $packageDir "resources"
Copy-DirectoryContents -Source $resourcesSource -Destination $resourcesDest

$assetsSource = Join-Path $repoRoot "assets"
$assetsDest = Join-Path $packageDir "assets"
foreach ($animal in $defaultAnimals) {
    Copy-DirectoryContents -Source (Join-Path $assetsSource $animal) -Destination (Join-Path $assetsDest $animal)
}

$userAssetsSource = Join-Path $assetsSource "user"
$userAssetsDest = Join-Path $assetsDest "user"
New-Item -ItemType Directory -Force -Path $userAssetsDest | Out-Null
if (Test-Path -LiteralPath (Join-Path $userAssetsSource "README.md") -PathType Leaf) {
    Copy-Item -LiteralPath (Join-Path $userAssetsSource "README.md") -Destination $userAssetsDest -Force
}
if ($IncludeUserAssets) {
    Copy-DirectoryContents -Source $userAssetsSource -Destination $userAssetsDest -Include @("*.png")
}

foreach ($file in @("LICENSE", "README.md", "README.en.md", "README.ja.md", "README.zh-CN.md")) {
    $source = Join-Path $repoRoot $file
    if (Test-Path -LiteralPath $source -PathType Leaf) {
        Copy-Item -LiteralPath $source -Destination (Join-Path $packageDir $file) -Force
    }
}

$portableReadme = @"
TypingPet portable package

Run TypingPet.exe.

Folder rules:
- assets/cat, assets/dog, assets/hedgehog contain the default 512x512 PNG frames.
- assets/user is for user-generated pet assets.
- config is created next to TypingPet.exe. settings.json and secret.dat are local-only runtime files.
- Do not ship config/secret.dat. It contains an encrypted API key for the current Windows user.

AI generation is not required for offline use.
"@
$portableReadme | Set-Content -LiteralPath (Join-Path $packageDir "PORTABLE_README.txt") -Encoding UTF8

$assetReportPath = Join-Path $packageDir "asset-report.json"
$validateScript = Join-Path $scriptRoot "validate-assets.ps1"
& $validateScript -AssetsRoot (Join-Path $packageDir "assets") -ReportPath $assetReportPath -Strict:$StrictAssets
if ($LASTEXITCODE -ne 0) {
    throw "Asset validation failed."
}

Write-Host ""
Write-Host "Portable package created:"
Write-Host $packageDir
Write-Host ""
Write-Host "Run:"
Write-Host (Join-Path $packageDir "TypingPet.exe")
