# Installs the app as a person would, looks at what there is, opens it, and takes
# it away.
$ErrorActionPreference = 'Stop'
function Assert($is_right, $words) { if (-not $is_right) { throw "wrong: $words" } else { "right: $words" } }

$setup = Get-Item build/installer/*_Instalador.exe
$place = Join-Path $env:TEMP 'yuragi_here'
$quiet = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER'
$run = Start-Process $setup ($quiet + "/DIR=$place" + '/TASKS=desktopicon') -Wait -PassThru
Assert ($run.ExitCode -eq 0) 'it installs'

$app = Join-Path $place 'yuragi.exe'
Assert (Test-Path $app) 'the app is there'
Assert (Test-Path "$place/licenses/third_party_licenses.txt") 'the licenses are there'
Assert (Test-Path "$([Environment]::GetFolderPath('Desktop'))/Yuragi.lnk") 'it has an icon on the desktop'
$classes = 'HKCU:\Software\Classes'
Assert ((Get-ItemProperty "$classes\.yuragi").'(default)' -eq 'Yuragi.Diagram') 'the diagrams are of the app'
$opens = (Get-ItemProperty "$classes\Yuragi.Diagram\shell\open\command").'(default)'
Assert ($opens -eq "`"$app`" `"%1`"") 'a double click opens them'
Assert ((Get-Item $app).VersionInfo.ProductName -eq 'Yuragi') 'the app says its name'

# The computer of the CI may have no graphics card: then the app says so in a
# message, and waits. What it cannot do is to be gone.
$open = Start-Process $app -PassThru
Start-Sleep 12
Assert (-not $open.HasExited) 'it opens and stays'
"its window: '$($open.MainWindowTitle)'"
$errors = Get-ChildItem $env:LOCALAPPDATA/yuragi -Recurse -Filter errors.txt -ErrorAction SilentlyContinue
if ($errors) { Get-Content $errors.FullName; throw 'wrong: it wrote an error' }
Stop-Process $open

# As the app does when it updates itself: it is put over the other one, and opens.
# It waits only for the installer: with -Wait it would also wait for the app.
$again = Start-Process $setup '/silent', '/norestart', '/closeapplications', '/opens' -PassThru
$null = $again.Handle
Assert ($again.WaitForExit(120000)) 'the update ends'
Assert ($again.ExitCode -eq 0) 'it is updated over the other one'
Start-Sleep 5
$opened = Get-Process yuragi -ErrorAction SilentlyContinue
Assert ($opened -and $opened.Path -eq $app) 'and it opens again, from the same place'
Stop-Process $opened
Start-Sleep 2

$leave = Start-Process (Get-Item "$place/unins000.exe") $quiet[0..2] -Wait -PassThru
Assert ($leave.ExitCode -eq 0) 'it can be taken away'
Start-Sleep 3
Assert (-not (Test-Path $app)) 'nothing of it is left'
Assert (-not (Test-Path "$classes\Yuragi.Diagram")) 'and the diagrams are nobody''s'
