#Requires -Version 5.1
#Requires -RunAsAdministrator
<#
  Rust-Qt Windows remote-access helper.

  Run in an elevated PowerShell on the Windows machine that should run the tests.
  - enables WinRM over HTTP (port 5985) so Rust-Qt can be tested over the LAN
  - starts an existing FRP service / scheduled task if one is installed
  - optionally starts the old JQt WSL node (nginx/sslh/ttyd) and refreshes the
    portproxy that publishes it through FRP
  - prints host name, user and IPv4 addresses

  Examples:
    .\enable-remote.ps1
    .\enable-remote.ps1 -StartJqtWsl
    .\enable-remote.ps1 -FrpcConfig C:\frp\frpc.ini -StartJqtWsl
#>
[CmdletBinding()]
param(
    [switch]$SkipWinRm,
    [string]$FrpcConfig = "",
    [switch]$StartJqtWsl
)
$ErrorActionPreference = "Stop"

function Write-Section([string]$Text) {
    Write-Host ""
    Write-Host "== $Text =="
}

if (-not $SkipWinRm) {
    Write-Section "WinRM"
    Enable-PSRemoting -Force -SkipNetworkProfileCheck | Out-Null
    Set-Service -Name WinRM -StartupType Automatic
    Start-Service -Name WinRM
    Get-NetFirewallRule -DisplayName "Windows Remote Management (HTTP-In)" -ErrorAction SilentlyContinue |
        Enable-NetFirewallRule
    if (-not (Get-NetFirewallRule -DisplayName "Rust-Qt WinRM 5985" -ErrorAction SilentlyContinue)) {
        New-NetFirewallRule -DisplayName "Rust-Qt WinRM 5985" -Direction Inbound -Protocol TCP -LocalPort 5985 -Action Allow -Profile Any | Out-Null
    }
    Write-Host ("WinRM: {0}; TCP 5985 allowed." -f (Get-Service WinRM).Status)
}

Write-Section "FRP"
$frpTouched = $false
foreach ($svc in (Get-Service -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -match 'frp' -or $_.DisplayName -match 'frp|sakura' })) {
    if ($svc.Status -ne "Running") {
        try { Start-Service -Name $svc.Name -ErrorAction Stop } catch { Write-Host ("Start-Service {0} failed: {1}" -f $svc.Name, $_.Exception.Message) }
    }
    Write-Host ("Service {0}: {1}" -f $svc.Name, (Get-Service -Name $svc.Name).Status)
    $frpTouched = $true
}
foreach ($task in (Get-ScheduledTask -ErrorAction SilentlyContinue |
        Where-Object { $_.TaskName -match 'frp|sakura|jqt' })) {
    try { Start-ScheduledTask -TaskName $task.TaskName -TaskPath $task.TaskPath -ErrorAction Stop } catch { Write-Host ("Start-ScheduledTask {0} failed: {1}" -f $task.TaskName, $_.Exception.Message) }
    Write-Host ("Scheduled task started: {0}{1}" -f $task.TaskPath, $task.TaskName)
    $frpTouched = $true
}
if ($FrpcConfig) {
    if (-not (Test-Path -LiteralPath $FrpcConfig)) { throw "FrpcConfig not found: $FrpcConfig" }
    $candidates = @()
    $cmd = Get-Command frpc.exe -ErrorAction SilentlyContinue
    if ($cmd) { $candidates += $cmd.Source }
    $x86 = [Environment]::GetEnvironmentVariable("ProgramFiles(x86)")
    if ($x86) { $candidates += (Join-Path $x86 "frp\frpc.exe") }
    $candidates += @("C:\frp\frpc.exe", (Join-Path $env:USERPROFILE "frp\frpc.exe"))
    $frpc = $candidates | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
    if (-not $frpc) { throw "frpc.exe not found; start your FRP client manually or install frpc next to the config." }
    if (-not (Get-Process -Name frpc -ErrorAction SilentlyContinue)) {
        Start-Process -FilePath $frpc -ArgumentList @("-c", $FrpcConfig) -WindowStyle Hidden
        Write-Host ("Started: {0} -c {1}" -f $frpc, $FrpcConfig)
    } else {
        Write-Host "frpc is already running."
    }
    $frpTouched = $true
}
if (-not $frpTouched) {
    Write-Host "No FRP service/task found. Start your existing FRP client manually, or pass -FrpcConfig <path>."
}

if ($StartJqtWsl) {
    Write-Section "WSL JQt node (optional)"
    $distro = (& wsl.exe -l -q 2>$null | Select-Object -First 1)
    if ($distro) { $distro = $distro.Trim() }
    if (-not $distro) {
        Write-Host "No WSL distribution found."
    } else {
        Write-Host ("WSL distro: {0}" -f $distro)
        & wsl.exe -d $distro -- sudo systemctl start nginx sslh jqt-auth jqt-term-silent jqt-term-root
        $wslIp = (& wsl.exe -d $distro -- sh -lc "hostname -I | tr ' ' '\n' | grep -E '^[0-9]+\.' | head -n1")
        if ($wslIp) {
            $wslIp = $wslIp.Trim()
            netsh interface portproxy delete v4tov4 listenaddress=0.0.0.0 listenport=1104 2>$null | Out-Null
            netsh interface portproxy add v4tov4 listenaddress=0.0.0.0 listenport=1104 connectaddress=$wslIp connectport=1104 | Out-Null
            Write-Host ("WSL IP: {0}; portproxy 0.0.0.0:1104 -> {0}:1104 refreshed." -f $wslIp)
        } else {
            Write-Host "Could not read the WSL IP; portproxy was not changed."
        }
    }
}

Write-Section "Report"
Write-Host ("Hostname: {0}" -f $env:COMPUTERNAME)
Write-Host ("User: {0}" -f [Security.Principal.WindowsIdentity]::GetCurrent().Name)
Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue |
    Where-Object { $_.IPAddress -ne "127.0.0.1" -and $_.IPAddress -notlike "169.254.*" } |
    Sort-Object InterfaceAlias |
    Format-Table InterfaceAlias, IPAddress, PrefixLength -AutoSize | Out-String | Write-Host
Write-Host ("WinRM: {0}" -f (Get-Service WinRM -ErrorAction SilentlyContinue).Status)
$frpProcs = Get-Process -Name frpc, frps -ErrorAction SilentlyContinue | Select-Object -ExpandProperty ProcessName -Unique
Write-Host ("FRP processes: {0}" -f (($frpProcs -join ", ") -replace '^$', "(none)"))
Write-Host "Done. Send the Wi-Fi/Ethernet IPv4 address above (or use the restored FRP node)."
