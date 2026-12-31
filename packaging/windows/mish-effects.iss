; SPDX-License-Identifier: GPL-3.0-only
; The Windows installer, compiled by `cargo xtask package` with Inno Setup 6
; (docs/PACKAGING.md), which defines Version, Numbers (the version without what says that it
; is a trial one), Stage (the files to install), Out, Name and Icon.

#define App "MISH Effects"
#define Project "MISHEffects.Project"
#define Group "SANYECHKA DEVELOPMENT"

[Setup]
; Ties updates and removal to what is installed. Never change it.
AppId={{6F0B7C1E-52D4-4B0F-9D0A-3E1C8A7B5D26}
AppName={#App}
AppVersion={#Version}
AppVerName={#App} {#Version}
AppPublisher={#Group}
AppPublisherURL=https://github.com/SANYECHKA-DEVELOPMENT/mish-effects
AppSupportURL=https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues
; Windows takes numbers only here.
VersionInfoVersion={#Numbers}
; For this person without an administrator, or for everyone if they ask for it.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog commandline
DefaultDirName={autopf}\{#App}
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
ChangesAssociations=yes
WizardStyle=modern
SetupIconFile={#Icon}
UninstallDisplayIcon={app}\mish.exe
UninstallDisplayName={#App}
Compression=lzma2/max
SolidCompression=yes
OutputDir={#Out}
OutputBaseFilename={#Name}

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
en.ProjectType=MISH Effects project
ru.ProjectType=Проект MISH Effects
en.About=Animate, composite and render video
ru.About=Анимация, композитинг и рендер видео

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; An update may bring libraries under other names: the old ones go first.
Type: files; Name: "{app}\*.dll"
Type: filesandordirs; Name: "{app}\licenses"

[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\{#App}"; Filename: "{app}\mish.exe"; Comment: "{cm:About}"
Name: "{autodesktop}\{#App}"; Filename: "{app}\mish.exe"; Comment: "{cm:About}"; Tasks: desktopicon

[Registry]
; HKA is the person's own classes, or everyone's, as the installation is.
Root: HKA; Subkey: "Software\Classes\{#Project}"; ValueType: string; ValueData: "{cm:ProjectType}"; Flags: uninsdeletekey
; The icon with the number 2 in the program (crates/mish-app/build.rs).
Root: HKA; Subkey: "Software\Classes\{#Project}\DefaultIcon"; ValueType: string; ValueData: "{app}\mish.exe,-2"
Root: HKA; Subkey: "Software\Classes\{#Project}\shell\open\command"; ValueType: string; ValueData: """{app}\mish.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.mish"; Flags: uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.mish"; ValueType: string; ValueData: "{#Project}"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.mish\OpenWithProgids"; Flags: uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.mish\OpenWithProgids"; ValueType: string; ValueName: "{#Project}"; ValueData: ""; Flags: uninsdeletevalue

[Run]
Filename: "{app}\mish.exe"; Description: "{cm:LaunchProgram,{#App}}"; Flags: nowait postinstall skipifsilent
; An update the program asked for itself runs without windows, and with /again=1 the program
; comes back when it is done (crates/mish-app/src/updates/install.rs).
Filename: "{app}\mish.exe"; Flags: nowait runasoriginaluser; Check: Again

[Code]
function Again(): Boolean;
begin
  Result := ExpandConstant('{param:again|0}') = '1';
end;
