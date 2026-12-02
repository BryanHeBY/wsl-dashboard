param (
    [Parameter(Mandatory=$true)] [string]$Version,
    [Parameter(Mandatory=$false)] [ValidateSet("x64","arm64")] [string]$Arch = "x64"
)

Write-Host "--------------------------------------------------"
Write-Host "[START] Preparing assets for version: $Version ($Arch)"
Write-Host "--------------------------------------------------"

# 1. Call Inno Setup to build the installer
Write-Host "[INFO] Building Installer using Inno Setup..."
try {
    .\build\setup\build.ps1 -Version "$Version" -Arch $Arch -ErrorAction Stop
    Write-Host "[OK] Installer build completed."
} catch {
    Write-Error "[ERROR] Failed to build installer: $_"
    exit 1
}

# 2. Prepare Portable Assets
Write-Host "`n[INFO] Preparing Portable assets..."
# x64 is built natively into target/release, arm64 is cross-compiled into its own target directory
if ($Arch -eq "arm64") {
    $release_dir = "target/aarch64-pc-windows-msvc/release"
} else {
    $release_dir = "target/release"
}
$binaries = @("wsl-pilot-gui.exe", "wsl-pilot.exe", "wsldashboard.exe")
$portable_zip = "WSLDashboard.$Version.Portable.$Arch.zip"

Push-Location $release_dir
try {
    foreach ($binary in $binaries) {
        if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) {
            throw "Portable binary not found at $release_dir/$binary"
        }
    }
    # Preserve the sibling names used by the CLI to launch the daemon.
    if (Test-Path -LiteralPath $portable_zip) {
        Remove-Item -LiteralPath $portable_zip -Force -ErrorAction Stop
    }
    Compress-Archive -LiteralPath $binaries -DestinationPath $portable_zip -CompressionLevel Optimal -ErrorAction Stop
    Write-Host "[OK] Created: $portable_zip"
} finally {
    Pop-Location
}

Write-Host "`n[SUCCESS] All assets are prepared and compressed."
Write-Host "--------------------------------------------------`n"

exit 0
