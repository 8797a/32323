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
    foreach ($name in 'wd-exit.exe', 'wd-agent.exe', 'wintun.dll') {
        if (-not (Test-Path (Join-Path $PSScriptRoot $name))) { throw "缺少文件 $name，请先完整解压再安装" }
    }
    if (Get-Process wd-exit -ErrorAction SilentlyContinue) { throw '请先关闭 Usque 再安装' }

    # 升级时先停服务，并让旧服务还原它改过的网络设置。
    if (Get-Service $service -ErrorAction SilentlyContinue) {
        Stop-Agent
        if (Test-Path $agent) { Invoke-Checked $agent '--recover-state' }
    }

    New-Item -ItemType Directory -Force $dir | Out-Null
    foreach ($name in 'wd-exit.exe', 'wd-agent.exe', 'wintun.dll', 'wintun-LICENSE.txt', 'LICENSE.md',
        'uninstall.ps1', 'uninstall.cmd', 'repair-network.ps1', 'repair-network.cmd') {
        $source = Join-Path $PSScriptRoot $name
        if ((Test-Path $source) -and ($PSScriptRoot -ne $dir)) { Copy-Item $source $dir -Force }
    }

    $command = "`"$agent`" --service"
    if (Get-Service $service -ErrorAction SilentlyContinue) {
        Set-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Services\$service" ImagePath $command
    } else {
        New-Service -Name $service -BinaryPathName $command -DisplayName 'WD Exit Agent' -StartupType Manual | Out-Null
    }
    # 系统和管理员完全控制；登录用户只能查询状态和启动。
    Invoke-Checked sc.exe @('sdset', $service, 'D:P(A;;0xF01FF;;;SY)(A;;0xF01FF;;;BA)(A;;0x14;;;IU)')
    Invoke-Checked $agent '--validate-only'

    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    $link.TargetPath = Join-Path $dir 'wd-exit.exe'
    $link.WorkingDirectory = $dir
    $link.Save()
    Write-Host '安装完成。请从开始菜单打开 Usque。' -ForegroundColor Green
} catch {
    Write-Host "失败：$_" -ForegroundColor Red
}
Read-Host '按回车键关闭'
