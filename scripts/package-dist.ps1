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

function Assert-DirectoryContainsFile {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Directory,

        [Parameter(Mandatory = $true)]
        [string]$Filter
    )

    if (-not (Test-Path -LiteralPath $Directory -PathType Container)) {
        throw "Required asset directory is missing: $Directory"
    }

    $match = Get-ChildItem -LiteralPath $Directory -File -Filter $Filter |
        Select-Object -First 1
    if ($null -eq $match) {
        throw "Required asset matching '$Filter' is missing from: $Directory"
    }
}

function Get-PathSizeBytes {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path
    )

    if (Test-Path -LiteralPath $Path -PathType Leaf) {
        return (Get-Item -LiteralPath $Path).Length
    }

    return [long](
        (Get-ChildItem -LiteralPath $Path -File -Recurse |
            Measure-Object -Property Length -Sum).Sum
    )
}

$scriptDirectory = Split-Path -Parent $PSCommandPath
$projectRoot = (Resolve-Path -LiteralPath (Join-Path $scriptDirectory "..")).Path
$projectRoot = Get-NormalizedFullPath -Path $projectRoot

$cargoManifest = Join-Path $projectRoot "Cargo.toml"
$releaseExe = Join-Path $projectRoot "target\release\xiaohu-pet.exe"
$sourceAssets = Join-Path $projectRoot "assets"
$sourceFrames2x = Join-Path $sourceAssets "frames_2x"
$sourceDialogues = Join-Path $sourceAssets "dialogues"
$distCandidate = Join-Path $projectRoot "dist"
$archiveCandidate = Join-Path $projectRoot "xiaohu-pet-windows-x64.zip"
$compatibilityProbeName = "idle_asset_root_probe.png"
$compatibilityProbeBase64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="

if (-not (Test-Path -LiteralPath $cargoManifest -PathType Leaf)) {
    throw "Cargo.toml was not found at the expected project root: $projectRoot"
}
if (-not (Test-Path -LiteralPath $sourceFrames2x -PathType Container)) {
    throw "Required asset directory is missing: $sourceFrames2x"
}
if (-not (Test-Path -LiteralPath $sourceDialogues -PathType Container)) {
    throw "Required asset directory is missing: $sourceDialogues"
}

Assert-DirectoryContainsFile -Directory $sourceFrames2x -Filter "idle_*.png"
Assert-DirectoryContainsFile -Directory $sourceFrames2x -Filter "hide_*.png"
Assert-DirectoryContainsFile -Directory $sourceFrames2x -Filter "show_*.png"
Assert-DirectoryContainsFile -Directory $sourceFrames2x -Filter "hole.png"
Assert-DirectoryContainsFile -Directory (Join-Path $sourceFrames2x "head_exercise") -Filter "*.png"
Assert-DirectoryContainsFile -Directory (Join-Path $sourceFrames2x "eating") -Filter "*.png"
Assert-DirectoryContainsFile -Directory $sourceDialogues -Filter "*.txt"

$distPath = Assert-PathUnderProjectRoot -CandidatePath $distCandidate -ProjectRoot $projectRoot
$archivePath = Assert-PathUnderProjectRoot -CandidatePath $archiveCandidate -ProjectRoot $projectRoot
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
    & cargo build --release --bin xiaohu-pet
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release --bin xiaohu-pet failed with exit code $LASTEXITCODE"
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
if (Test-Path -LiteralPath $archivePath) {
    Remove-Item -LiteralPath $archivePath -Force
}

$distAssets = Join-Path $distPath "assets"
$distFrames2x = Join-Path $distAssets "frames_2x"
$distDialogues = Join-Path $distAssets "dialogues"
$distPet = Join-Path $distAssets "pet"
$distCompatibilityProbe = Join-Path $distPet $compatibilityProbeName
$distExe = Join-Path $distPath "xiaohu-pet.exe"

New-Item -ItemType Directory -Path $distAssets -Force | Out-Null
New-Item -ItemType Directory -Path $distPet -Force | Out-Null

Copy-Item -LiteralPath $releaseExe -Destination $distExe
Copy-Item -LiteralPath $sourceFrames2x -Destination $distAssets -Recurse -Force
Copy-Item -LiteralPath $sourceDialogues -Destination $distAssets -Recurse -Force
[System.IO.File]::WriteAllBytes(
    $distCompatibilityProbe,
    [System.Convert]::FromBase64String($compatibilityProbeBase64)
)

Push-Location $projectRoot
try {
    & cargo run --release --quiet --example png_optimize -- $distFrames2x
    if ($LASTEXITCODE -ne 0) {
        throw "lossless PNG optimization failed with exit code $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}

$requiredPaths = @(
    $distExe,
    $distFrames2x,
    $distDialogues,
    $distCompatibilityProbe
)
foreach ($requiredPath in $requiredPaths) {
    if (-not (Test-Path -LiteralPath $requiredPath)) {
        throw "Distribution validation failed; required path is missing: $requiredPath"
    }
}

$framesDifference = Compare-Object `
    -ReferenceObject (Get-RelativeFileList -Root $sourceFrames2x) `
    -DifferenceObject (Get-RelativeFileList -Root $distFrames2x)
if ($framesDifference) {
    throw "Distribution validation failed; frames_2x does not match the source file list."
}

$dialogueDifference = Compare-Object `
    -ReferenceObject (Get-RelativeFileList -Root $sourceDialogues) `
    -DifferenceObject (Get-RelativeFileList -Root $distDialogues)
if ($dialogueDifference) {
    throw "Distribution validation failed; dialogues does not match the source file list."
}

$petFiles = @(Get-RelativeFileList -Root $distPet)
if ($petFiles.Count -ne 1 -or $petFiles[0] -ne $compatibilityProbeName) {
    throw "Distribution validation failed; the compatibility pet directory must contain only $compatibilityProbeName."
}

$unexpectedAssetEntries = @(
    Get-ChildItem -LiteralPath $distAssets -Force |
        Where-Object { $_.Name -notin @("frames_2x", "dialogues", "pet") }
)
if ($unexpectedAssetEntries.Count -gt 0) {
    throw "Distribution validation failed; unexpected entries were found under dist/assets."
}

$unexpectedTopLevel = @(
    Get-ChildItem -LiteralPath $distPath -Force |
        Where-Object { $_.Name -notin @("xiaohu-pet.exe", "assets") }
)
if ($unexpectedTopLevel.Count -gt 0) {
    throw "Distribution validation failed; unexpected top-level entries were found in dist."
}

Compress-Archive `
    -Path (Join-Path $distPath "*") `
    -DestinationPath $archivePath `
    -CompressionLevel Optimal `
    -Force
if (-not (Test-Path -LiteralPath $archivePath -PathType Leaf)) {
    throw "Distribution archive was not generated: $archivePath"
}

$exeBytes = Get-PathSizeBytes -Path $distExe
$assetBytes = Get-PathSizeBytes -Path $distAssets
$totalBytes = $exeBytes + $assetBytes
$archiveBytes = Get-PathSizeBytes -Path $archivePath

Write-Host "Distribution package created and verified:"
Write-Host "  $distPath"
Write-Host "  xiaohu-pet.exe"
Write-Host "  assets/frames_2x (losslessly optimized runtime animation frames)"
Write-Host "  assets/dialogues (editable local dialogue text)"
Write-Host "  assets/pet/$compatibilityProbeName (68-byte asset-root probe; never used for rendering)"
Write-Host ("  executable size: {0:N2} MiB" -f ($exeBytes / 1MB))
Write-Host ("  asset size:      {0:N2} MiB" -f ($assetBytes / 1MB))
Write-Host ("  total size:      {0:N2} MiB" -f ($totalBytes / 1MB))
Write-Host ("  archive size:    {0:N2} MiB" -f ($archiveBytes / 1MB))
Write-Host "  archive:         $archivePath"
