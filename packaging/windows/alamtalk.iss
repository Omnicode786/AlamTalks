#ifndef Version
#define Version "0.0.01"
#endif
#ifndef PackageVersion
#define PackageVersion "0.0.1"
#endif
[Setup]
AppId={{B92542B5-900A-49E0-BD41-1FC0AC1E3711}
AppName=Alam Talk
AppVersion={#Version}
VersionInfoVersion={#PackageVersion}
AppVerName=Alam Talk {#Version}
AppPublisher=Muzammil Alam
AppPublisherURL=https://github.com/Omnicode786/alam-ki-chats
DefaultDirName={localappdata}\Programs\AlamTalk
DefaultGroupName=Alam Talk
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\..\dist
OutputBaseFilename=AlamTalk-Setup-x64
SetupIconFile=AlamTalk.ico
UninstallDisplayIcon={app}\AlamTalk.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
LicenseFile=..\..\LICENSE
[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked
[Files]
Source: "..\..\target\release\alamtalk.exe"; DestDir: "{app}"; DestName: "AlamTalk.exe"; Flags: ignoreversion
Source: "..\..\dist\runtime\*.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"
Source: "..\..\THIRD-PARTY-NOTICES.md"; DestDir: "{app}"
Source: "..\..\README.md"; DestDir: "{app}"
Source: "..\..\dist\build-info.json"; DestDir: "{app}"
Source: "alamtalk-installer.txt"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\Alam Talk"; Filename: "{app}\AlamTalk.exe"; AppUserModelID: "com.alamtalk.desktop"
Name: "{autodesktop}\Alam Talk"; Filename: "{app}\AlamTalk.exe"; Tasks: desktopicon; AppUserModelID: "com.alamtalk.desktop"
[Run]
Filename: "{app}\AlamTalk.exe"; Description: "Launch Alam Talk"; Flags: nowait postinstall skipifsilent
