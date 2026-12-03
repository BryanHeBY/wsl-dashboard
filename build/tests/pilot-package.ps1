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
$upgradedHome = Join-Path $root 'WSL Pilot'
$freshHome = Join-Path $env:ProgramFiles 'WSL Pilot'
$installLog = Join-Path $root 'install.log'

function Assert-PilotBinaries([string]$Directory) {
    $gui = Join-Path $Directory 'wsl-pilot-gui.exe'
    $cli = Join-Path $Directory 'wsl-pilot.exe'
    foreach ($file in @($gui, $cli)) {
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
    $process = Start-Process -FilePath $gui -ArgumentList '/version' -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "GUI entry point failed: $gui ($($process.ExitCode))"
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
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$runFixture = $false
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
function Assert-InstalledName([string]$Directory) {
    $installed = @(Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
        Where-Object { $_.DisplayName -in @('WSL Dashboard', 'WSL Pilot') })
    if ($installed.Count -ne 1 -or $installed[0].DisplayName -ne 'WSL Pilot' -or
        $installed[0].InstallLocation.TrimEnd('\') -ne $Directory -or
        $installed[0].DisplayIcon -ne (Join-Path $Directory 'wsl-pilot-gui.exe') -or
        (Test-Path -LiteralPath (Join-Path $Directory 'wsldashboard.exe'))) {
        throw "The installed name, directory or binaries still reference the legacy layout: $Directory"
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
        $uninstaller = (Get-ChildItem -LiteralPath $upgradedHome -Filter 'unins*.exe' -File).FullName
        $uninstall = Start-Process -FilePath $uninstaller -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -WindowStyle Hidden -Wait -PassThru
        if ($uninstall.ExitCode -ne 0) { throw "Upgrade uninstall failed: $($uninstall.ExitCode)" }
        Install-Pilot $setup
        Assert-PilotBinaries $freshHome
        Assert-Shortcuts 'WSL Pilot' $freshHome 'wsl-pilot-gui.exe'
        Assert-InstalledName $freshHome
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
    # 0.14.1 already used the new Installed Apps label while keeping the old directory.
    $appId = '{5CCAB770-FE6B-4A69-9486-74C5D24D3860}}_is1'
    $entry = "HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$appId"
    Set-ItemProperty -LiteralPath $entry -Name DisplayName -Value 'WSL Pilot'
    if ((Get-Item -LiteralPath $runKey).GetValue('WSLDashboard')) { throw 'Unexpected existing GUI startup value' }
    $legacyRun = '"' + (Join-Path $legacyHome 'wsldashboard.exe') + '" /silent'
    Set-ItemProperty -LiteralPath $runKey -Name WSLDashboard -Value $legacyRun
    $runFixture = $true

    # Simulate a running prior image without starting WSL from the old GUI.
    # The real old package and retained task have already been checked above.
    $fixture = Join-Path $root 'linger.rs'
    'fn main() { std::thread::sleep(std::time::Duration::from_secs(120)); }' | Set-Content -LiteralPath $fixture
    $oldGui = Join-Path $legacyHome 'wsldashboard.exe'
    $fixtureExe = Join-Path $root 'linger.exe'
    rustc $fixture -o $fixtureExe
    if ($LASTEXITCODE -ne 0) { throw 'Could not compile old-process fixture' }
    Copy-Item -LiteralPath $fixtureExe -Destination $oldGui -Force
    $oldProcess = Start-Process -FilePath $oldGui -WindowStyle Hidden -PassThru
    try {
        if ($oldProcess.HasExited) { throw 'Old-process fixture exited before upgrade' }
        Install-Pilot $setup
        if (-not $oldProcess.WaitForExit(5000)) { throw 'Upgrade left the old executable running' }
    } finally {
        if (-not $oldProcess.HasExited) { Stop-Process -InputObject $oldProcess -Force }
    }
    Assert-PilotBinaries $upgradedHome
    $cli = Join-Path $upgradedHome 'wsl-pilot.exe'
    if ($InstallerOnly) {
        $cliVersion = & $cli --version
        if ($LASTEXITCODE -ne 0 -or $cliVersion -ne "wsl-pilot $Version") {
            throw "Installed CLI version does not match the package: $cliVersion"
        }
    }
    Assert-Shortcuts 'WSL Pilot' $upgradedHome 'wsl-pilot-gui.exe'
    foreach ($link in (Get-Shortcuts 'WSL Dashboard')) {
        if (Test-Path -LiteralPath $link) { throw "Obsolete shortcut survived upgrade: $link" }
    }
    Assert-InstalledName $upgradedHome
    $expectedRun = '"' + (Join-Path $upgradedHome 'wsl-pilot-gui.exe') + '" /silent'
    if ((Get-Item -LiteralPath $runKey).GetValue('WSLDashboard') -ne $expectedRun) { throw 'Upgrade dropped the GUI startup path or mode' }
    $updatedTask = Get-ScheduledTask -TaskName $taskName
    if ($updatedTask.State -ne 'Disabled' -or $updatedTask.Actions.Execute -ne (Join-Path $upgradedHome 'wsl-pilot-gui.exe') -or
        $updatedTask.Actions.Arguments -ne $oldTask.Actions.Arguments -or $updatedTask.Principal.UserId -ne $oldTask.Principal.UserId) {
        throw 'Upgrade did not retarget the existing disabled task while preserving its settings'
    }
    if (Test-Path -LiteralPath $legacyHome) {
        $entries = (Get-ChildItem -LiteralPath $legacyHome -Force).Name -join ', '
        throw "Upgrade left the old installation directory: $entries"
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
    if ($runFixture) { Remove-ItemProperty -LiteralPath $runKey -Name WSLDashboard -ErrorAction SilentlyContinue }
    Unregister-ScheduledTask -TaskName $taskName -Confirm:$false -ErrorAction SilentlyContinue
}
