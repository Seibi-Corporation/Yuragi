; The installer of Windows. The CI makes it with Inno Setup:
; iscc /DVersion=1.0.0 installer\yuragi.iss

#ifndef Version
  #error Say the version: /DVersion=1.0.0
#endif
#define Name "Yuragi"
#define Program "yuragi.exe"

[Setup]
; The same one always: a new version takes the place of the one before.
AppId={{388BA6DF-506C-4048-842C-CB2F3EA8FD34}
AppName={#Name}
AppVersion={#Version}
AppVerName={#Name} {#Version}
AppPublisher=Seibi Corporation
AppPublisherURL=https://github.com/Seibi-Corporation/Yuragi
AppSupportURL=https://github.com/Seibi-Corporation/Yuragi/issues
VersionInfoVersion={#Version}
; Only for who installs it, so nobody has to ask for permission.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DefaultDirName={autopf}\{#Name}
DisableProgramGroupPage=yes
DisableWelcomePage=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes
CloseApplications=yes
SourceDir=..
OutputDir=build\installer
OutputBaseFilename=Yuragi_{#Version}_Windows_Instalador
SetupIconFile=assets\launcher\yuragi.ico
UninstallDisplayIcon={app}\{#Program}
LicenseFile=LICENSE
WizardStyle=modern
WizardSmallImageFile=assets\launcher\icon.png
Compression=lzma2/ultra64
SolidCompression=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "ca"; MessagesFile: "compiler:Languages\Catalan.isl"
Name: "nl"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"

[CustomMessages]
en.Diagram=Yuragi diagram
es.Diagram=Diagrama de Yuragi
pt.Diagram=Diagrama do Yuragi
fr.Diagram=Diagramme Yuragi
it.Diagram=Diagramma di Yuragi
de.Diagram=Yuragi-Diagramm
ca.Diagram=Diagrama del Yuragi
nl.Diagram=Yuragi-diagram
pl.Diagram=Diagram Yuragi
ru.Diagram=Диаграмма Yuragi
tr.Diagram=Yuragi diyagramı
ja.Diagram=Yuragi の図
ko.Diagram=Yuragi 다이어그램

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "target\release\{#Program}"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}\licenses"; DestName: "yuragi.txt"; Flags: ignoreversion
Source: "installer\third_party_licenses.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "assets\fonts\outfit\OFL.txt"; DestDir: "{app}\licenses"; DestName: "outfit.txt"; Flags: ignoreversion
Source: "assets\fonts\patrick_hand\OFL.txt"; DestDir: "{app}\licenses"; DestName: "patrick_hand.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Name}"; Filename: "{app}\{#Program}"
Name: "{autodesktop}\{#Name}"; Filename: "{app}\{#Program}"; Tasks: desktopicon

[Registry]
; A double click on a diagram opens it.
Root: HKA; Subkey: "Software\Classes\.yuragi"; ValueType: string; ValueData: "Yuragi.Diagram"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.yuragi\OpenWithProgids"; ValueType: string; ValueName: "Yuragi.Diagram"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Yuragi.Diagram"; ValueType: string; ValueData: "{cm:Diagram}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Yuragi.Diagram\DefaultIcon"; ValueType: string; ValueData: "{app}\{#Program},0"
Root: HKA; Subkey: "Software\Classes\Yuragi.Diagram\shell\open\command"; ValueType: string; ValueData: """{app}\{#Program}"" ""%1"""

[Run]
Filename: "{app}\{#Program}"; Description: "{cm:LaunchProgram,{#Name}}"; Flags: nowait postinstall skipifsilent
; When the app updates itself, nobody looks at the last page: it opens alone.
Filename: "{app}\{#Program}"; Flags: nowait; Check: Opens

[Code]
function Opens: Boolean;
begin
  Result := Pos('/OPENS', Uppercase(GetCmdTail)) > 0;
end;
