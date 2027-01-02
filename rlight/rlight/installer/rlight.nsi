; makensis -DVERSION=1.0.0-beta.1 -DEXE=<шлях до rlight.exe> installer/rlight.nsi
Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"

!ifndef VERSION
  !define VERSION "1.0.0-beta.4"
!endif
!ifndef EXE
  !define EXE "..\target\release\rlight.exe"
!endif
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\RLight"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "RLight"
OutFile "..\dist\RLight-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\RLight"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma

VIProductVersion "1.0.0.4"
VIAddVersionKey "ProductName" "RLight"
VIAddVersionKey "CompanyName" "LM"
VIAddVersionKey "FileDescription" "RLight Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "LM"

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING
!define MUI_LANGDLL_ALLLANGUAGES
!define MUI_LANGDLL_ALWAYSSHOW
!define MUI_LANGDLL_REGISTRY_ROOT HKCU
!define MUI_LANGDLL_REGISTRY_KEY "Software\LM\RLight"
!define MUI_LANGDLL_REGISTRY_VALUENAME "InstallerLanguage"
!define MUI_FINISHPAGE_RUN "$INSTDIR\RLight.exe"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!include "strings.nsh"
!insertmacro MUI_RESERVEFILE_LANGDLL

; Просимо запущену програму вийти; якщо не вийшла (стара версія), просимо користувача.
!macro CloseRunning EXEPATH
  ExecWait '"${EXEPATH}" --quit'
  ${Do}
    System::Call 'kernel32::OpenMutexW(i 0x100000, i 0, w "Local\RLight") p .r0'
    ${If} $0 P= 0
      ${ExitDo}
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r0)'
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseApp)" /SD IDCANCEL IDRETRY +2
    Abort
  ${Loop}
!macroend

Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

Section "$(SecProgram)" Main
  SectionIn RO
  InitPluginsDir
  File "/oname=$PLUGINSDIR\RLight.exe" "${EXE}"
  !insertmacro CloseRunning "$PLUGINSDIR\RLight.exe"

  SetOutPath "$INSTDIR"
  File "/oname=RLight.exe" "${EXE}"
  File "/oname=LICENSE.txt" "..\LICENSE"
  File "README.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "Software\LM\RLight" "InstallerLanguage" "$LANGUAGE"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "RLight"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "LM"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\RLight.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "$(SecMenu)" Menu
  CreateShortcut "$SMPROGRAMS\RLight.lnk" "$INSTDIR\RLight.exe"
SectionEnd

Section "$(SecDesktop)" Desktop
  CreateShortcut "$DESKTOP\RLight.lnk" "$INSTDIR\RLight.exe"
SectionEnd

Section /o "$(SecAutostart)" Autostart
  WriteRegStr HKCU "${RUN_KEY}" "RLight" '"$INSTDIR\RLight.exe" --tray'
SectionEnd

Function un.onInit
  !insertmacro MUI_UNGETLANGUAGE
FunctionEnd

Section "Uninstall"
  !insertmacro CloseRunning "$INSTDIR\RLight.exe"
  Delete "$INSTDIR\RLight.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\RLight.lnk"
  Delete "$DESKTOP\RLight.lnk"
  DeleteRegValue HKCU "${RUN_KEY}" "RLight"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "Software\LM\RLight"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\LM.RLight"
  DeleteRegKey /ifempty HKCU "Software\LM"
  MessageBox MB_YESNO|MB_ICONQUESTION "$(DeleteSettings)" /SD IDNO IDNO keep
    Delete "$APPDATA\RLight\config.json"
    RMDir "$APPDATA\RLight"
  keep:
SectionEnd
