[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

function Get-NormalizedFullPath {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path
    )

    return [System.IO.Path]::GetFullPath($Path).TrimEnd(
        [System.IO.Path]::DirectorySeparatorChar,
        [System.IO.Path]::AltDirectorySeparatorChar
    )
}

function Assert-PathUnderProjectRoot {
    param(
        [Parameter(Mandatory = $true)]
        [string]$CandidatePath,

        [Parameter(Mandatory = $true)]
        [string]$ProjectRoot
    )

    $candidate = Get-NormalizedFullPath -Path $CandidatePath
    $root = Get-NormalizedFullPath -Path $ProjectRoot
    $rootPrefix = $root + [System.IO.Path]::DirectorySeparatorChar

    if (-not $candidate.StartsWith($rootPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Refusing to modify a path outside the project root: $candidate"
    }

    return $candidate
}

function Get-RelativeFileList {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Root
    )

    $normalizedRoot = Get-NormalizedFullPath -Path $Root
    $prefixLength = $normalizedRoot.Length + 1

    return @(
        Get-ChildItem -LiteralPath $normalizedRoot -File -Recurse |
            ForEach-Object { $_.FullName.Substring($prefixLength) } |
            Sort-Object
    )
}

$scriptDirectory = Split-Path -Parent $PSCommandPath
$projectRoot = (Resolve-Path -LiteralPath (Join-Path $scriptDirectory "..")).Path
$projectRoot = Get-NormalizedFullPath -Path $projectRoot

$cargoManifest = Join-Path $projectRoot "Cargo.toml"
$releaseExe = Join-Path $projectRoot "target\release\xiaohu-pet.exe"
$sourceAssets = Join-Path $projectRoot "assets"
$sourcePet = Join-Path $sourceAssets "pet"
$sourceDialogues = Join-Path $sourceAssets "dialogues"
$distCandidate = Join-Path $projectRoot "dist"

if (-not (Test-Path -LiteralPath $cargoManifest -PathType Leaf)) {
    throw "Cargo.toml was not found at the expected project root: $projectRoot"
}
if (-not (Test-Path -LiteralPath $sourcePet -PathType Container)) {
    throw "Required asset directory is missing: $sourcePet"
}
if (-not (Test-Path -LiteralPath $sourceDialogues -PathType Container)) {
    throw "Required asset directory is missing: $sourceDialogues"
}

$distPath = Assert-PathUnderProjectRoot -CandidatePath $distCandidate -ProjectRoot $projectRoot
$expectedDistPath = Get-NormalizedFullPath -Path (Join-Path $projectRoot "dist")
if (-not $distPath.Equals($expectedDistPath, [System.StringComparison]::OrdinalIgnoreCase)) {
    throw "The dist path is not the project's direct dist directory: $distPath"
}

if (Test-Path -LiteralPath $distPath) {
    $resolvedDist = (Resolve-Path -LiteralPath $distPath).Path
    $resolvedDist = Assert-PathUnderProjectRoot -CandidatePath $resolvedDist -ProjectRoot $projectRoot
    if (-not $resolvedDist.Equals($expectedDistPath, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Resolved dist path does not match the expected project directory: $resolvedDist"
    }

    $distItem = Get-Item -LiteralPath $distPath -Force
    if (($distItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
        throw "Refusing to rebuild dist because it is a symbolic link, junction, or other reparse point: $distPath"
    }
}

Push-Location $projectRoot
try {
    & cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed with exit code $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}

if (-not (Test-Path -LiteralPath $releaseExe -PathType Leaf)) {
    throw "Release executable was not generated: $releaseExe"
}

if (Test-Path -LiteralPath $distPath) {
    Remove-Item -LiteralPath $distPath -Recurse -Force
}

$distAssets = Join-Path $distPath "assets"
$distExe = Join-Path $distPath "xiaohu-pet.exe"

New-Item -ItemType Directory -Path $distAssets -Force | Out-Null

Copy-Item -LiteralPath $releaseExe -Destination $distExe
Copy-Item -Path (Join-Path $sourceAssets "*") -Destination $distAssets -Recurse -Force

$requiredPaths = @(
    $distExe,
    (Join-Path $distAssets "pet"),
    (Join-Path $distAssets "dialogues"),
    (Join-Path $distAssets "frames"),
    (Join-Path $distAssets "frames_2x"),
    (Join-Path $distAssets "frames.json")
)
foreach ($requiredPath in $requiredPaths) {
    if (-not (Test-Path -LiteralPath $requiredPath)) {
        throw "Distribution validation failed; required path is missing: $requiredPath"
    }
}

$assetDifference = Compare-Object `
    -ReferenceObject (Get-RelativeFileList -Root $sourceAssets) `
    -DifferenceObject (Get-RelativeFileList -Root $distAssets)
if ($assetDifference) {
    throw "Distribution validation failed; assets does not match the source file list."
}

$unexpectedTopLevel = @(
    Get-ChildItem -LiteralPath $distPath -Force |
        Where-Object { $_.Name -notin @("xiaohu-pet.exe", "assets") }
)
if ($unexpectedTopLevel.Count -gt 0) {
    throw "Distribution validation failed; unexpected top-level entries were found in dist."
}

Write-Host "Distribution package created and verified:"
Write-Host "  $distPath"
Write-Host "  xiaohu-pet.exe"
Write-Host "  assets (pet, frames, frames_2x, metadata, and dialogues)"
