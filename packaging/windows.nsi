; Local x64 package, installed per user. Never change the user's PATH here.
Unicode True
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coffeewake"
Name "Coffeewake"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Coffeewake"
BrandingText "Coffeewake ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Coffeewake"
VIAddVersionKey "FileDescription" "Coffeewake setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Coffeewake contributors"
!define MUI_ICON "..\apps\desktop\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\apps\desktop\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Turkish"
LangString WrongPlatform ${LANG_ENGLISH} "This build requires 64-bit Windows."
LangString WrongPlatform ${LANG_TURKISH} "Bu sürüm 64 bit Windows gerektirir."
LangString Conflict ${LANG_ENGLISH} "The destination is already in use. No files were changed."
LangString Conflict ${LANG_TURKISH} "Hedef klasör kullanımda. Dosyalar değiştirilmedi."
LangString MissingRuntime ${LANG_ENGLISH} "Coffeewake requires Microsoft Edge WebView2 Runtime. Install it before launching the app."
LangString MissingRuntime ${LANG_TURKISH} "Coffeewake için Microsoft Edge WebView2 Runtime gerekir. Uygulamayı açmadan önce bu bileşeni yükle."

Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP|MB_OK "$(WrongPlatform)"
    Abort
  ${EndIf}
  SetShellVarContext current
  SetRegView 64
  ReadRegStr $0 HKCU "${APPKEY}" "InstallLocation"
  StrCmp $0 "$INSTDIR" ready
  IfFileExists "$INSTDIR\*.*" 0 ready
  MessageBox MB_ICONSTOP|MB_OK "$(Conflict)"
  Abort
  ready:
FunctionEnd

Section "Coffeewake"
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}\coffeewake-desktop.exe"
  File "${PAYLOAD}\WebView2Loader.dll"
  File "${PAYLOAD}\LICENSE"
  File "${PAYLOAD}\README.txt"
  File "${PAYLOAD}\THIRD-PARTY-NOTICES.txt"
  File "${PAYLOAD}\CLI.md"
  File "..\licenses\NSIS-COPYING.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Coffeewake.lnk" "$INSTDIR\coffeewake-desktop.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "Coffeewake"
  WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\coffeewake-desktop.exe"
  WriteRegStr HKCU "${APPKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${APPKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${APPKEY}" "NoRepair" 1
  IfFileExists "$PROGRAMFILES32\Microsoft\EdgeWebView\Application\*.*" done
  IfFileExists "$LOCALAPPDATA\Microsoft\EdgeWebView\Application\*.*" done
  MessageBox MB_OK|MB_ICONINFORMATION "$(MissingRuntime)" /SD IDOK
  done:
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  ReadRegStr $0 HKCU "${APPKEY}" "InstallLocation"
  StrCmp $0 "$INSTDIR" +2
  Abort
  ClearErrors
  Delete "$INSTDIR\coffeewake-desktop.exe"
  IfErrors 0 +2
  Abort
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\NSIS-COPYING.txt"
  Delete "$INSTDIR\CLI.md"
  Delete "$SMPROGRAMS\Coffeewake.lnk"
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Coffeewake"
  ${If} $1 == '"$INSTDIR\coffeewake-desktop.exe"'
  ${OrIf} $1 == "$INSTDIR\coffeewake-desktop.exe"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Coffeewake"
  ${EndIf}
  DeleteRegKey HKCU "${APPKEY}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
