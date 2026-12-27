; installer.nsi - Windows installer of Boost voices 5.1
;
; Built by build-installer.sh (on Linux: NSIS runs there too), which passes
; with -D on the makensis command line:
;   VERSION   version to display (e.g. 0.2.0)
;   DIST      folder holding everything to install: the published WinUI
;             window, engine\ (boost-voices-engine.exe, ffmpeg, ONNX Runtime
;             with DirectML, the model) and docs\
;   OUTFILE   full path of the installer .exe to generate
;   ICON      path to the .ico icon
;
; The installation is per user, as for planche-contact-windows: everything
; goes under the user's own folders and registry (HKEY_CURRENT_USER), so no
; administrator rights are asked for.
;
; The installer speaks the four languages of the program. NSIS picks that of
; Windows; English, declared first, is used when Windows is in another
; language.
;
; This file is UTF-8 with a byte order mark (BOM), which NSIS requires to
; read accents; do not save it without a BOM.

Unicode true

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef DIST
  !define DIST "..\dist\boost-voices"
!endif
!ifndef OUTFILE
  !define OUTFILE "..\dist\boost-voices-${VERSION}-setup.exe"
!endif
!ifndef ICON
  !define ICON "..\app\BoostVoices\Assets\AppIcon.ico"
!endif

!define PRODUCT "Boost voices 5.1"
!define APP_EXE "BoostVoices.exe"
!define ENGINE_EXE "engine\boost-voices-engine.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\BoostVoices51"
!define APP_KEY "Software\Classes\Applications\${APP_EXE}"
!define PROJECT_URL "https://github.com/gillesmagneville/boost-voices-5.1"

Name "${PRODUCT}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\BoostVoices51"
RequestExecutionLevel user
!ifdef FAST ; build-installer.sh --fast: to try it, never to publish it
  SetCompress off
!else
  SetCompressor /SOLID lzma
!endif

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"   ; ${GetSize}, ${DirState}
!include "WinVer.nsh"     ; ${AtLeastBuild}
!include "x64.nsh"        ; ${RunningX64}

!define MUI_ABORTWARNING
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"

; Last page: how to reach the program, and a box to start it now.
!define MUI_FINISHPAGE_TEXT "$(FINISH_TEXT)"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; English first: it is the fallback language.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "German"

; ---------------------------------------------------------------- texts

LangString FINISH_TEXT ${LANG_ENGLISH} "${PRODUCT} is installed.$\r$\n$\r$\nStart it from the Start menu, or in File Explorer: right-click a file, then “Open with” > “Boost voices 5.1”."
LangString FINISH_TEXT ${LANG_FRENCH}  "${PRODUCT} est installé.$\r$\n$\r$\nLancez-le depuis le menu Démarrer, ou dans l'Explorateur de fichiers : clic droit sur un fichier, puis « Ouvrir avec » > « Boost voices 5.1 »."
LangString FINISH_TEXT ${LANG_SPANISH} "${PRODUCT} está instalado.$\r$\n$\r$\nInícielo desde el menú Inicio, o en el Explorador de archivos: haga clic con el botón derecho en un archivo y elija «Abrir con» > «Boost voices 5.1»."
LangString FINISH_TEXT ${LANG_GERMAN}  "${PRODUCT} ist installiert.$\r$\n$\r$\nStarten Sie es über das Startmenü oder im Datei-Explorer: Rechtsklick auf eine Datei, dann „Öffnen mit“ > „Boost voices 5.1“."

LangString ERR_WINDOWS ${LANG_ENGLISH} "${PRODUCT} needs a 64-bit Windows 10 (version 1809 or later) or Windows 11."
LangString ERR_WINDOWS ${LANG_FRENCH}  "${PRODUCT} nécessite Windows 10 (version 1809 ou ultérieure) ou Windows 11, en 64 bits."
LangString ERR_WINDOWS ${LANG_SPANISH} "${PRODUCT} necesita Windows 10 (versión 1809 o posterior) o Windows 11, de 64 bits."
LangString ERR_WINDOWS ${LANG_GERMAN}  "${PRODUCT} benötigt ein 64-Bit-Windows 10 (Version 1809 oder neuer) oder Windows 11."

LangString ERR_FOLDER ${LANG_ENGLISH} "The folder $INSTDIR already contains other files. Choose an empty folder: it will be entirely deleted when the program is uninstalled."
LangString ERR_FOLDER ${LANG_FRENCH}  "Le dossier $INSTDIR contient déjà d'autres fichiers. Choisissez un dossier vide : il sera entièrement supprimé à la désinstallation."
LangString ERR_FOLDER ${LANG_SPANISH} "La carpeta $INSTDIR ya contiene otros archivos. Elija una carpeta vacía: se eliminará por completo al desinstalar el programa."
LangString ERR_FOLDER ${LANG_GERMAN}  "Der Ordner $INSTDIR enthält bereits andere Dateien. Wählen Sie einen leeren Ordner: Er wird bei der Deinstallation vollständig gelöscht."

LangString ERR_RUNNING ${LANG_ENGLISH} "${PRODUCT} is running. Close its window, then try again."
LangString ERR_RUNNING ${LANG_FRENCH}  "${PRODUCT} est en cours d'exécution. Fermez sa fenêtre, puis réessayez."
LangString ERR_RUNNING ${LANG_SPANISH} "${PRODUCT} se está ejecutando. Cierre su ventana y vuelva a intentarlo."
LangString ERR_RUNNING ${LANG_GERMAN}  "${PRODUCT} wird gerade ausgeführt. Schließen Sie das Fenster und versuchen Sie es erneut."

VIProductVersion "${VERSION}.0"
!macro VersionKeys LANG DESCRIPTION
    VIAddVersionKey /LANG=${LANG} "ProductName" "${PRODUCT}"
    VIAddVersionKey /LANG=${LANG} "ProductVersion" "${VERSION}"
    VIAddVersionKey /LANG=${LANG} "CompanyName" "Gilles MAGNEVILLE"
    VIAddVersionKey /LANG=${LANG} "LegalCopyright" "GNU GPL v3"
    VIAddVersionKey /LANG=${LANG} "FileDescription" "${DESCRIPTION}"
    VIAddVersionKey /LANG=${LANG} "FileVersion" "${VERSION}"
!macroend
!insertmacro VersionKeys ${LANG_ENGLISH} "${PRODUCT} installer"
!insertmacro VersionKeys ${LANG_FRENCH}  "Installeur de ${PRODUCT}"
!insertmacro VersionKeys ${LANG_SPANISH} "Instalador de ${PRODUCT}"
!insertmacro VersionKeys ${LANG_GERMAN}  "Installationsprogramm für ${PRODUCT}"

; ------------------------------------------------------------- helpers

; Leaves 1 in $R0 if FILE exists and is in use (it cannot be opened for
; writing while its program is running), 0 otherwise.
!macro CheckInUse FILE
    ${If} ${FileExists} "${FILE}"
        ClearErrors
        FileOpen $R1 "${FILE}" a
        ${If} ${Errors}
            StrCpy $R0 1
        ${Else}
            FileClose $R1
        ${EndIf}
    ${EndIf}
!macroend

; The film types offered in "Open with".
!macro FilmTypes ACTION
    !insertmacro ${ACTION} ".mkv"
    !insertmacro ${ACTION} ".mp4"
    !insertmacro ${ACTION} ".m4v"
    !insertmacro ${ACTION} ".mov"
    !insertmacro ${ACTION} ".avi"
    !insertmacro ${ACTION} ".ts"
    !insertmacro ${ACTION} ".m2ts"
    !insertmacro ${ACTION} ".mka"
!macroend
!macro AddOpenWith EXT
    WriteRegStr HKCU "${APP_KEY}\SupportedTypes" "${EXT}" ""
    WriteRegStr HKCU "Software\Classes\${EXT}\OpenWithList\${APP_EXE}" "" ""
!macroend
!macro RemoveOpenWith EXT
    DeleteRegKey HKCU "Software\Classes\${EXT}\OpenWithList\${APP_EXE}"
!macroend

Function .onInit
    ${IfNot} ${RunningX64}
    ${OrIfNot} ${AtLeastBuild} 17763
        MessageBox MB_OK|MB_ICONSTOP "$(ERR_WINDOWS)" /SD IDOK
        Abort
    ${EndIf}
FunctionEnd

; ------------------------------------------------------------- install

Section "Install"
    SetShellVarContext current

    ; The installation folder is deleted as a whole by an upgrade and by the
    ; uninstaller: never accept a folder that holds anything but a previous
    ; installation of ours (guards the /D= option of the command line).
    ${IfNot} ${FileExists} "$INSTDIR\${APP_EXE}"
        ${DirState} "$INSTDIR" $0
        ${If} $0 == 1
            MessageBox MB_OK|MB_ICONSTOP "$(ERR_FOLDER)" /SD IDOK
            Abort
        ${EndIf}
    ${EndIf}

    ; Upgrade: the programs of the previous version must not be running.
    check_running:
        StrCpy $R0 0
        !insertmacro CheckInUse "$INSTDIR\${APP_EXE}"
        !insertmacro CheckInUse "$INSTDIR\${ENGINE_EXE}"
        ${If} $R0 == 1
            MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(ERR_RUNNING)" /SD IDCANCEL IDRETRY check_running
            Abort
        ${EndIf}

    ; Upgrade: none of the files of the previous version must linger.
    ${If} ${FileExists} "$INSTDIR\${APP_EXE}"
        RMDir /r "$INSTDIR"
    ${EndIf}

    SetOutPath "$INSTDIR"
    File /r "${DIST}\*.*"
    WriteUninstaller "$INSTDIR\Uninstall.exe"

    ; Entry in Settings > Apps > Installed apps.
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Gilles MAGNEVILLE"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${PROJECT_URL}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
    ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" "$0"

    ; "Open with" > "Boost voices 5.1" on films.
    WriteRegStr HKCU "${APP_KEY}" "FriendlyAppName" "${PRODUCT}"
    WriteRegStr HKCU "${APP_KEY}\DefaultIcon" "" '"$INSTDIR\${APP_EXE}",0'
    WriteRegStr HKCU "${APP_KEY}\shell\open\command" "" '"$INSTDIR\${APP_EXE}" "%1"'
    !insertmacro FilmTypes AddOpenWith

    ; Start Menu shortcut.
    CreateShortCut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\${APP_EXE}"
SectionEnd

; ----------------------------------------------------------- uninstall

Section "Uninstall"
    SetShellVarContext current

    Delete "$SMPROGRAMS\${PRODUCT}.lnk"
    !insertmacro FilmTypes RemoveOpenWith
    DeleteRegKey HKCU "${APP_KEY}"
    RMDir /r "$INSTDIR"
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    ; The settings (%APPDATA%\boost-voices), the work files of the films and
    ; the saved logs (%LOCALAPPDATA%\boost-voices) are left in place: the work
    ; files and the logs can be deleted from the window ("Clean up", "Saved
    ; logs...") before uninstalling.
SectionEnd
