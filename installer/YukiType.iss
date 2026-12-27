; YukiType — installer Inno Setup per-pengguna (milestone 3).
;
; Instal tanpa hak administrator ke
; %LOCALAPPDATA%\Programs\YukiType supaya updater dua klik dalam
; aplikasi tetap bisa menukar exe sendiri dan autostart HKCU tetap
; bekerja. Data pengguna (pengaturan, kamus pribadi, singkatan,
; statistik, kamus/frekuensi unduhan) ada di %APPDATA%\YukiType dan
; tidak disentuh installer; uninstaller menanyakan dulu sebelum
; menghapusnya (default: simpan).
;
; Kompilasi lokal (exe rilis ada di ..\dist\YukiType.exe):
;   ISCC.exe installer\YukiType.iss
; CI GitHub mengompilasi dari target\release dan menimpa versi:
;   ISCC.exe /DMyAppVersion=0.1.0-milestone.3.1.1 ^
;            /DMyAppExe=<path absolut YukiType.exe> installer\YukiType.iss
;
; Bahasa: Inno Setup bawaan tidak menyediakan bahasa Indonesia,
; jadi wizard memakai bahasa Inggris dengan pesan kustom Bahasa
; Indonesia untuk tugas, entri jalan, dan pertanyaan hapus data.

#ifndef MyAppVersion
  #define MyAppVersion "0.1.0-milestone.3.1.1"
#endif
#ifndef MyAppExe
  #define MyAppExe "..\dist\YukiType.exe"
#endif
#define MyAppName "YukiType"
#define MyAppPublisher "Gede Bayu Mahardika"
#define MyAppURL "https://github.com/GedeBayu/yukitype"
; Harus sama persis dengan MUTEX_NAME di src\single_instance.rs.
#define MyAppMutex "YukiType.SingleInstance.e7ccc8d9-c764-4624-ac20-ac0feadf71f3"

[Setup]
; AppId tetap selamanya supaya upgrade/uninstall dikenali Windows.
AppId={{4258D12C-7531-46BD-888B-E8CEE2269951}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}/releases
VersionInfoVersion=0.1.0.0
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion=0.1.0.0
VersionInfoCompany={#MyAppPublisher}
; Per-pengguna, tanpa administrator.
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
DisableWelcomePage=no
AllowNoIcons=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=YukiType-Setup-v{#MyAppVersion}
SetupIconFile=..\assets\yukitype.ico
UninstallDisplayIcon={app}\YukiType.exe
UninstallDisplayName={#MyAppName}
Compression=lzma2/ultra
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; YukiType yang sedang berjalan (termasuk salinan lama di Downloads,
; mutex-nya sama) diminta tutup dulu sebelum berkas diganti.
; Entri [Run] di bawah yang membuka ulang, bukan Restart Manager.
AppMutex={#MyAppMutex}
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
DesktopIconTask=Buat shortcut di Desktop
LaunchAfterInstall=Jalankan YukiType setelah instalasi (langsung ke tray)

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIconTask}"; Flags: unchecked

[Files]
Source: "{#MyAppExe}"; DestDir: "{app}"; DestName: "YukiType.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\YukiType.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\YukiType.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
; Autostart didaftarkan aplikasi sendiri saat pertama jalan (nilai
; Run menunjuk exe yang berjalan). Installer tidak membuatnya,
; tetapi uninstaller menghapusnya supaya tidak menunjuk exe yang
; sudah tidak ada. ValueType none = jangan buat nilai saat instal.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "YukiType"; Flags: uninsdeletevalue

[Run]
; Langsung ke tray (--minimized), sama seperti start dari autostart.
Filename: "{app}\YukiType.exe"; Parameters: "--minimized"; Description: "{cm:LaunchAfterInstall}"; Flags: nowait postinstall skipifsilent

[Code]
{ Uninstall: tanyakan dulu sebelum menghapus data pengguna.
  Default No = simpan. Uninstall diam (silent) juga menyimpan,
  karena SuppressibleMsgBox mengembalikan jawaban default-nya. }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    DataDir := ExpandConstant('{userappdata}\YukiType');
    if DirExists(DataDir) then
    begin
      if SuppressibleMsgBox(
           'Hapus juga data YukiType di ' + DataDir + '?' + #13#10 + #13#10 +
           'Data itu berisi pengaturan, kamus pribadi, singkatan kustom, ' +
           'statistik, dan kamus yang sudah diunduh. Pilih No untuk ' +
           'menyimpannya (disarankan bila akan memasang lagi).',
           mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
        DelTree(DataDir, True, True, True);
    end;
  end;
end;
