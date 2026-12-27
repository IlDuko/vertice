Unicode True
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 16
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "LogicLib.nsh"

!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Vertice"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define MUI_ICON "..\assets\vertice.ico"
!define MUI_UNICON "..\assets\vertice.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\assets\wizard.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "..\assets\wizard.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "..\assets\header.bmp"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\vertice.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\Guia.html"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(Guide)"
Name "Vértice"
BrandingText "Vértice  1.0.0"
OutFile "..\dist\Vertice-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Vertice"
InstallDirRegKey HKCU "Software\Vertice" "InstallLocation"
ShowInstDetails show
ShowUninstDetails show
VIProductVersion "1.0.0.0"
VIAddVersionKey /LANG=0 "ProductName" "Vértice"
VIAddVersionKey /LANG=0 "FileDescription" "Vértice · Instalador"
VIAddVersionKey /LANG=0 "FileVersion" "1.0.0"
VIAddVersionKey /LANG=0 "ProductVersion" "1.0.0"
VIAddVersionKey /LANG=0 "LegalCopyright" "Vértice"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "English"
LangString Guide ${LANG_SPANISH} "Ver guía de uso"
LangString Guide ${LANG_ENGLISH} "Read the user guide"
LangString Busy ${LANG_SPANISH} "Cierra Vértice desde su ventana o desde la bandeja y vuelve a intentarlo."
LangString Busy ${LANG_ENGLISH} "Exit Vértice from its window or tray menu and try again."
LangString Platform ${LANG_SPANISH} "Vértice requiere Windows 10 o posterior de 64 bits."
LangString Platform ${LANG_ENGLISH} "Vértice requires 64-bit Windows 10 or later."
LangString Folder ${LANG_SPANISH} "Elige una carpeta vacía o la instalación actual de Vértice. Conserva los archivos portátiles por separado."
LangString Folder ${LANG_ENGLISH} "Choose an empty folder or the current Vértice installation. Keep portable files separate."

!macro EnsureClosed
    FindWindow $0 "Vertice.ReticleStudio.Main"
    ${If} $0 != 0
        MessageBox MB_ICONEXCLAMATION|MB_OK "$(Busy)" /SD IDOK
        SetErrorLevel 2
        Abort
    ${EndIf}
!macroend

Function .onInit
    ${IfNot} ${AtLeastWin10}
    ${OrIfNot} ${RunningX64}
        MessageBox MB_ICONSTOP|MB_OK "$(Platform)" /SD IDOK
        SetErrorLevel 3
        Abort
    ${EndIf}
    SetShellVarContext current
    !insertmacro EnsureClosed
FunctionEnd

Function un.onInit
    SetShellVarContext current
    !insertmacro EnsureClosed
FunctionEnd

Section "Vértice"
    ReadRegStr $1 HKCU "Software\Vertice" "InstallLocation"
    ${If} ${FileExists} "$INSTDIR\portable.flag"
    ${OrIf} ${FileExists} "$INSTDIR\Datos\settings.json"
        MessageBox MB_ICONSTOP|MB_OK "$(Folder)" /SD IDOK
        SetErrorLevel 4
        Abort
    ${EndIf}
    ${If} $1 != "$INSTDIR"
        ; Una instalación registrada sólo se actualiza en su ubicación actual.
        ${If} $1 != ""
            MessageBox MB_ICONSTOP|MB_OK "$(Folder)" /SD IDOK
            SetErrorLevel 4
            Abort
        ${EndIf}
        FindFirst $2 $3 "$INSTDIR\*.*"
        ${If} $2 != ""
            ${While} $3 != ""
                ${If} $3 != "."
                ${AndIf} $3 != ".."
                    FindClose $2
                    MessageBox MB_ICONSTOP|MB_OK "$(Folder)" /SD IDOK
                    SetErrorLevel 4
                    Abort
                ${EndIf}
                FindNext $2 $3
            ${EndWhile}
            FindClose $2
        ${EndIf}
    ${EndIf}
    !insertmacro EnsureClosed
    SetOutPath "$INSTDIR"
    ${If} ${IsNativeARM64}
        File /oname=vertice.exe "..\dist\Vertice-ARM64.exe"
    ${Else}
        File /oname=vertice.exe "..\dist\Vertice-x64.exe"
    ${EndIf}
    File "..\README.md"
    File "..\dist\Guia.html"
    File "..\dist\LICENCIAS.txt"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateDirectory "$SMPROGRAMS\Vértice"
    CreateShortCut "$SMPROGRAMS\Vértice\Vértice.lnk" "$INSTDIR\vertice.exe"
    CreateShortCut "$SMPROGRAMS\Vértice\Desinstalar Vértice.lnk" "$INSTDIR\Uninstall.exe"
    WriteRegStr HKCU "Software\Vertice" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNKEY}" "DisplayName" "Vértice"
    WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\vertice.exe"
    WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "1.0.0"
    WriteRegStr HKCU "${UNKEY}" "Publisher" "Vértice"
    WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
    !insertmacro EnsureClosed
    ReadRegStr $1 HKCU "Software\Vertice" "InstallLocation"
    ${If} $1 != "$INSTDIR"
        MessageBox MB_ICONSTOP|MB_OK "$(Folder)" /SD IDOK
        SetErrorLevel 4
        Abort
    ${EndIf}
    ReadRegStr $1 HKCU "${RUNKEY}" "Vertice"
    ${If} $1 == '"$INSTDIR\vertice.exe" --tray'
        DeleteRegValue HKCU "${RUNKEY}" "Vertice"
    ${EndIf}
    Delete "$INSTDIR\vertice.exe"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\Guia.html"
    Delete "$INSTDIR\LICENCIAS.txt"
    Delete "$INSTDIR\Uninstall.exe"
    Delete "$SMPROGRAMS\Vértice\Vértice.lnk"
    Delete "$SMPROGRAMS\Vértice\Desinstalar Vértice.lnk"
    RMDir "$SMPROGRAMS\Vértice"
    DeleteRegKey HKCU "${UNKEY}"
    DeleteRegValue HKCU "Software\Vertice" "InstallLocation"
    DeleteRegKey /ifempty HKCU "Software\Vertice"
    RMDir "$INSTDIR"
SectionEnd
