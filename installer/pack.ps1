# Makes the ZIP and the installer of Windows, from the app that is already built.
$ErrorActionPreference = 'Stop'
$version = (cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json).packages |
    Where-Object name -eq 'yuragi' | Select-Object -ExpandProperty version
$out = 'build/installer'
$folder = "$out/Yuragi"
New-Item -ItemType Directory -Force "$folder/licenses" | Out-Null
Copy-Item target/release/yuragi.exe, installer/README.txt $folder
Copy-Item LICENSE "$folder/licenses/yuragi.txt"
Copy-Item installer/third_party_licenses.txt "$folder/licenses"
Copy-Item assets/fonts/outfit/OFL.txt "$folder/licenses/outfit.txt"
Copy-Item assets/fonts/patrick_hand/OFL.txt "$folder/licenses/patrick_hand.txt"
Compress-Archive -Force $folder "$out/Yuragi_${version}_Windows_Portable.zip"
Remove-Item -Recurse $folder

$inno = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $inno)) { choco install innosetup --no-progress -y | Out-Host }
& $inno "/DVersion=$version" installer/yuragi.iss
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Get-ChildItem $out | Format-Table Name, Length
