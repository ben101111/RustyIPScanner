# Tests the parser and the inventory filtering without a TCP connection or real DNS lookup.
$ErrorActionPreference = 'Stop'
$source = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '../src/inventory.ps1'))
$parseErrors = $null
$tokens = $null
$null = [System.Management.Automation.Language.Parser]::ParseInput($source, [ref]$tokens, [ref]$parseErrors)
if ($parseErrors.Count -gt 0) { throw $parseErrors[0] }

class FakeDNS {
    static [object] GetHostEntry([System.Net.IPAddress]$addr) {
        return [pscustomobject]@{HostName='pc.example.invalid.'}
    }
    static [System.Net.IPAddress[]] GetHostAddresses([string]$name) {
        return @([System.Net.IPAddress]::Parse('192.168.10.2'))
    }
}
function New-CimSession {
    param($ComputerName, $Authentication, $OperationTimeoutSec)
    if ($Authentication -ne 'Kerberos' -or $ComputerName -ne 'pc.example.invalid') { throw 'Incorrect session' }
    $script:started = $true
    'fake-session'
}
function Get-NetIPAddress { param($CimSession,$AddressFamily) [pscustomobject]@{IPAddress='192.168.10.2'} }
function Get-NetTCPConnection {
    param($CimSession,$State)
    if ($CimSession -ne 'fake-session' -or $State -ne 'Listen') { throw 'Only listeners expected' }
    [pscustomobject]@{LocalAddress='0.0.0.0';LocalPort=8080;OwningProcess=888}
    [pscustomobject]@{LocalAddress='192.168.10.2';LocalPort=443;OwningProcess=4}
    [pscustomobject]@{LocalAddress='127.0.0.1';LocalPort=9999;OwningProcess=15}
    [pscustomobject]@{LocalAddress='10.1.1.2';LocalPort=990;OwningProcess=7}
    [pscustomobject]@{LocalAddress='::';LocalPort=555;OwningProcess=5}
}
function Get-NetUDPEndpoint {
    param($CimSession)
    [pscustomobject]@{LocalAddress='0.0.0.0';LocalPort=53;OwningProcess=444}
}
function Remove-CimSession { param($CimSession,$ErrorAction) $script:closed = ($CimSession -eq 'fake-session') }
$script:closed = $false
$script:started = $false
$env:RUSTYIPSCANNER_INVENTORY_IP = '192.168.10.2'
$query = $source.Replace('[System.Net.Dns]','[FakeDNS]')
if ($query.Contains('[System.Net.Dns]') -or !$query.Contains('[FakeDNS]')) { throw 'Missing simulation' }
$data = @(& ([scriptblock]::Create($query)))
if (($data -join ';') -ne 'RUSTYIPSCANNER1;T|8080|0.0.0.0|888;T|443|192.168.10.2|4;U|53|0.0.0.0|444;OK') { throw "Unexpected output $data" }
if (!$script:closed) { throw 'Session not closed' }
# Throw in place of exit so a rejected request cannot end the test host.
class AmbiguousDNS {
    static [object] GetHostEntry([System.Net.IPAddress]$addr) {
        return [pscustomobject]@{HostName='pc.example.invalid.'}
    }
    static [System.Net.IPAddress[]] GetHostAddresses([string]$name) {
        return @([System.Net.IPAddress]::Parse('192.168.10.2'), [System.Net.IPAddress]::IPv6Loopback)
    }
}
foreach ($invalid in @($query.Replace('[FakeDNS]','[AmbiguousDNS]'),$query.Replace('.HostName.TrimEnd(''.'')','.HostName.Replace(''pc'',''pc..bad'').TrimEnd(''.'')'))) {
    $script:started=$false
    $rejected=$false
    try { & ([scriptblock]::Create(($invalid -replace 'exit 21', "throw 'refused'"))) }
    catch { $rejected = $_.Exception.Message -eq 'refused' }
    if ($script:started -or !$rejected) { throw 'Unexpected CIM session for an ambiguous or malformed name' }
}
'PASS - PowerShell syntax, simulated DNS, ambiguous and malformed name rejection, CIM, filtering and cleanup'
