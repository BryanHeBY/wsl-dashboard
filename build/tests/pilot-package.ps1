[CmdletBinding(DefaultParameterSetName = 'Upgrade')]
param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory, ParameterSetName = 'Upgrade')][string]$PreviousSetup,
    [Parameter(ParameterSetName = 'Upgrade')][switch]$InstallerOnly,
    [Parameter(Mandatory, ParameterSetName = 'Fresh')][switch]$FreshOnly
)

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Run this installation smoke test on a disposable GitHub-hosted runner.'
}
$repo = (Resolve-Path -LiteralPath "$PSScriptRoot/../..").Path
$zip = Join-Path $repo "target/release/WSLPilot.$Version.Portable.x64.zip"
$setup = Join-Path $repo "build/releases/WSLPilot.$Version.Setup.x64.exe"
$root = Join-Path $env:RUNNER_TEMP 'pilot-package-smoke'
$portable = Join-Path $root 'portable'
$legacyHome = Join-Path $root 'WSL Dashboard'
$freshHome = Join-Path $env:ProgramFiles 'WSL Pilot'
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
        $metadata = (Get-Item -LiteralPath $file).VersionInfo
        if ($metadata.ProductName -ne 'WSL Pilot' -or $metadata.OriginalFilename -ne (Split-Path -Leaf $file)) {
            throw "Unexpected application branding: $file"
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

if (-not $InstallerOnly -and -not $FreshOnly) {
    Expand-Archive -LiteralPath $zip -DestinationPath $portable
    Assert-PilotBinaries $portable
}

# Run only on the disposable Windows runner; no task action or daemon is executed.
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$taskName = "WSL Pilot ($sid)"
function Install-Pilot([string]$Installer, [string]$Directory = '') {
    # The legacy optional WSL scheduler is separate from the Pilot login task.
    $arguments = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /LANG=english /TASKS=`"desktopicon,startmenuicon`" /LOG=`"$installLog`""
    if ($Directory) { $arguments += " /DIR=`"$Directory`"" }
    $result = Start-Process -FilePath $Installer -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if ($result.ExitCode -ne 0) { throw "Test install failed: $Installer ($($result.ExitCode))" }
}
function Get-Shortcuts([string]$Brand) {
    $desktop = [Environment]::GetFolderPath('CommonDesktopDirectory')
    $startMenu = [Environment]::GetFolderPath('CommonPrograms')
    Join-Path $desktop "$Brand.lnk"
    Join-Path $startMenu "$Brand/$Brand.lnk"
}
function Assert-Shortcuts([string]$Brand, [string]$Directory, [string]$Executable) {
    $shell = New-Object -ComObject WScript.Shell
    foreach ($link in (Get-Shortcuts $Brand)) {
        if (-not (Test-Path -LiteralPath $link -PathType Leaf)) { throw "Missing shortcut: $link" }
        $target = $shell.CreateShortcut($link).TargetPath
        if ($target -ne (Join-Path $Directory $Executable)) { throw "Unexpected shortcut target: $target" }
    }
}
function Assert-StartupAbsent {
    if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) {
        throw 'Installer created a Pilot login task without user action'
    }
}
function Assert-SetupBrand([string]$Installer, [string]$ExpectedVersion) {
    $resource = (Get-Item -LiteralPath $Installer).VersionInfo
    $name = $resource.ProductName.TrimEnd()
    $productVersion = '{0}.{1}.{2}.{3}' -f $resource.ProductMajorPart, $resource.ProductMinorPart,
        $resource.ProductBuildPart, $resource.ProductPrivatePart
    $expected = ($ExpectedVersion -replace '-.*$', '') + '.0'
    if ($name -ne 'WSL Pilot Setup' -or $productVersion -ne $expected) {
        throw "Unexpected setup metadata: '$name' $productVersion (expected WSL Pilot Setup $expected)"
    }
}
if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) {
    throw "A prior task would invalidate this disposable-runner test: $taskName"
}
try {
    Assert-SetupBrand $setup $Version
    if ($FreshOnly) {
        # Uninstall can initialize the user's profile before cleanup. Run this after the
        # WSL test has exercised the upgraded installation with no existing profile.
        $uninstaller = (Get-ChildItem -LiteralPath $legacyHome -Filter 'unins*.exe' -File).FullName
        $uninstall = Start-Process -FilePath $uninstaller -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -WindowStyle Hidden -Wait -PassThru
        if ($uninstall.ExitCode -ne 0) { throw "Upgrade uninstall failed: $($uninstall.ExitCode)" }
        Install-Pilot $setup
        Assert-PilotBinaries $freshHome
        Assert-Shortcuts 'WSL Pilot' $freshHome 'wsl-pilot-gui.exe'
        Assert-StartupAbsent
        return
    }

    Install-Pilot $PreviousSetup $legacyHome
    Assert-Shortcuts 'WSL Dashboard' $legacyHome 'wsldashboard.exe'
    Assert-StartupAbsent

    $cli = Join-Path $legacyHome 'wsl-pilot.exe'
    & $cli autostart enable
    if ($LASTEXITCODE -ne 0) { throw 'Could not create old-task fixture' }
    & $cli autostart disable
    if ($LASTEXITCODE -ne 0) { throw 'Could not disable old-task fixture' }
    $oldTask = Get-ScheduledTask -TaskName $taskName
    if ($oldTask.State -ne 'Disabled' -or $oldTask.Actions.Execute -ne (Join-Path $legacyHome 'wsldashboard.exe')) {
        throw 'Legacy task fixture must be disabled and point to the old executable'
    }

    # Simulate a running prior image without starting WSL from the old GUI.
    # The real old package and retained task have already been checked above.
    $fixture = Join-Path $root 'linger.rs'
    'fn main() { std::thread::sleep(std::time::Duration::from_secs(120)); }' | Set-Content -LiteralPath $fixture
    $oldGui = Join-Path $legacyHome 'wsldashboard.exe'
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
    Assert-PilotBinaries $legacyHome
    if ($InstallerOnly) {
        $cliVersion = & $cli --version
        if ($LASTEXITCODE -ne 0 -or $cliVersion -ne "wsl-pilot $Version") {
            throw "Installed CLI version does not match the package: $cliVersion"
        }
    }
    Assert-Shortcuts 'WSL Pilot' $legacyHome 'wsl-pilot-gui.exe'
    foreach ($link in (Get-Shortcuts 'WSL Dashboard')) {
        if (Test-Path -LiteralPath $link) { throw "Obsolete shortcut survived upgrade: $link" }
    }
    $uninstallEntries = @(Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
        Where-Object { $_.DisplayName -in @('WSL Dashboard', 'WSL Pilot') })
    if ($uninstallEntries.Count -ne 1 -or $uninstallEntries[0].DisplayName -ne 'WSL Pilot') {
        throw 'Upgrade left unexpected entries in Windows Installed Apps'
    }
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
