$ErrorActionPreference = 'Stop'
$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell.exe -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit
}
$service = 'WdExitAgent'
$dir = Join-Path $env:ProgramW6432 'WdExit'
$agent = Join-Path $dir 'wd-agent.exe'
$oldShortcut = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\Usque.lnk'
$shortcut = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\WD Exit.lnk'

function Invoke-Checked($file, $arguments) {
    & $file $arguments | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "$file $arguments 失败，退出码 $LASTEXITCODE" }
}

function Stop-Agent {
    if (Get-Service $service -ErrorAction SilentlyContinue) {
        Stop-Service $service -Force
        (Get-Service $service).WaitForStatus('Stopped', [TimeSpan]::FromSeconds(40))
    }
}

try {
    if (Get-Process wd-exit -ErrorAction SilentlyContinue) { throw '请先关闭 WD 再卸载' }
    if (Get-Service $service -ErrorAction SilentlyContinue) {
        Stop-Agent
        if (Test-Path $agent) {
            # 先撤掉断网保护，再还原网络设置；失败就停下，避免删掉后无法联网。
            Invoke-Checked $agent '--emergency-remove-kill-switch'
            Invoke-Checked $agent '--recover-state'
            Invoke-Checked $agent '--finalize-uninstall'
        }
        Invoke-Checked sc.exe @('delete', $service)
    }
    Remove-Item $shortcut, $oldShortcut -Force -ErrorAction SilentlyContinue
    Set-Location $env:TEMP
    Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
    # 当前用户留下的程序、网页缓存和开机启动项。
    Remove-Item (Join-Path $env:LOCALAPPDATA 'WdExit\app'), (Join-Path $env:LOCALAPPDATA 'WdExit\web'), (Join-Path $env:LOCALAPPDATA 'wd\web') -Recurse -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'WdExit' -ErrorAction SilentlyContinue
    Write-Host '已卸载。' -ForegroundColor Green
} catch {
    Write-Host "失败：$_" -ForegroundColor Red
}
Read-Host '按回车键关闭'
