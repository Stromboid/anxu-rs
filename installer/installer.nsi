; 案序 (Anxu) v0.1.0 — Windows 安装包 (NSIS 3.x, Modern UI 2)
; 用法: makensis installer.nsi

Unicode true

!include "MUI2.nsh"
!include "LogicLib.nsh"

!define APP_NAME "案序 (Anxu)"
!define APP_VERSION "0.1.0"
!define APP_PUBLISHER "anxu-rs"
!define APP_URL "https://github.com/735876214/anxu-rs"
!define INSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Anxu"
!define VI_VERSION "0.1.0.0"

VIProductVersion "${VI_VERSION}"
VIAddVersionKey /LANG=2052 "ProductName" "案序 (Anxu)"
VIAddVersionKey /LANG=2052 "FileDescription" "案序 (Anxu) 安装程序"
VIAddVersionKey /LANG=2052 "CompanyName" "anxu-rs"
VIAddVersionKey /LANG=2052 "LegalCopyright" "MIT License"
VIAddVersionKey /LANG=2052 "FileVersion" "0.1.0"
VIAddVersionKey /LANG=2052 "ProductVersion" "0.1.0"
VIAddVersionKey /LANG=2052 "OriginalFilename" "anxu-0.1.0-win-x64-setup.exe"
VIAddVersionKey /LANG=1033 "ProductName" "Anxu"
VIAddVersionKey /LANG=1033 "FileDescription" "Anxu (案序) Setup"
VIAddVersionKey /LANG=1033 "CompanyName" "anxu-rs"
VIAddVersionKey /LANG=1033 "LegalCopyright" "MIT License"
VIAddVersionKey /LANG=1033 "FileVersion" "0.1.0"
VIAddVersionKey /LANG=1033 "ProductVersion" "0.1.0"
VIAddVersionKey /LANG=1033 "OriginalFilename" "anxu-0.1.0-win-x64-setup.exe"


Name "${APP_NAME} ${APP_VERSION}"
OutFile "..\dist\anxu-0.1.0-win-x64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\anxu"
InstallDirRegKey HKCU "Software\Anxu" "InstallDir"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!define MUI_ICON "${NSISDIR}\Contrib\Graphics\Icons\modern-install.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"
!define MUI_WELCOMEPAGE_TITLE "欢迎安装 ${APP_NAME} ${APP_VERSION}"
!define MUI_WELCOMEPAGE_TEXT "案序 (Anxu) — 本地优先的项目管理工具（Rust 重写，终端界面 + CLI）。$\r$\n$\r$\n本向导将把 anxu-tui.exe（终端界面）和 anxu.exe（命令行）安装到您的电脑。$\r$\n$\r$\n点击「下一步」继续。"
!define MUI_FINISHPAGE_RUN "$INSTDIR\anxu-tui.exe"
!define MUI_FINISHPAGE_RUN_TEXT "运行 案序 TUI（anxu-tui）"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.md"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "打开 README 说明"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

Section "案序 (Anxu)" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "..\dist\anxu-0.1.0-win-x64\anxu.exe"
  File "..\dist\anxu-0.1.0-win-x64\anxu-tui.exe"
  File "..\dist\anxu-0.1.0-win-x64\README.md"
  File "..\dist\anxu-0.1.0-win-x64\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  WriteRegStr HKCU "Software\Anxu" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Anxu" "Version" "${APP_VERSION}"

  WriteRegStr HKCU "${INSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${INSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${INSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${INSTALL_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${INSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${INSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${INSTALL_KEY}" "DisplayIcon" "$INSTDIR\anxu-tui.exe"
  WriteRegDWORD HKCU "${INSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${INSTALL_KEY}" "NoRepair" 1

  CreateDirectory "$SMPROGRAMS\案序 (Anxu)"
  CreateShortcut "$SMPROGRAMS\案序 (Anxu)\案序 TUI.lnk" "$INSTDIR\anxu-tui.exe"
  CreateShortcut "$SMPROGRAMS\案序 (Anxu)\案序 CLI.lnk" "$INSTDIR\anxu.exe" "--help"
  CreateShortcut "$SMPROGRAMS\案序 (Anxu)\卸载 案序.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\案序 (Anxu)\README.lnk" "$INSTDIR\README.md"

  CreateShortcut "$DESKTOP\案序 (Anxu).lnk" "$INSTDIR\anxu-tui.exe"

  ; 添加到用户 PATH（若尚未包含在末尾）
  ReadRegStr $0 HKCU "Environment" "Path"
  ${If} $0 == ""
    WriteRegExpandStr HKCU "Environment" "Path" "$INSTDIR"
    SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
  ${Else}
    StrLen $1 "$INSTDIR"
    StrCpy $2 $0 "" -$1
    ${If} $2 != "$INSTDIR"
      WriteRegExpandStr HKCU "Environment" "Path" "$0;$INSTDIR"
      SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
    ${EndIf}
  ${EndIf}
SectionEnd

Section "Uninstall" SecUn
  Delete "$INSTDIR\anxu.exe"
  Delete "$INSTDIR\anxu-tui.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\案序 (Anxu)\案序 TUI.lnk"
  Delete "$SMPROGRAMS\案序 (Anxu)\案序 CLI.lnk"
  Delete "$SMPROGRAMS\案序 (Anxu)\卸载 案序.lnk"
  Delete "$SMPROGRAMS\案序 (Anxu)\README.lnk"
  RMDir "$SMPROGRAMS\案序 (Anxu)"
  Delete "$DESKTOP\案序 (Anxu).lnk"

  DeleteRegKey HKCU "${INSTALL_KEY}"
  DeleteRegKey HKCU "Software\Anxu"

  ReadRegStr $0 HKCU "Environment" "Path"
  ${If} $0 != ""
    ${If} $0 == "$INSTDIR"
      WriteRegExpandStr HKCU "Environment" "Path" ""
    ${Else}
      StrCpy $1 "$0"
      StrLen $2 ";$INSTDIR"
      StrCpy $3 $1 "" -$2
      ${If} $3 == ";$INSTDIR"
        StrCpy $1 $1 -$2
        WriteRegExpandStr HKCU "Environment" "Path" "$1"
      ${EndIf}
    ${EndIf}
  ${EndIf}
SectionEnd