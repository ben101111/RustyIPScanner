# Windows PowerShell, executed locally only on manual demand.
# The sole input is the selected numeric IPv4 address. No user-supplied code.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$ip = $env:RUSTYIPSCANNER_INVENTORY_IP
$session = $null
try {
    $target = [System.Net.Dns]::GetHostEntry([System.Net.IPAddress]::Parse($ip)).HostName.TrimEnd('.')
    if ($target.Length -gt 253 -or $target -match '^[0-9.]+$') { exit 21 }
    foreach ($label in $target.Split('.')) {
        if ($label -cnotmatch '^[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?$') { exit 21 }
    }
    $resolved = @([System.Net.Dns]::GetHostAddresses($target) | ForEach-Object { $_.ToString() } | Sort-Object -Unique)
    # Do not let the system choose between multiple IPv4 or IPv6 destinations.
    if ($resolved.Count -ne 1 -or $resolved[0] -ne $ip) { exit 21 }
} catch { exit 21 }
try {
    $session = New-CimSession -ComputerName $target -Authentication Kerberos -OperationTimeoutSec 6
    $ips = @(Get-NetIPAddress -CimSession $session -AddressFamily IPv4 | Select-Object -ExpandProperty IPAddress)
    if ($ips -notcontains $ip) { exit 22 }
    $tcp = @(Get-NetTCPConnection -CimSession $session -State Listen)
    $udp = @(Get-NetUDPEndpoint -CimSession $session)
    'RUSTYIPSCANNER1'
    foreach ($row in $tcp) {
        if ($row.LocalAddress -in @($ip,'0.0.0.0')) {
            'T|{0}|{1}|{2}' -f $row.LocalPort,$row.LocalAddress,$row.OwningProcess
        }
    }
    foreach ($row in $udp) {
        if ($row.LocalAddress -in @($ip,'0.0.0.0')) {
            'U|{0}|{1}|{2}' -f $row.LocalPort,$row.LocalAddress,$row.OwningProcess
        }
    }
    'OK'
} catch { exit 23 }
finally {
    if ($null -ne $session) { Remove-CimSession -CimSession $session -ErrorAction SilentlyContinue }
}
