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
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
}
'@
# Before its window, the app has a very small one that nobody sees. And without a
# graphics card, a message opens in place of the app: it is small too.
function Test-Window($run) {
    $run.Refresh()
    $window = $run.MainWindowHandle
    if ($window -eq 0 -or -not [Look]::IsWindowVisible($window)) { return $false }
    $box = New-Object Look+Box
    $null = [Look]::GetWindowRect($window, [ref] $box)
    $script:wide = $box.Right - $box.Left
    $script:wide -ge 700
}

function Open-App {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $run = Start-Process $app -PassThru
    while (-not (Test-Window $run)) {
        if ($clock.Elapsed.TotalSeconds -gt 30) { throw "it shows no window of the app: $script:wide wide" }
        Start-Sleep -Milliseconds 2
    }
    $clock.Stop()
    [pscustomobject]@{ Run = $run; Time = $clock.Elapsed.TotalMilliseconds }
}

$all = foreach ($number in 1..$times) {
    $one = Open-App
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
