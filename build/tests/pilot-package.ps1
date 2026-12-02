param([Parameter(Mandatory = $true)][string]$Version, [Parameter(Mandatory = $true)][string]$PreviousSetup, [switch]$InstallerOnly)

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
    $gui = Join-Path $Directory 'wsl-pilot-gui.exe'
    $legacy = Join-Path $Directory 'wsldashboard.exe'
    $cli = Join-Path $Directory 'wsl-pilot.exe'
    foreach ($file in @($gui, $cli, $legacy)) {
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            throw "Missing packaged binary: $file"
        }
        $built = Join-Path $repo "target/release/$(Split-Path -Leaf $file)"
        if ((Get-FileHash -LiteralPath $file).Hash -ne (Get-FileHash -LiteralPath $built).Hash) {
            throw "Packaged binary does not match this CI build: $file"
        }
    }
    # Both GUI names must run the new application. /version exits before
    # touching preferences, the tray, login tasks or the WSL controller.
    foreach ($entryPoint in @($gui, $legacy)) {
        $process = Start-Process -FilePath $entryPoint -ArgumentList '/version' -WindowStyle Hidden -Wait -PassThru
        if ($process.ExitCode -ne 0) {
            throw "GUI entry point failed: $entryPoint ($($process.ExitCode))"
        }
    }
    & $cli --help
    if ($LASTEXITCODE -ne 0) { throw "Packaged CLI did not start: $cli" }
}

# The installer needs an existing parent for its log even without a ZIP extraction.
New-Item -ItemType Directory -Path $root -Force | Out-Null

if (-not $InstallerOnly) {
    Expand-Archive -LiteralPath $zip -DestinationPath $portable
    Assert-PilotBinaries $portable
}

# Run only on the disposable Windows runner; no task action or daemon is executed.
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$taskName = "WSL Pilot ($sid)"
function Install-Pilot([string]$Installer) {
    # The legacy optional WSL scheduler is separate from the Pilot login task.
    $arguments = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=`"$installed`" /TASKS=`"desktopicon,startmenuicon`" /LOG=`"$installLog`""
    $result = Start-Process -FilePath $Installer -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if ($result.ExitCode -ne 0) { throw "Test install failed: $Installer ($($result.ExitCode))" }
}
function Assert-Shortcuts([string]$Executable) {
    $desktop = [Environment]::GetFolderPath('CommonDesktopDirectory')
    $startMenu = [Environment]::GetFolderPath('CommonPrograms')
    $shell = New-Object -ComObject WScript.Shell
    foreach ($link in @((Join-Path $desktop 'WSL Dashboard.lnk'), (Join-Path $startMenu 'WSL Dashboard/WSL Dashboard.lnk'))) {
        if (-not (Test-Path -LiteralPath $link -PathType Leaf)) { throw "Missing shortcut: $link" }
        $target = $shell.CreateShortcut($link).TargetPath
        if ($target -ne (Join-Path $installed $Executable)) { throw "Unexpected shortcut target: $target" }
    }
}
function Assert-StartupAbsent {
    if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) {
        throw 'Installer created a Pilot login task without user action'
    }
}
if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) {
    throw "A prior task would invalidate this disposable-runner test: $taskName"
}
try {
    Install-Pilot $PreviousSetup
    Assert-Shortcuts 'wsldashboard.exe'
    Assert-StartupAbsent

    $cli = Join-Path $installed 'wsl-pilot.exe'
    & $cli autostart enable
    if ($LASTEXITCODE -ne 0) { throw 'Could not create old-task fixture' }
    & $cli autostart disable
    if ($LASTEXITCODE -ne 0) { throw 'Could not disable old-task fixture' }
    $oldTask = Get-ScheduledTask -TaskName $taskName
    if ($oldTask.State -ne 'Disabled' -or $oldTask.Actions.Execute -ne (Join-Path $installed 'wsldashboard.exe')) {
        throw 'Legacy task fixture must be disabled and point to the old executable'
    }

    # Simulate a running prior image without starting WSL from the old GUI.
    # The real old package and retained task have already been checked above.
    $fixture = Join-Path $root 'linger.rs'
    'fn main() { std::thread::sleep(std::time::Duration::from_secs(120)); }' | Set-Content -LiteralPath $fixture
    $oldGui = Join-Path $installed 'wsldashboard.exe'
    rustc $fixture -o $oldGui
    if ($LASTEXITCODE -ne 0) { throw 'Could not compile old-process fixture' }
    $oldProcess = Start-Process -FilePath $oldGui -WindowStyle Hidden -PassThru
    try {
        if ($oldProcess.HasExited) { throw 'Old-process fixture exited before upgrade' }
        Install-Pilot $setup
        if (-not $oldProcess.WaitForExit(5000)) { throw 'Upgrade left the old executable running' }
    } finally {
        if (-not $oldProcess.HasExited) { Stop-Process -InputObject $oldProcess -Force }
    }
    Assert-PilotBinaries $installed
    if ($InstallerOnly) {
        $cliVersion = & $cli --version
        if ($LASTEXITCODE -ne 0 -or $cliVersion -ne "wsl-pilot $Version") {
            throw "Installed CLI version does not match the package: $cliVersion"
        }
    }
    Assert-Shortcuts 'wsl-pilot-gui.exe'
    $updatedTask = Get-ScheduledTask -TaskName $taskName
    if ($updatedTask.State -ne 'Disabled' -or $updatedTask.Actions.Execute -ne $oldTask.Actions.Execute -or $updatedTask.Actions.Arguments -ne $oldTask.Actions.Arguments) {
        throw 'Upgrade changed the existing disabled task'
    }
    Unregister-ScheduledTask -TaskName $taskName -Confirm:$false
    Install-Pilot $setup
    Assert-StartupAbsent
} catch {
    if (Test-Path -LiteralPath $installLog -PathType Leaf) {
        Get-Content -LiteralPath $installLog -Tail 80
    }
    throw
} finally {
    Unregister-ScheduledTask -TaskName $taskName -Confirm:$false -ErrorAction SilentlyContinue
}
