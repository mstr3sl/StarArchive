Unicode true
!ifdef SIGN_COMMAND
 !uninstfinalize '${SIGN_COMMAND} "%1"' = 0
!endif
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!define ROOT "Software\StarArchive"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\StarArchive"
!define CLS "Software\Classes"
!define PROGID "StarArchive.File"
!define MUI_ICON "..\..\desktop\src-tauri\icons\icon.ico"
!define MUI_UNICON "${MUI_ICON}"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Welcome to StarArchive"
!define MUI_WELCOMEPAGE_TEXT "Compress. Encrypt. Protect.$\r$\n$\r$\nInstall StarArchive 0.2.0 for this Windows account. Choose your shortcuts and Explorer actions on the next screens.$\r$\n$\r$\nRequires the Microsoft Edge WebView2 Runtime. Close StarArchive before updating."
!define MUI_FINISHPAGE_RUN "$INSTDIR\StarArchive.exe"
Name "StarArchive"
OutFile "${OUT}\StarArchive-Setup-x64.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\StarArchive"
InstallDirRegKey HKCU "${ROOT}" "InstallDir"
BrandingText "StarArchive   /   Compress. Encrypt. Protect."
SetCompressor /SOLID lzma
ShowInstDetails show
Var localTest
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "This build requires 64-bit Windows."
    Abort
  ${EndIf}
  SetRegView 64
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/TESTLOCAL" $1
  ${IfNot} ${Errors}
    StrCpy $localTest 1
  ${EndIf}
FunctionEnd
!macro verb scope name title action
 WriteRegStr HKCU "${CLS}\${scope}\shell\StarArchive.${name}" "" "${title}"
 WriteRegStr HKCU "${CLS}\${scope}\shell\StarArchive.${name}" "Icon" "$INSTDIR\StarArchive.exe"
 WriteRegStr HKCU "${CLS}\${scope}\shell\StarArchive.${name}\command" "" '"$INSTDIR\StarArchive.exe" ${action} "%1"'
!macroend
!macro addverbs scope
 !insertmacro verb "${scope}" Add "Add to STAR archive..." "--add"
 !insertmacro verb "${scope}" Quick "Compress to filename.star..." "--quick"
 !insertmacro verb "${scope}" Encrypt "Compress with password..." "--encrypt"
!macroend
!macro removeverbs scope
 DeleteRegKey HKCU "${CLS}\${scope}\shell\StarArchive.Add"
 DeleteRegKey HKCU "${CLS}\${scope}\shell\StarArchive.Quick"
 DeleteRegKey HKCU "${CLS}\${scope}\shell\StarArchive.Encrypt"
!macroend
Section "StarArchive desktop (required)"
 SectionIn RO
 IfFileExists "$INSTDIR\*.*" 0 folder_ok
 ReadRegStr $0 HKCU "${ROOT}" "InstallDir"
 StrCmp $0 $INSTDIR folder_ok
 StrCmp $localTest 1 0 folder_bad
 IfFileExists "$INSTDIR\.star-test" folder_ok
 folder_bad:
 MessageBox MB_ICONSTOP "Please choose an empty installation directory." /SD IDOK
 Abort
 folder_ok:
 SetOutPath "$INSTDIR"
 SetOverwrite on
 File /oname=StarArchive.exe "${BIN}\stararchive.exe"
 !if /FileExists "${BIN}\WebView2Loader.dll"
 File "${BIN}\WebView2Loader.dll"
 !endif
 File "..\..\LICENSE"
 File "..\..\NOTICES.txt"
 File "..\..\FORMAT.md"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 ${If} $localTest == 1
 FileOpen $0 "$INSTDIR\.star-test" w
 FileClose $0
 ${Else}
 WriteRegStr HKCU "${ROOT}" "InstallDir" "$INSTDIR"
 WriteRegStr HKCU "${ARP}" "DisplayName" "StarArchive"
 WriteRegStr HKCU "${ARP}" "DisplayVersion" "0.2.0"
 WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\StarArchive.exe"
 WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 ${EndIf}
SectionEnd
Section "Command line tool (star.exe)"
 File "${BIN}\star.exe"
SectionEnd
Section "Associate .star files with StarArchive"
 ${If} $localTest != 1
 ReadRegStr $0 HKCU "${CLS}\.star" ""
 ${If} $0 != "${PROGID}"
 WriteRegStr HKCU "${ROOT}" "Previous" "$0"
 ${EndIf}
 WriteRegStr HKCU "${CLS}\.star" "" "${PROGID}"
 WriteRegStr HKCU "${CLS}\${PROGID}" "" "STAR archive"
 WriteRegStr HKCU "${CLS}\${PROGID}\DefaultIcon" "" "$INSTDIR\StarArchive.exe,0"
 WriteRegStr HKCU "${CLS}\${PROGID}\shell\open\command" "" '"$INSTDIR\StarArchive.exe" "%1"'
 ${EndIf}
SectionEnd
Section "Explorer context menus"
 ${If} $localTest != 1
 !insertmacro addverbs "*"
 !insertmacro addverbs "Directory"
 !insertmacro verb "SystemFileAssociations\.star" Here "Extract here" "--here"
 !insertmacro verb "SystemFileAssociations\.star" Folder "Extract to folder" "--extract"
 !insertmacro verb "SystemFileAssociations\.star" Open "Open with StarArchive" ""
 !insertmacro verb "SystemFileAssociations\.star" Test "Test archive" "--test"
 ${EndIf}
SectionEnd
Section /o "Desktop shortcut"
 ${If} $localTest != 1
 CreateShortcut "$DESKTOP\StarArchive.lnk" "$INSTDIR\StarArchive.exe"
 ${EndIf}
SectionEnd
Section "Start menu shortcut"
 ${If} $localTest != 1
 CreateShortcut "$SMPROGRAMS\StarArchive.lnk" "$INSTDIR\StarArchive.exe"
 ${EndIf}
SectionEnd
Section -Finish
 ${If} $localTest != 1
 System::Call 'shell32::SHChangeNotify(i 0x8000000,i 0,p 0,p 0)'
 ${EndIf}
SectionEnd
Section "Uninstall"
 SetRegView 64
 ReadRegStr $1 HKCU "${ROOT}" "InstallDir"
 ${If} $1 == $INSTDIR
 !insertmacro removeverbs "*"
 !insertmacro removeverbs "Directory"
 DeleteRegKey HKCU "${CLS}\SystemFileAssociations\.star\shell\StarArchive.Here"
 DeleteRegKey HKCU "${CLS}\SystemFileAssociations\.star\shell\StarArchive.Folder"
 DeleteRegKey HKCU "${CLS}\SystemFileAssociations\.star\shell\StarArchive.Open"
 DeleteRegKey HKCU "${CLS}\SystemFileAssociations\.star\shell\StarArchive.Test"
 ReadRegStr $0 HKCU "${CLS}\.star" ""
 ${If} $0 == "${PROGID}"
 ReadRegStr $0 HKCU "${ROOT}" "Previous"
 ${If} $0 == ""
 DeleteRegValue HKCU "${CLS}\.star" ""
 DeleteRegKey /ifempty HKCU "${CLS}\.star"
 ${Else}
 WriteRegStr HKCU "${CLS}\.star" "" "$0"
 ${EndIf}
 ${EndIf}
 DeleteRegKey HKCU "${CLS}\${PROGID}"
 DeleteRegKey HKCU "${ARP}"
 DeleteRegKey HKCU "${ROOT}"
 Delete "$DESKTOP\StarArchive.lnk"
 Delete "$SMPROGRAMS\StarArchive.lnk"
 System::Call 'shell32::SHChangeNotify(i 0x8000000,i 0,p 0,p 0)'
 ${EndIf}
 Delete "$INSTDIR\.star-test"
 Delete "$INSTDIR\StarArchive.exe"
 Delete "$INSTDIR\star.exe"
 Delete "$INSTDIR\WebView2Loader.dll"
 Delete "$INSTDIR\LICENSE"
 Delete "$INSTDIR\NOTICES.txt"
 Delete "$INSTDIR\FORMAT.md"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
