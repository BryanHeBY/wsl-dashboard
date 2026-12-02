param([Parameter(Mandatory = $true)][string]$Version)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path -LiteralPath "$PSScriptRoot/../..").Path
$zip = Join-Path $repo "target/release/WSLDashboard.$Version.Portable.x64.zip"
$setup = Join-Path $repo "build/releases/WSLDashboard.$Version.Setup.x64.exe"
$root = Join-Path $env:RUNNER_TEMP 'pilot-package-smoke'
$portable = Join-Path $root 'portable'
# The installer normalizes its destination to an app-named directory.
$installed = Join-Path $root 'WSL Dashboard'
$installLog = Join-Path $root 'install.log'

function Assert-PilotBinaries([string]$Directory) {
    $gui = Join-Path $Directory 'wsldashboard.exe'
    $cli = Join-Path $Directory 'wsl-pilot.exe'
    foreach ($file in @($gui, $cli)) {
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            throw "Missing packaged binary: $file"
        }
        $built = Join-Path $repo "target/release/$(Split-Path -Leaf $file)"
        if ((Get-FileHash -LiteralPath $file).Hash -ne (Get-FileHash -LiteralPath $built).Hash) {
            throw "Packaged binary does not match this CI build: $file"
        }
    }
    & $cli --help
    if ($LASTEXITCODE -ne 0) { throw "Packaged CLI did not start: $cli" }
}

Expand-Archive -LiteralPath $zip -DestinationPath $portable
Assert-PilotBinaries $portable

# Run only on the disposable Windows runner. No daemon or login task is started.
try {
    $arguments = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$installed`" /LOG=`"$installLog`""
    $result = Start-Process -FilePath $setup -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if ($result.ExitCode -ne 0) { throw "Test install failed: $($result.ExitCode)" }
    Assert-PilotBinaries $installed
} catch {
    if (Test-Path -LiteralPath $installLog -PathType Leaf) {
        Get-Content -LiteralPath $installLog -Tail 80
    }
    throw
}
