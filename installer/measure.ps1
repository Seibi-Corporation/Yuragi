# Opens the app many times and says how long it takes to show its window, for the
# tables of the README. The window only appears with its first picture already drawn.
#   installer/measure.ps1 path/to/yuragi.exe
param([Parameter(Mandatory)] [string] $app, [int] $times = 15)
$ErrorActionPreference = 'Stop'
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Look {
    [StructLayout(LayoutKind.Sequential)] public struct Box { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Box box);
}
'@
function Open-App {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $run = Start-Process $app -PassThru
    while ($run.MainWindowHandle -eq 0) {
        if ($clock.Elapsed.TotalSeconds -gt 60) { throw 'it shows no window' }
        Start-Sleep -Milliseconds 2
        $run.Refresh()
    }
    $clock.Stop()
    [pscustomobject]@{ Run = $run; Time = $clock.Elapsed.TotalMilliseconds }
}

$all = foreach ($number in 1..$times) {
    $one = Open-App
    $box = New-Object Look+Box
    $null = [Look]::GetWindowRect($one.Run.MainWindowHandle, [ref] $box)
    $wide = $box.Right - $box.Left
    # Without a graphics card, a small message opens in place of the app.
    if ($wide -lt 700) { throw "it is not the window of the app: $wide wide" }
    Start-Sleep -Milliseconds 800
    Stop-Process $one.Run
    $one.Run.WaitForExit()
    $one.Time
}
$rest = $all | Select-Object -Skip 1 | Sort-Object
$usual = $rest[[math]::Floor($rest.Count / 2)]

$one = Open-App
Start-Sleep 20
$one.Run.Refresh()
$before = $one.Run.TotalProcessorTime.TotalMilliseconds
Start-Sleep 10
$one.Run.Refresh()
$busy = ($one.Run.TotalProcessorTime.TotalMilliseconds - $before) / 100
$memory = $one.Run.WorkingSet64 / 1MB
Stop-Process $one.Run

'| What | How much |'
'|---|---|'
'| Opens, the first time | {0:N0} ms |' -f $all[0]
'| Opens, the next times | {0:N0} ms |' -f $usual
'| The slowest of them | {0:N0} ms |' -f $rest[-1]
'| Memory | {0:N0} MB |' -f $memory
'| Processor while nothing moves | {0:N1} % |' -f $busy
'| The app on the disk | {0:N1} MB |' -f ((Get-Item $app).Length / 1MB)
(Get-CimInstance Win32_Processor | Select-Object -First 1).Name
(Get-CimInstance Win32_OperatingSystem).Caption
(Get-CimInstance Win32_VideoController).Name
