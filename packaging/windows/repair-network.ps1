$ErrorActionPreference = 'Stop'
$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell.exe -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit
}
$service = 'WdExitAgent'
$dir = Join-Path $env:ProgramW6432 'WdExit'
$agent = Join-Path $dir 'wd-agent.exe'
$shortcut = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\Usque.lnk'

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
    if (-not (Test-Path $agent)) { throw '没有找到已安装的服务' }
    Get-Process wd-exit -ErrorAction SilentlyContinue | Stop-Process -Force
    Stop-Agent
    Invoke-Checked $agent '--emergency-remove-kill-switch'
    Invoke-Checked $agent '--recover-state'
    Write-Host '网络已恢复。' -ForegroundColor Green
} catch {
    Write-Host "失败：$_" -ForegroundColor Red
}
Read-Host '按回车键关闭'
