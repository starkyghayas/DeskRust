Unicode true
Name "DeskRust"
OutFile "target/setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\DeskRust"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\DeskRust"
Page components
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section "DeskRust (Windows DWM stays enabled)"
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "target/x86_64-pc-windows-gnu/release/deskrust.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\DeskRust.lnk" "$INSTDIR\deskrust.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "DeskRust"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "0.2.0"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
SectionEnd
Section /o "Instant snapping (skip DeskRust animations)"
  CreateShortcut "$SMPROGRAMS\DeskRust.lnk" "$INSTDIR\deskrust.exe" "--instant"
SectionEnd
Section /o "Start DeskRust quietly at sign-in"
  SectionGetFlags 1 $0
  IntOp $0 $0 & 1
  StrCmp $0 1 0 +3
  CreateShortcut "$SMSTARTUP\DeskRust.lnk" "$INSTDIR\deskrust.exe" "--quiet --instant"
  Goto +2
  CreateShortcut "$SMSTARTUP\DeskRust.lnk" "$INSTDIR\deskrust.exe" "--quiet"
SectionEnd
Section /o "Open Windows visual effect settings"
  ExecShell "open" "ms-settings:easeofaccess-display"
SectionEnd
Section "Uninstall"
  ClearErrors
  Delete "$INSTDIR\deskrust.exe"
  IfErrors 0 +3
  MessageBox MB_OK "Close DeskRust with Ctrl+Alt+Shift+X and retry."
  Abort
  Delete "$SMSTARTUP\DeskRust.lnk"
  Delete "$SMPROGRAMS\DeskRust.lnk"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
