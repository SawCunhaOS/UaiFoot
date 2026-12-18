; Instalador Windows do jogo (Inno Setup 6), gerado pelo workflow release.
; O workflow passa /DAppVersion=X.Y.Z e /DSourceDir=<pasta com uaifoot.exe, data-builder.exe e assets\>.
#ifndef AppVersion
  #error Passe /DAppVersion=X.Y.Z
#endif
#ifndef SourceDir
  #error Passe /DSourceDir=<pasta do pacote>
#endif

[Setup]
; AppId fixo: é ele que faz uma versão nova atualizar a instalada
AppId={{6F1D6A0E-3B7C-4E7A-9C51-0A9D2B1F7C44}
AppName=UaiFoot
AppVersion={#AppVersion}
AppPublisher=SawCunhaOS
AppPublisherURL=https://github.com/SawCunhaOS/UaiFoot
DefaultDirName={autopf}\UaiFoot
DefaultGroupName=UaiFoot
; o icone do jogo (fase 6): no instalador, nos atalhos e na lista de programas
SetupIconFile=uaifoot.ico
UninstallDisplayIcon={app}\uaifoot.ico
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; instala só para o usuário, sem UAC; o usuário pode escolher instalar para todos
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\uaifoot.exe"; DestDir: "{app}"; Flags: ignoreversion
; o importador do Brasfoot, que o jogo procura ao lado do executável
Source: "{#SourceDir}\data-builder.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "uaifoot.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\UaiFoot"; Filename: "{app}\uaifoot.exe"; IconFilename: "{app}\uaifoot.ico"
Name: "{group}\{cm:UninstallProgram,UaiFoot}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\UaiFoot"; Filename: "{app}\uaifoot.exe"; IconFilename: "{app}\uaifoot.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\uaifoot.exe"; Description: "{cm:LaunchProgram,UaiFoot}"; Flags: nowait postinstall skipifsilent
