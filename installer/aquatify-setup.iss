#define MyAppName "Aquatify Studio"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "Mikaeel2114"
#define MyAppExeName "aquatify-app.exe"

[Setup]
AppId={{8D4F6E2A-41C9-4C7A-9B72-77A1C5E9F101}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Aquatify
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Aquatify-Setup-{#MyAppVersion}
SetupIconFile=..\crates\aquatify-app\icons\icon.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "autostart"; Description: "Start Aquatify Watcher with Windows (auto-opens when Spotify launches)"; GroupDescription: "Windows Integration"

[Files]
Source: "..\target\release\aquatify-app.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\aquatify.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\bundled\Themes\*"; DestDir: "{userappdata}\aquatify\Themes"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\bundled\Extensions\*"; DestDir: "{userappdata}\aquatify\Extensions"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "AquatifyWatcher"; ValueData: """{app}\{#MyAppExeName}"" --minimized"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
