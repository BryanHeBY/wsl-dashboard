param([Parameter(Mandatory = $true)][string]$Version)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path -LiteralPath "$PSScriptRoot/../..").Path
$zip = Join-Path $repo "target/release/WSLDashboard.$Version.Portable.x64.zip"
$setup = Join-Path $repo "build/releases/WSLDashboard.$Version.Setup.x64.exe"
$root = Join-Path $env:RUNNER_TEMP 'pilot-package-smoke'
$portable = Join-Path $root 'portable'
$installed = Join-Path $root 'installed'

function Assert-PilotBinaries([string]$Directory) {
    $gui = Join-Path $Directory 'wsldashboard.exe'
    $cli = Join-Path $Directory 'wsl-pilot.exe'
    foreach ($file in @($gui, $cli)) {
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            throw "Missing packaged binary: $file"
        }
    }
    & $cli --help
    if ($LASTEXITCODE -ne 0) { throw "Packaged CLI did not start: $cli" }
}

Expand-Archive -LiteralPath $zip -DestinationPath $portable
Assert-PilotBinaries $portable

# Run only on the disposable Windows runner. No daemon or login task is started.
$result = Start-Process -FilePath $setup -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$installed`"" -WindowStyle Hidden -Wait -PassThru
if ($result.ExitCode -ne 0) { throw "Test install failed: $($result.ExitCode)" }
Assert-PilotBinaries $installed
