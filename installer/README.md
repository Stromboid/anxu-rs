# 案序 (Anxu) Windows 安装包（NSIS）

用 NSIS 3.x（Modern UI 2）编译的 setup.exe。

## 构建

前置：NSIS 3.13（`winget install NSIS.NSIS`），`dist\anxu-0.1.0-win-x64\` 里要有 4 个文件：
`anxu.exe`、`anxu-tui.exe`、`README.md`、`LICENSE`。

```powershell
cd installer
& "C:\Program Files (x86)\NSIS\makensis.exe" /INPUTCHARSET UTF8 installer.nsi
```

产物：`dist\anxu-0.1.0-win-x64-setup.exe`（约 8.6 MB）。

## 安装包做了什么

- 向导：欢迎 → 安装目录 → 安装 → 完成（简体中文 / 英文，默认界面语言随系统）
- 默认装到 `%LOCALAPPDATA%\Programs\anxu`（**每用户安装，不需要管理员**），可改目录
- 开始菜单「案序 (Anxu)」：案序 TUI / 案序 CLI / 卸载 案序 / README
- 桌面快捷方式：案序 (Anxu).lnk → anxu-tui.exe
- 控制面板「应用和功能」卸载项：HKCU\...\Uninstall\Anxu
- 用户 PATH 追加安装目录（安装时检测末尾是否已有），卸载时移除
- 卸载器：`$INSTDIR\Uninstall.exe`，删除文件 / 快捷方式 / 注册表 / PATH 项

## 静默安装

```powershell
anxu-0.1.0-win-x64-setup.exe /S                # 装到默认目录
anxu-0.1.0-win-x64-setup.exe /S /D=C:\Tools\anxu   # 自定义目录（/D 必须最后、不加引号）
"%LOCALAPPDATA%\Programs\anxu\Uninstall.exe" /S  # 静默卸载
```

## 已验证（2026-12-20，Windows）

- `/S` 安装 exit 0 → 5 个文件到位，`anxu.exe --version` = 0.1.0，`anxu-tui.exe --version` = 0.1.0
- 注册表 HKCU\Software\Anxu + Uninstall\Anxu 写入；开始菜单 4 个 .lnk；桌面 .lnk；PATH 末尾追加
- `/S` 卸载 exit 0 → 目录、注册表、快捷方式、PATH 项全部复原
- setup.exe 版本信息：ProductName 案序 (Anxu)、FileVersion 0.1.0