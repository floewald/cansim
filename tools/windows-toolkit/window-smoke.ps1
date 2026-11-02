param([Parameter(Mandatory=$true)][string]$Folder)
$ErrorActionPreference = 'Stop'
# Own only the child we launch. Window presence is startup evidence, not a
# native interaction walkthrough, WebView rendering assertion or hardware test.
$binary = Join-Path (Resolve-Path $Folder) 'Cansim.exe'
$child = Start-Process -FilePath $binary -PassThru
try {
    $deadline = [DateTime]::UtcNow.AddSeconds(25)
    do {
        Start-Sleep -Milliseconds 500
        $child.Refresh()
        if ($child.HasExited) { throw "Cansim exited before showing a window: $($child.ExitCode)" }
    } until ($child.MainWindowHandle -ne 0 -or [DateTime]::UtcNow -gt $deadline)
    if ($child.MainWindowHandle -eq 0) { throw 'No native window appeared in 25 seconds.' }
    if ($child.MainWindowTitle -ne 'Cansim workbench') { throw 'Unexpected desktop entry/title.' }
    Write-Output 'Windows native window opened. No hardware or interaction acceptance implied.'
    $null = $child.CloseMainWindow()
    if (-not $child.WaitForExit(10000)) { throw 'Owned desktop did not close within 10 seconds.' }
} finally {
    $child.Refresh()
    if (-not $child.HasExited) { $child.Kill(); $child.WaitForExit() }
    $child.Dispose()
}
