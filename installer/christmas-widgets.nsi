!include "MUI2.nsh"
!include "Sections.nsh"

Unicode True
Name "Christmas Widgets"
OutFile "christmas-widgets-setup.exe"
InstallDir "$LOCALAPPDATA\ChristmasWidgets"
InstallDirRegKey HKCU "Software\ChristmasWidgets" "InstallDir"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!define MUI_ICON "..\assets\tree\app.ico"
!define MUI_UNICON "..\assets\tree\app.ico"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Green Christmas Tree" SecTree
    SetOutPath "$INSTDIR"
    File "..\target\release\green-christmas-tree.exe"
    CreateDirectory "$SMPROGRAMS\Christmas Widgets"
    CreateShortCut "$SMPROGRAMS\Christmas Widgets\Green Christmas Tree.lnk" "$INSTDIR\green-christmas-tree.exe"
SectionEnd

Section "Cursor Snowflakes" SecSnow
    SetOutPath "$INSTDIR"
    File "..\target\release\cursor-snowflakes.exe"
    CreateDirectory "$SMPROGRAMS\Christmas Widgets"
    CreateShortCut "$SMPROGRAMS\Christmas Widgets\Cursor Snowflakes.lnk" "$INSTDIR\cursor-snowflakes.exe"
SectionEnd

Section "Desktop Shortcuts" SecDesktop
    ${If} ${SectionIsSelected} ${SecTree}
        CreateShortCut "$DESKTOP\Green Christmas Tree.lnk" "$INSTDIR\green-christmas-tree.exe"
    ${EndIf}
    ${If} ${SectionIsSelected} ${SecSnow}
        CreateShortCut "$DESKTOP\Cursor Snowflakes.lnk" "$INSTDIR\cursor-snowflakes.exe"
    ${EndIf}
SectionEnd

Section -Post
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    WriteRegStr HKCU "Software\ChristmasWidgets" "InstallDir" "$INSTDIR"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChristmasWidgets" "DisplayName" "Christmas Widgets"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChristmasWidgets" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChristmasWidgets" "Publisher" "Andrii Lytvyn"
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChristmasWidgets" "NoModify" 1
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChristmasWidgets" "NoRepair" 1
    CreateDirectory "$SMPROGRAMS\Christmas Widgets"
    CreateShortCut "$SMPROGRAMS\Christmas Widgets\Uninstall Christmas Widgets.lnk" "$INSTDIR\Uninstall.exe"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
    !insertmacro MUI_DESCRIPTION_TEXT ${SecTree} "Animated desktop Christmas tree with twinkling stars and garland."
    !insertmacro MUI_DESCRIPTION_TEXT ${SecSnow} "Snowflakes following the mouse cursor with holiday countdown."
    !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Create Desktop shortcuts for the selected widgets."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
    Delete "$INSTDIR\green-christmas-tree.exe"
    Delete "$INSTDIR\cursor-snowflakes.exe"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"

    Delete "$DESKTOP\Green Christmas Tree.lnk"
    Delete "$DESKTOP\Cursor Snowflakes.lnk"
    Delete "$SMPROGRAMS\Christmas Widgets\Green Christmas Tree.lnk"
    Delete "$SMPROGRAMS\Christmas Widgets\Cursor Snowflakes.lnk"
    Delete "$SMPROGRAMS\Christmas Widgets\Uninstall Christmas Widgets.lnk"
    RMDir "$SMPROGRAMS\Christmas Widgets"

    DeleteRegKey HKCU "Software\ChristmasWidgets"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChristmasWidgets"
SectionEnd
