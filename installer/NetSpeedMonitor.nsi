; NetSpeedMonitor 安装/卸载脚本（NSIS 3.x / Modern UI 2）
; 每用户安装，无需管理员权限；目标系统 Windows 10 1809+ / Windows 11 x64

Unicode true

!include "MUI2.nsh"

!define APP_NAME "NetSpeedMonitor"
!define APP_VERSION "1.1.0"
!define APP_EXE "NetSpeedMonitor.exe"
!define APP_PUBLISHER "NetSpeedMonitor"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\NetSpeedMonitor"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "..\dist\NetSpeedMonitor-Setup-${APP_VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\NetSpeedMonitor"
InstallDirRegKey HKCU "Software\NetSpeedMonitor" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 32
BrandingText "${APP_NAME} ${APP_VERSION}"

; 让安装包在资源管理器属性中显示版本信息
VIProductVersion "1.1.0.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} 任务栏网速监测 安装程序"
VIAddVersionKey "FileVersion" "${APP_VERSION}.0"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (C) 2026 ${APP_PUBLISHER}"

; Windows 10/11 高 DPI 与系统版本声明
ManifestDPIAware true
ManifestSupportedOS win10

; ---------------- 界面 ----------------
!define MUI_ICON "app.ico"
!define MUI_UNICON "app.ico"
!define MUI_ABORTWARNING

; 自定义品牌位图（按 3 倍分辨率提供，高 DPI 下缩放依然清晰）
!define MUI_WELCOMEFINISHPAGE_BITMAP "wizard.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "wizard.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "header.bmp"
!define MUI_HEADERIMAGE_RIGHT

!define MUI_WELCOMEPAGE_TITLE "欢迎安装 ${APP_NAME} ${APP_VERSION}"
!define MUI_WELCOMEPAGE_TEXT "轻量的任务栏网速监测小工具：在任务栏托盘左侧实时显示上传、下载速度（约 15 MB 内存）。单击或右键点击网速文字即可设置显示项目、速度单位（自动切换/固定）、多种外观样式与开机自启。本程序按当前用户安装，无需管理员权限。"

!define MUI_COMPONENTSPAGE_TEXT_TOP "选择要安装的组件，取消勾选不需要的项目，然后点击「下一步」。"
!define MUI_FINISHPAGE_TITLE "安装完成"
!define MUI_FINISHPAGE_TEXT "${APP_NAME} ${APP_VERSION} 已安装到您的电脑。$\r$\n$\r$\n启动后，任务栏右侧托盘区域会出现实时网速；再次运行安装包可覆盖升级，也可以在「设置 → 应用 → 已安装的应用」中卸载。"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_FUNCTION "LaunchAfterInstall"
!define MUI_FINISHPAGE_RUN_TEXT "立即运行 ${APP_NAME}（在任务栏显示网速）"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"

Function LaunchAfterInstall
    ; 通过 Shell 打开，兼容不同的安装路径与工作目录
    ExecShell "open" "$INSTDIR\${APP_EXE}"
FunctionEnd

; ---------------- 安装组件 ----------------
Section "主程序（必需）" SecMain
    SectionIn RO
    ; 先结束正在运行的旧实例，便于覆盖文件
    nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "${APP_EXE}"'

    SetOutPath "$INSTDIR"
    File "payload\${APP_EXE}"
    File "app.ico"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    WriteRegStr HKCU "Software\NetSpeedMonitor" "InstallDir" "$INSTDIR"

    ; 开始菜单快捷方式（始终创建）
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\app.ico" 0
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0

    ; 控制面板 / 设置中的卸载信息
    WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP_NAME} — 任务栏网速监测"
    WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${APP_PUBLISHER}"
    WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\app.ico"
    WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
    WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" 800
SectionEnd

Section "开机自动启动" SecAuto
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}" '"$INSTDIR\${APP_EXE}"'
SectionEnd

Section "创建桌面快捷方式" SecDesktop
    CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\app.ico" 0
SectionEnd

; 组件说明
LangString DESC_SecMain ${LANG_SIMPCHINESE} "常驻任务栏托盘的实时网速监测程序（必需）。约 320 KB，无需 .NET / Python 运行库。"
LangString DESC_SecAuto ${LANG_SIMPCHINESE} "登录 Windows 后自动启动；安装后也可以在网速文字的菜单中随时开关。"
LangString DESC_SecDesktop ${LANG_SIMPCHINESE} "在桌面创建快捷方式。开始菜单快捷方式与卸载入口会自动创建。"
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
    !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} $(DESC_SecMain)
    !insertmacro MUI_DESCRIPTION_TEXT ${SecAuto} $(DESC_SecAuto)
    !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_SecDesktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; ---------------- 卸载 ----------------
Section "Uninstall"
    ; 结束正在运行的实例
    nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "${APP_EXE}"'

    ; 快捷方式
    Delete "$DESKTOP\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"

    ; 注册表：自启项、卸载项、用户设置
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}"
    DeleteRegKey HKCU "${UNINST_KEY}"
    DeleteRegKey HKCU "Software\NetSpeedMonitor"

    ; 程序文件
    Delete "$INSTDIR\${APP_EXE}"
    Delete "$INSTDIR\app.ico"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"
SectionEnd
