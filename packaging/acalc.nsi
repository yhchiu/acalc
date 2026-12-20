Unicode true
!include "x64.nsh"
!include "WinVer.nsh"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\acalc"

Name "acalc"
OutFile "../dist/acalc-windows-x86_64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\acalc"
RequestExecutionLevel user
Icon "../assets/acalc.ico"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "acalc"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "acalc Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "acalc contributors"

Page components
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Function .onInit
    ${IfNot} ${RunningX64}
    ${OrIfNot} ${AtLeastWin7}
        MessageBox MB_OK|MB_ICONSTOP "Requires 64-bit Windows 7 SP1 or later." /SD IDOK
        Abort
    ${EndIf}
    ${If} ${IsWin7}
    ${AndIfNot} ${AtLeastServicePack} 1
        MessageBox MB_OK|MB_ICONSTOP "Windows 7 requires Service Pack 1." /SD IDOK
        Abort
    ${EndIf}
FunctionEnd

Section "acalc (required)"
    SectionIn RO
    SetOutPath "$INSTDIR"
    File /oname=acalc.exe "../dist/acalc-windows-x86_64.exe"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateShortcut "$SMPROGRAMS\acalc.lnk" "$INSTDIR\acalc.exe"
    WriteRegStr HKCU "${KEY}" "DisplayName" "acalc"
    WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\acalc.exe"
    WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegDWORD HKCU "${KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
SectionEnd

Section /o "Desktop shortcut"
    CreateShortcut "$DESKTOP\acalc.lnk" "$INSTDIR\acalc.exe"
    WriteRegDWORD HKCU "${KEY}" "DesktopShortcut" 1
SectionEnd

Section "Uninstall"
    ClearErrors
    Delete "$INSTDIR\acalc.exe"
    ${If} ${Errors}
        MessageBox MB_OK|MB_ICONSTOP "Close acalc and try again." /SD IDOK
        Abort
    ${EndIf}
    ReadRegDWORD $0 HKCU "${KEY}" "DesktopShortcut"
    ${If} $0 == 1
        Delete "$DESKTOP\acalc.lnk"
    ${EndIf}
    Delete "$SMPROGRAMS\acalc.lnk"
    DeleteRegKey HKCU "${KEY}"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"
SectionEnd
