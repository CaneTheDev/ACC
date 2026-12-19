; Inno Setup 6 script for Account Timer (Install / Upgrade)
; Automatically detects existing installations and switches to Upgrade mode.
; Never modifies or deletes user data in %LocalAppData%\AccountTimer\accounts.db.

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#ifndef PublishDir
  #define PublishDir "..\bin\x64\Release\net8.0-windows10.0.26100.0\win-x64\publish"
#endif

#define AppName "Account Timer"
#define AppExeName "AccountTimer.exe"
#define AppId "{7E8F3A12-5B4C-4D9E-A1B2-C3D4E5F60718}"

[Setup]
AppId={{#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} v{#AppVersion}
DefaultDirName={localappdata}\Programs\AccountTimer
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=AccountTimer-Setup-{#AppVersion}
SetupIconFile=..\Assets\app.ico
UninstallDisplayIcon={app}\{#AppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
UsePreviousAppDir=yes
VersionInfoVersion={#AppVersion}.0

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#PublishDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
var
  IsUpgradeMode: Boolean;
  InstalledVersion: String;

function GetInstalledVersion(): String;
var
  RegKey: String;
  Ver: String;
begin
  Result := '';
  RegKey := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{{#AppId}}_is1';
  if RegQueryStringValue(HKCU, RegKey, 'DisplayVersion', Ver) then
    Result := Ver
  else if RegQueryStringValue(HKLM, RegKey, 'DisplayVersion', Ver) then
    Result := Ver;
end;

function InitializeSetup(): Boolean;
begin
  InstalledVersion := GetInstalledVersion();
  IsUpgradeMode := InstalledVersion <> '';
  Result := True;
end;

procedure InitializeWizard();
begin
  if IsUpgradeMode then
  begin
    WizardForm.Caption := 'Update {#AppName}';
    WizardForm.WelcomeLabel1.Caption := 'Update {#AppName} to v{#AppVersion}';
    WizardForm.WelcomeLabel2.Caption :=
      'An existing installation (v' + InstalledVersion + ') was detected.' + #13#10#13#10 +
      'This will update {#AppName} to v{#AppVersion}. Your existing lists, timers, and SQLite database will be preserved and upgraded automatically if needed.';
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if IsUpgradeMode and (CurPageID = wpReady) then
  begin
    WizardForm.NextButton.Caption := '&Update';
  end;
end;
