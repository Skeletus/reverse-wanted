#define Title "Need for Speed Most Wanted Remake"
[Setup]
AppId=Rockport.Private.Player
AppName={#Title}
AppVersion={#GameVersion}
VersionInfoVersion={#GameVersion}.0
DefaultDirName={localappdata}\Programs\Rockport
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DisableDirPage=no
DisableWelcomePage=no
WizardStyle=modern
WizardImageFile={#Out}\road.bmp
OutputDir={#Out}
OutputBaseFilename=Setup
Compression=zip/1
SolidCompression=no
UninstallDisplayIcon={app}\rockport-game.exe
[Messages]
WelcomeLabel1=ROCKPORT  /  {#GameVersion}
WelcomeLabel2=Install {#Title} on this PC.%n%nPrivate test build. Do not redistribute.%n%nYour driver profiles and settings stay in your Windows account across upgrades.
[Tasks]
Name: desktop; Description: "Create a desktop shortcut"
[Files]
Source: "{#Player}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion
Source: "{#CRT}"; DestDir: "{app}"
[Icons]
Name: "{userprograms}\{#Title}"; Filename: "{app}\rockport-game.exe"
Name: "{userdesktop}\{#Title}"; Filename: "{app}\rockport-game.exe"; Tasks: desktop
[Run]
Filename: "{app}\rockport-game.exe"; Description: "Launch Game"; Flags: postinstall nowait skipifsilent
[Code]
var Started: Cardinal;
    ETA: TNewStaticText;
function Tick: Cardinal;
  external 'GetTickCount@kernel32.dll stdcall';
procedure InitializeWizard;
begin
  ETA := TNewStaticText.Create(WizardForm);
  ETA.Parent := WizardForm.ProgressGauge.Parent;
  ETA.Top := WizardForm.ProgressGauge.Top + WizardForm.ProgressGauge.Height + ScaleY(12);
  ETA.Left := WizardForm.ProgressGauge.Left;
  ETA.Caption := 'Estimating time remaining...';
end;
procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var Seconds: Integer;
begin
  if Started = 0 then Started := Tick;
  if (CurProgress > 0) and (Tick > Started + 1000) then begin
    Seconds := Round((Tick - Started) / 1000 * (MaxProgress - CurProgress) / CurProgress);
    ETA.Caption := Format('About %d min %d sec remaining', [Seconds div 60, Seconds mod 60]);
  end;
end;
procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if (Step = usPostUninstall) and not UninstallSilent then
    if MsgBox('Delete all Rockport saves and settings for this Windows account? Choose No to keep them.', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      if not DelTree(ExpandConstant('{localappdata}\Rockport\profiles'), True, True, True) then
        MsgBox('Some profile files could not be removed.', mbError, MB_OK);
end;
