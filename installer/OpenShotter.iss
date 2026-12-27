#define AppName "OpenShotter"
#define AppVersion "0.1.4"
#define AppPublisher "OpenShotter contributors"
#define AppExeName "openshotter.exe"

[Setup]
AppId={{A1C94C22-31A4-4B82-9F62-0A9B2B4F1D03}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\OpenShotter
DefaultGroupName={#AppName}
UninstallDisplayIcon={app}\{#AppExeName}
SetupIconFile=..\assets\openshotter.ico
OutputDir=..\dist
OutputBaseFilename=OpenShotter-Setup-{#AppVersion}-Windows-x64
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64
PrivilegesRequired=admin
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
DisableProgramGroupPage=yes

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"
Name: "startup"; Description: "Start OpenShotter when I sign in to Windows"; GroupDescription: "Windows startup:"; Flags: unchecked

[Files]
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\x86_64-pc-windows-msvc\release\openshotter.exe"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
Type: files; Name: "{userstartup}\OpenShotter.lnk"; Tasks: not startup
Type: files; Name: "{autodesktop}\OpenShotter.lnk"; Tasks: not desktopicon

[Icons]
Name: "{group}\OpenShotter"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\OpenShotter"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon
Name: "{userstartup}\OpenShotter"; Filename: "{app}\{#AppExeName}"; Tasks: startup

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch OpenShotter"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
Type: files; Name: "{userstartup}\OpenShotter.lnk"
