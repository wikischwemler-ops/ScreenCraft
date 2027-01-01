; ScreenCraft – Installer (Inno Setup 6)
; Per-user installation without administrator rights.
; Build: tools\build_installer.ps1

#ifndef AppVersion
  #define AppVersion "0.2.2"
#endif
#define AppName "ScreenCraft"
; FrameCount and StepEnds, written by tools/make_howto_frames.py
#include "howto\frames.iss"
#define AppExe "ScreenCraft.exe"

[Setup]
AppId={{6F2B7C1E-4E3A-4B8F-9D2C-5A7E31C0B8D4}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=ScreenCraft contributors
AppPublisherURL=https://github.com/wikischwemler-ops/ScreenCraft
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
; Every option starts checked, also on updates (no "don't create a Start Menu folder" box)
UsePreviousTasks=no
; Show every wizard page, also when updating an existing installation
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=no
DisableReadyPage=no
DisableFinishedPage=no
AlwaysShowDirOnReadyPage=yes
AlwaysShowGroupOnReadyPage=yes
ShowLanguageDialog=yes
UsePreviousAppDir=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\target\installer
OutputBaseFilename=ScreenCraft-Setup-{#AppVersion}
SetupIconFile=..\target\installer\screencraft.ico
UninstallDisplayIcon={app}\screencraft.ico
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=110
WizardImageFile=wizard-large-100.bmp,wizard-large-200.bmp
WizardSmallImageFile=wizard-small-100.bmp,wizard-small-200.bmp
WizardImageStretch=no
; A running ScreenCraft is closed automatically right before files are copied (PrepareToInstall)
CloseApplications=no
LicenseFile=..\LICENSE

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"

[Messages]
en.WelcomeLabel2=This will install [name/ver] on your computer.%n%nScreenCraft runs in the background: press the PrintScreen key, frame what you need and it is saved.%n%nIt is recommended that you close other applications before continuing.
de.WelcomeLabel2=Dieser Assistent installiert [name/ver] auf Ihrem Computer.%n%nScreenCraft läuft im Hintergrund: Druck-Taste drücken, Bereich einrahmen, fertig.%n%nSchließen Sie am besten alle anderen Anwendungen, bevor Sie fortfahren.
en.FinishedLabel=Setup has finished installing [name] on your computer.%n%nPress the PrintScreen key at any time to take a capture. The ScreenCraft icon is in the notification area of the taskbar.
de.FinishedLabel=[name] wurde auf Ihrem Computer installiert.%n%nDrücken Sie jederzeit die Druck-Taste für eine Aufnahme. Das ScreenCraft-Symbol finden Sie im Infobereich der Taskleiste.

[Tasks]
Name: "autostart"; Description: "Start ScreenCraft with Windows (runs in the background, tray icon)"; GroupDescription: "Options:"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[CustomMessages]
en.HowTitle=How ScreenCraft works
en.HowSub=Five steps - ScreenCraft stays in the background until you need it.
de.HowTitle=So funktioniert ScreenCraft
de.HowSub=Fünf Schritte - ScreenCraft bleibt im Hintergrund, bis Sie es brauchen.

[Files]
; Animation frames for the "How ScreenCraft works" page (only used during setup)
Source: "howto\frame-*.bmp"; Flags: dontcopy
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\installer\screencraft.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "wikihub.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD-PARTY-LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; Parameters: "--show"; IconFilename: "{app}\screencraft.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Parameters: "--show"; IconFilename: "{app}\screencraft.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#AppName}"; ValueData: """{app}\{#AppExe}"" --hidden"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#AppExe}"; Parameters: "--show"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Icons in the colour of the theme, written by the program for its shortcuts
Type: files; Name: "{app}\icon-*.ico"

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM {#AppExe}"; Flags: runhidden; RunOnceId: "StopScreenCraft"

[Code]
const
  FrameCount = {#FrameCount};
  StepEnds = ',{#StepEnds},';
  FrameMs = 90;        { calm, even motion }
  HoldTicks = 28;      { last frame of every step stays ~2.5 s so the caption can be read }

var
  HowPage: TWizardPage;
  HowImage: TBitmapImage;
  Frame: Integer;
  Hold: Integer;
  TimerId: LongWord;

const
  GWL_EXSTYLE = -20;
  WS_EX_COMPOSITED = $02000000;

function GetWindowLong(hWnd: HWND; nIndex: Integer): LongInt;
  external 'GetWindowLongW@user32.dll stdcall';
function SetWindowLong(hWnd: HWND; nIndex: Integer; dwNewLong: LongInt): LongInt;
  external 'SetWindowLongW@user32.dll stdcall';
function SetTimer(hWnd, nIDEvent, uElapse, lpTimerFunc: LongWord): LongWord;
  external 'SetTimer@user32.dll stdcall';
function KillTimer(hWnd, nIDEvent: LongWord): BOOL;
  external 'KillTimer@user32.dll stdcall';

function FrameFile(N: Integer): String;
begin
  Result := Format('frame-%.3d.bmp', [N]);
end;

procedure ShowFrame;
begin
  HowImage.Bitmap.LoadFromFile(ExpandConstant('{tmp}\') + FrameFile(Frame));
end;

function IsStepEnd(N: Integer): Boolean;
begin
  Result := Pos(',' + IntToStr(N) + ',', StepEnds) > 0;
end;

procedure OnTick(Wnd, Msg, IdEvent, Time: LongWord);
begin
  if IsStepEnd(Frame) and (Hold < HoldTicks) then
  begin
    Hold := Hold + 1;
    Exit;
  end;
  Hold := 0;
  Frame := (Frame + 1) mod FrameCount;
  ShowFrame;
end;

procedure StopAnimation;
begin
  if TimerId <> 0 then
  begin
    KillTimer(0, TimerId);
    TimerId := 0;
  end;
end;

procedure InitializeWizard;
var
  I, W, H: Integer;
begin
  for I := 0 to FrameCount - 1 do
    ExtractTemporaryFile(FrameFile(I));
  HowPage := CreateCustomPage(wpWelcome, CustomMessage('HowTitle'), CustomMessage('HowSub'));
  { paint off-screen first: swapping frames must not flicker }
  SetWindowLong(HowPage.Surface.Handle, GWL_EXSTYLE,
    GetWindowLong(HowPage.Surface.Handle, GWL_EXSTYLE) or WS_EX_COMPOSITED);
  HowImage := TBitmapImage.Create(HowPage);
  HowImage.Parent := HowPage.Surface;
  { keep the 480 x 250 aspect ratio and fit the page }
  W := HowPage.SurfaceWidth;
  H := W * 250 div 480;
  if H > HowPage.SurfaceHeight then
  begin
    H := HowPage.SurfaceHeight;
    W := H * 480 div 250;
  end;
  HowImage.SetBounds((HowPage.SurfaceWidth - W) div 2, 0, W, H);
  HowImage.Stretch := True;
  Frame := 0;
  ShowFrame;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = HowPage.ID then
  begin
    Frame := 0;
    Hold := 0;
    ShowFrame;
    if TimerId = 0 then
      TimerId := SetTimer(0, 0, FrameMs, CreateCallback(@OnTick));
  end
  else
    StopAnimation;
end;

{ Closes a running ScreenCraft (tray app without a window) so the files can be replaced. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  if CheckForMutexes('Local\ScreenCraft.Mutex') then
  begin
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM {#AppExe}', '', SW_HIDE,
      ewWaitUntilTerminated, Code);
    Sleep(500);
  end;
end;

procedure DeinitializeSetup;
begin
  StopAnimation;
end;
