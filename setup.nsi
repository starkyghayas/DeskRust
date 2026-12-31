Unicode true
Name "DeskRust"
OutFile "target/setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\DeskRust"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\DeskRust"
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section
  SetOutPath "$INSTDIR"
  File "target/x86_64-pc-windows-gnu/release/deskrust.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\DeskRust.lnk" "$INSTDIR\deskrust.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "DeskRust"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "0.1.0"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
SectionEnd
Section "Uninstall"
  ClearErrors
  Delete "$INSTDIR\deskrust.exe"
  IfErrors 0 +3
  MessageBox MB_OK "Close DeskRust with Ctrl+Alt+Shift+X and retry."
  Abort
  Delete "$SMPROGRAMS\DeskRust.lnk"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
