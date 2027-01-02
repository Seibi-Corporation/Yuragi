# Leaves the files of a release with the names that the app looks for, and what it
# reads to know that there is a new one.
param([Parameter(Mandatory)] [string] $version)
$ErrorActionPreference = 'Stop'
$out = 'build/release'
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "build/installer/Yuragi_${version}_Windows_Installer.exe" "$out/yuragi_installer.exe"
# The version 1.1.0 looks for the new one with this name. Without it, it could not
# update itself. It can go when nobody has that version.
Copy-Item "$out/yuragi_installer.exe" "$out/yuragi_instalador.exe"
Copy-Item "build/installer/Yuragi_${version}_Windows_Portable.zip" "$out/yuragi_portable.zip"
$sha256 = (Get-FileHash "$out/yuragi_installer.exe" -Algorithm SHA256).Hash.ToLower()
[ordered]@{ version = $version; sha256 = $sha256 } | ConvertTo-Json | Set-Content "$out/news.json" -Encoding utf8NoBOM
Get-Content "$out/news.json"
