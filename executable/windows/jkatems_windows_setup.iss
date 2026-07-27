; Inno Setup script for Jkatems on Windows.
; Build with:
;   ISCC.exe executable\windows\jkatems_windows_setup.iss
;
; Expected layout before running ISCC:
;   executable\windows\jkatems.exe
;   manuel.md
;   documentation.md
;   LICENSE.md

#define MyAppName "Jkatems"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "Jkatems"
#define MyAppExeName "jkatems.exe"

[Setup]
AppId={{A4E5A8D4-2E6F-4D3E-9C19-5A2C0B7E1F44}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\Jkatems
DefaultGroupName=Jkatems
DisableProgramGroupPage=yes
OutputDir=.
OutputBaseFilename=jkatems-windows-{#MyAppVersion}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
ChangesEnvironment=yes
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Ajouter Jkatems au PATH Windows"; GroupDescription: "Integration systeme:"; Flags: checkedonce

[Files]
Source: "jkatems.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\manuel.md"; DestDir: "{app}\docs"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\..\documentation.md"; DestDir: "{app}\docs"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\..\LICENSE.md"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{group}\Invite Jkatems"; Filename: "{cmd}"; Parameters: "/K ""{app}\{#MyAppExeName} --help"""; WorkingDir: "{app}"
Name: "{group}\Documentation"; Filename: "{app}\docs\manuel.md"; Check: FileExists(ExpandConstant('{app}\docs\manuel.md'))
Name: "{group}\Desinstaller Jkatems"; Filename: "{uninstallexe}"

[Run]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--help"; Description: "Verifier l'installation de Jkatems"; Flags: nowait postinstall skipifsilent

[Code]
const
  EnvironmentKey = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  PathValueName = 'Path';

function NormalizePath(Value: string): string;
begin
  Result := RemoveBackslashUnlessRoot(ExpandConstant(Value));
end;

function PathContains(ExistingPath: string; Directory: string): Boolean;
var
  Index: Integer;
  Item: string;
  NormalizedDirectory: string;
begin
  Result := False;
  NormalizedDirectory := Lowercase(NormalizePath(Directory));

  while ExistingPath <> '' do
  begin
    Index := Pos(';', ExistingPath);
    if Index > 0 then
    begin
      Item := Copy(ExistingPath, 1, Index - 1);
      Delete(ExistingPath, 1, Index);
    end
    else
    begin
      Item := ExistingPath;
      ExistingPath := '';
    end;

    if Lowercase(NormalizePath(Item)) = NormalizedDirectory then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

procedure AddDirectoryToPath(Directory: string);
var
  CurrentPath: string;
  NewPath: string;
begin
  if not RegQueryStringValue(HKLM, EnvironmentKey, PathValueName, CurrentPath) then
    CurrentPath := '';

  if PathContains(CurrentPath, Directory) then
    Exit;

  if CurrentPath = '' then
    NewPath := Directory
  else if Copy(CurrentPath, Length(CurrentPath), 1) = ';' then
    NewPath := CurrentPath + Directory
  else
    NewPath := CurrentPath + ';' + Directory;

  RegWriteExpandStringValue(HKLM, EnvironmentKey, PathValueName, NewPath);
end;

function RemoveDirectoryFromPath(CurrentPath: string; Directory: string): string;
var
  Index: Integer;
  Item: string;
  NormalizedDirectory: string;
begin
  Result := '';
  NormalizedDirectory := Lowercase(NormalizePath(Directory));

  while CurrentPath <> '' do
  begin
    Index := Pos(';', CurrentPath);
    if Index > 0 then
    begin
      Item := Copy(CurrentPath, 1, Index - 1);
      Delete(CurrentPath, 1, Index);
    end
    else
    begin
      Item := CurrentPath;
      CurrentPath := '';
    end;

    if (Item <> '') and (Lowercase(NormalizePath(Item)) <> NormalizedDirectory) then
    begin
      if Result = '' then
        Result := Item
      else
        Result := Result + ';' + Item;
    end;
  end;
end;

procedure RemoveDirectoryFromSystemPath(Directory: string);
var
  CurrentPath: string;
  NewPath: string;
begin
  if not RegQueryStringValue(HKLM, EnvironmentKey, PathValueName, CurrentPath) then
    Exit;

  NewPath := RemoveDirectoryFromPath(CurrentPath, Directory);
  if NewPath <> CurrentPath then
    RegWriteExpandStringValue(HKLM, EnvironmentKey, PathValueName, NewPath);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
  begin
    AddDirectoryToPath(ExpandConstant('{app}'));
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveDirectoryFromSystemPath(ExpandConstant('{app}'));
  end;
end;
