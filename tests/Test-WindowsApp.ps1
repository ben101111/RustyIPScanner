# Run only against your own approved Windows build in an isolated test environment.
# Starts the main window, checks its metadata and closes it. Sends no scan command.
param([Parameter(Mandatory=$true)][string]$Application)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows is required for this desktop test.' }
$file = Get-Item -LiteralPath $Application
$version = $file.VersionInfo.ProductVersion
if ($file.VersionInfo.ProductName -ne 'RustyIPScanner' -or [string]::IsNullOrWhiteSpace($version)) {
    throw 'Missing or unexpected file version metadata'
}
$app = Start-Process -FilePath $file.FullName -PassThru
try {
    if (!$app.WaitForInputIdle(15000)) { throw 'Window startup timed out' }
    $limit = [DateTime]::UtcNow.AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 150
        $app.Refresh()
        if ($app.HasExited) { throw 'Process exited during initialization' }
        if ($app.MainWindowHandle -ne [IntPtr]::Zero -and $app.MainWindowTitle.StartsWith('RustyIPScanner') -and $app.MainWindowTitle.Contains($version)) { break }
    } while ([DateTime]::UtcNow -lt $limit)
    if (!$app.Responding -or !$app.MainWindowTitle.Contains($version) -or !$app.MainWindowTitle.StartsWith('RustyIPScanner')) { throw 'Unexpected title or unresponsive window' }
    if (!$app.CloseMainWindow()) { throw 'Could not close the window' }
    if (!$app.WaitForExit(10000)) { throw 'Window did not close in time' }
    if ($app.ExitCode -ne 0) { throw "Unexpected exit code $($app.ExitCode)" }
    "PASS - RustyIPScanner $version started and closed normally"
} finally {
    if (!$app.HasExited) { $app.Kill() }
    $app.Dispose()
}
