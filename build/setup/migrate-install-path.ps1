# SPDX-License-Identifier: GPL-3.0-only
param(
    [Parameter(Mandatory)][string]$PreviousInstall,
    [Parameter(Mandatory)][string]$CurrentInstall
)

$ErrorActionPreference = 'Stop'
$oldDir = Get-Item -LiteralPath $PreviousInstall
$newDir = Get-Item -LiteralPath $CurrentInstall
$newGui = Join-Path $newDir.FullName 'wsl-pilot-gui.exe'
if (-not $oldDir.PSIsContainer -or $oldDir.Name -ne 'WSL Dashboard' -or -not $newDir.PSIsContainer -or
    (($oldDir.Attributes -bor $newDir.Attributes) -band [IO.FileAttributes]::ReparsePoint) -or
    $newDir.FullName -eq $oldDir.FullName -or
    $newDir.FullName.StartsWith($oldDir.FullName + '\', [StringComparison]::OrdinalIgnoreCase) -or
    -not (Test-Path -LiteralPath $newGui -PathType Leaf)) {
    throw 'The installation directories could not be verified.'
}

$oldGui = @((Join-Path $oldDir.FullName 'wsldashboard.exe'), (Join-Path $oldDir.FullName 'wsl-pilot-gui.exe'))
$oldCli = Join-Path $oldDir.FullName 'wsl-pilot.exe'
$newCli = Join-Path $newDir.FullName 'wsl-pilot.exe'
$undo = [Collections.Generic.Stack[scriptblock]]::new()
try {
    foreach ($task in Get-ScheduledTask) {
        if ($task.TaskPath -notlike '\WSLDashboard\*' -and
            -not ($task.TaskPath -eq '\' -and $task.TaskName -match '^WSL Pilot \(S-1-[0-9-]+\)$')) { continue }

        $actions = @($task.Actions | ForEach-Object { [Microsoft.Management.Infrastructure.CimInstance]::new($_) })
        $modified = $false
        foreach ($action in $actions) {
            if ($action.CimClass.CimClassName -ne 'MSFT_TaskExecAction') { continue }
            $executable = [Environment]::ExpandEnvironmentVariables(([string]$action.Execute).Trim('"'))
            if ($executable -in $oldGui) { $action.Execute = $newGui }
            elseif ($executable -eq $oldCli) { $action.Execute = $newCli }
            else { continue }
            if ($action.WorkingDirectory -eq $oldDir.FullName) { $action.WorkingDirectory = $newDir.FullName }
            $modified = $true
        }
        if ($modified) {
            $identity = @{ TaskName = $task.TaskName; TaskPath = $task.TaskPath }
            $previousActions = $task.Actions
            $undo.Push({ Set-ScheduledTask @identity -Action $previousActions | Out-Null }.GetNewClosure())
            Set-ScheduledTask @identity -Action $actions | Out-Null
        }
    }

    # Keep the value name so Windows retains its StartupApproved state.
    foreach ($registryProfile in Get-ChildItem -LiteralPath 'Registry::HKEY_USERS') {
        if ($registryProfile.PSChildName -notmatch '^S-1-[0-9-]+$') { continue }
        $run = Join-Path $registryProfile.PSPath 'Software\Microsoft\Windows\CurrentVersion\Run'
        if (-not (Test-Path -LiteralPath $run)) { continue }
        foreach ($valueName in 'WSLPilot', 'WSLDashboard') {
            $value = (Get-Item -LiteralPath $run).GetValue($valueName)
            if ($value -isnot [string]) { continue }
            if ($value -match '^"([^"]+)"(\s.*)?$' -and $Matches[1] -in $oldGui) {
                $updated = '"' + $newGui + '"' + $Matches[2]
                $undo.Push({ Set-ItemProperty -LiteralPath $run -Name $valueName -Value $value }.GetNewClosure())
                Set-ItemProperty -LiteralPath $run -Name $valueName -Value $updated
            }
        }
    }
} catch {
    while ($undo.Count) {
        try { & ($undo.Pop()) } catch { Write-Warning $_.Exception.Message }
    }
    throw
}
