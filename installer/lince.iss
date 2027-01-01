; Lince Explorer installer (Inno Setup 6.7+).
;
; Build:
;   iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss
;   iscc /DAppVersion=0.1.1 /DArch=arm64 /DExeDir=..\..\target\aarch64-pc-windows-msvc\release installer\lince.iss
; Output: dist\Lince-Explorer-Setup-<arch>.exe
;
; Installs for the current user by default (no administrator rights, like the portable zip); the
; first page lets the user choose "all users" instead. The Windows integration (context menu,
; Win+E, default folder handler) is the same one the app turns on in its settings, done by running
; `lince.exe --integrar ...`; the uninstaller undoes it with `lince.exe --desintegrar`.

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef Arch
  #define Arch "x64"
#endif
#ifndef ExeDir
  #define ExeDir "..\..\target\release"
#endif
#ifndef OutDir
  #define OutDir "..\dist"
#endif

#define AppName "Lince Explorer"
#define AppExe "lince.exe"
#define AppUrl "https://github.com/DemiLexor/Lince-Explorer"

[Setup]
AppId={{D317AF87-62F5-45D0-BDDC-A586573B4EDC}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=CloudBird Technologies
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
AppCopyright=© 2026 DemiLexor · CloudBird Technologies
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#AppName}
VersionInfoProductTextVersion={#AppVersion}
VersionInfoCompany=CloudBird Technologies
VersionInfoDescription={#AppName} Setup
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
#if Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif
MinVersion=10.0
OutputDir={#OutDir}
OutputBaseFilename=Lince-Explorer-Setup-{#Arch}
SetupIconFile=..\assets\lince.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
LicenseFile=..\LICENSE
WizardStyle=modern dynamic
WizardImageFile=wizard-100.png,wizard-150.png,wizard-200.png
WizardSmallImageFile=wizard-small-100.png,wizard-small-150.png,wizard-small-200.png
Compression=lzma2/ultra64
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
ShowLanguageDialog=auto
LanguageDetectionMethod=uilanguage
ChangesAssociations=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "nl"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "uk"; MessagesFile: "compiler:Languages\Ukrainian.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
Name: "ar"; MessagesFile: "compiler:Languages\Arabic.isl"

[CustomMessages]
Integration=Windows integration:
ContextMenu=Add "Open in Lince" to the right-click menu of folders and drives
WinE=Open Lince Explorer with Win+E
DefaultHandler=Open folders with Lince Explorer by default (double-click, "Open folder" in other apps)
AddToPath=Run Lince Explorer from Win+R by typing "lince"
DeleteData=Also delete your Lince Explorer settings, tags and search index?
es.Integration=Integración con Windows:
es.ContextMenu=Añadir «Abrir en Lince» al menú contextual de carpetas y unidades
es.WinE=Abrir Lince Explorer con Win+E
es.DefaultHandler=Abrir las carpetas con Lince Explorer por defecto (doble clic, «Abrir carpeta» en otras apps)
es.AddToPath=Abrir Lince Explorer desde Win+R escribiendo «lince»
es.DeleteData=¿Borrar también tus ajustes, etiquetas e índice de búsqueda de Lince Explorer?

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "contextmenu"; Description: "{cm:ContextMenu}"; GroupDescription: "{cm:Integration}"
Name: "wine"; Description: "{cm:WinE}"; GroupDescription: "{cm:Integration}"; Flags: unchecked
Name: "defaulthandler"; Description: "{cm:DefaultHandler}"; GroupDescription: "{cm:Integration}"; Flags: unchecked
Name: "apppath"; Description: "{cm:AddToPath}"; GroupDescription: "{cm:Integration}"

[Files]
Source: "{#ExeDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; AppUserModelID: "DemiLexor.LinceExplorer"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\{#AppExe}"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExe}"; Tasks: apppath; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\{#AppExe}"; ValueType: string; ValueName: "Path"; ValueData: "{app}"; Tasks: apppath
; Vaults (.lvault) open in Lince with a double click.
Root: HKA; Subkey: "Software\Classes\.lvault"; ValueType: string; ValueName: ""; ValueData: "LinceExplorer.Vault"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\LinceExplorer.Vault"; ValueType: string; ValueName: ""; ValueData: "Lince Explorer vault"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\LinceExplorer.Vault\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExe},0"
Root: HKA; Subkey: "Software\Classes\LinceExplorer.Vault\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""

[Run]
; The integration lives in the registry of the user who runs the installer, even when installing
; for all users, so it runs as that user.
Filename: "{app}\{#AppExe}"; Parameters: "--integrar menu"; Tasks: contextmenu; Flags: runasoriginaluser runhidden waituntilterminated
Filename: "{app}\{#AppExe}"; Parameters: "--integrar wine"; Tasks: wine; Flags: runasoriginaluser runhidden waituntilterminated
Filename: "{app}\{#AppExe}"; Parameters: "--integrar predeterminado"; Tasks: defaulthandler; Flags: runasoriginaluser runhidden waituntilterminated
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
; Close it (it keeps running hidden in the background) and undo the Windows integration.
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM {#AppExe}"; Flags: runhidden waituntilterminated; RunOnceId: "Close"
Filename: "{app}\{#AppExe}"; Parameters: "--desintegrar"; Flags: runhidden waituntilterminated; RunOnceId: "Unintegrate"

[Code]
// An older copy keeps running hidden in the background: close it so its exe can be replaced.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM {#AppExe}', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;

// Settings, tags and the search index stay unless the user asks to delete them.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usPostUninstall) and not UninstallSilent then
    if MsgBox(CustomMessage('DeleteData'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    begin
      DelTree(ExpandConstant('{userappdata}\Lince'), True, True, True);
      DelTree(ExpandConstant('{localappdata}\Lince'), True, True, True);
    end;
end;
