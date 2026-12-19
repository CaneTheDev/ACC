; Inno Setup script for New Account Timeout (Rust + Slint)
; Single native executable with bundled SQLite engine.
; Uses its own database: %LocalAppData%\AccountTimer\rust-accounts.db

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#define AppName "Account Timer (Rust)"
#define AppExeName "account-timer.exe"
#define AppId "{9B2C4D6E-1F3A-4B5C-8D7E-0F1A2B3C4D5E}"

[Setup]
AppId={{#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} v{#AppVersion}
DefaultDirName={localappdata}\Programs\AccountTimerRust
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=AccountTimer-Rust-Setup-{#AppVersion}
SetupIconFile=..\assets\app.ico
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
Source: "..\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion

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
      'This will update {#AppName} to v{#AppVersion}. Your existing lists, timers, and rust-accounts.db database will be preserved and upgraded automatically if needed.';
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if IsUpgradeMode and (CurPageID = wpReady) then
  begin
    WizardForm.NextButton.Caption := '&Update';
  end;
end;
