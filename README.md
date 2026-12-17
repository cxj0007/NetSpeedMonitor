# NetSpeedMonitor — Windows 11 任务栏网速监测

用 Rust 写的轻量任务栏网速挂件：实时上传 / 下载速度直接显示在 Windows 11 任务栏系统托盘左侧，无边框、无后台服务、无需 .NET / Python 运行库，单文件 exe 约 320 KB，常驻内存约 15 MB。支持 8 套配色主题、深浅明暗、双行 / 单行排版、半透明卡片背景、三档字号与自动切换速度单位。

![效果预览](preview.png)

## 下载与安装

`dist\` 目录下提供两种分发形式，**其他电脑也能直接运行**（仅依赖系统 DLL，Windows 10 1809+ / Windows 11 x64 均可用）：

| 文件 | 说明 |
| --- | --- |
| `NetSpeedMonitor-Setup-1.1.0.exe` | **安装包**（推荐，约 300 KB）。双击后按向导安装，带品牌化界面、组件选择、安装目录选择、完成页一键启动 |
| `NetSpeedMonitor-Portable-1.1.0.zip` | 便携版压缩包。解压后直接双击 `NetSpeedMonitor.exe` 即可，不写安装信息 |

### 安装包做了什么

- **按当前用户安装**到 `%LOCALAPPDATA%\Programs\NetSpeedMonitor`，无需管理员权限，不会弹 UAC。
- 写入程序文件 `NetSpeedMonitor.exe`、图标 `app.ico` 与卸载程序 `Uninstall.exe`。
- 可选组件（默认勾选）：**开机自动启动**（写 `HKCU\...\Run`）、**创建桌面快捷方式**；开始菜单 `NetSpeedMonitor` 文件夹（主程序 + 卸载快捷方式）始终创建。
- 在「设置 → 应用 → 已安装的应用」注册卸载信息（`HKCU\...\Uninstall\NetSpeedMonitor`，含版本、发布者、图标、静默卸载命令）。
- 安装前会自动结束正在运行的旧实例，因此**再次运行安装包即可覆盖升级**（旧版本的用户设置会保留）。
- 安装完成页勾选「立即运行 NetSpeedMonitor」可直接启动。
- 卸载入口：设置 → 应用 → 已安装的应用 → NetSpeedMonitor，或开始菜单里的「卸载 NetSpeedMonitor」。卸载会删除程序文件、快捷方式、自启项、卸载信息与用户设置。
- 支持静默安装 / 卸载：`NetSpeedMonitor-Setup-1.1.0.exe /S`、`Uninstall.exe /S`。
- 安装包为单个 exe，未做代码签名；首次运行若出现 SmartScreen 提示，点击「更多信息 → 仍要运行」即可。

## 使用

安装并启动后，任务栏托盘区域（`^` 展开箭头左侧）会出现两行小字，上行上传、下行下载：

```
↑ 0.12 MB/s
↓ 2.19 MB/s
```

默认单位是**自动切换**：达到 1 MB/s 用 `MB/s`，不到 1 MB/s 用 `KB/s`（达到 1 GB/s 时用 `GB/s`）。箭头为强调色，数值为主文字色并右对齐，单位弱化为次要灰色，整体宽度固定不随数字跳动。

- **单击或右键单击网速文字**：弹出设置菜单
- 再次运行 exe 不会重复启动（单实例互斥）
- 想让它开机自启：右键菜单里勾选「开机自动启动」，或在安装时勾选对应组件

### 菜单功能

| 菜单 | 说明 |
| --- | --- |
| 显示项目 | 上传 + 下载（上下两行）/ 仅上传 / 仅下载 |
| 速度单位 | **自动切换**（默认，≥1 MB/s 用 `MB/s`，否则用 `KB/s`，≥1 GB/s 用 `GB/s`）/ 固定 `KB/s` / 固定 `MB/s` / 固定 `GB/s`。固定单位后不再随速度大小跳变单位，空闲时显示如 `0.00 MB/s` |
| 监测网卡 | 自动（汇总所有活动物理网卡，排除回环、隧道、VPN/虚拟网卡与重复的 WFP/QoS 过滤层），也可手动指定某一块网卡 |
| 外观样式 → 配色主题 | 8 套配色：**经典 / 霓虹 / 森林 / 暖阳 / 樱花 / 极光 / 赛博 / 极简**，每套都包含深色与浅色两种变体 |
| 外观样式 → 明暗模式 | 跟随系统（读取任务栏深浅色）/ 深色 / 浅色 |
| 外观样式 → 排版布局 | 上下双行（上传在上、下载在下）/ 左右单行（`↑ 上传  ↓ 下载` 并排） |
| 外观样式 → 背景 | 透明（直接叠在任务栏上）/ 半透明卡片（胶囊形圆角底 + 细描边，颜色随主题配色变化） |
| 外观样式 → 字号 | 小 / 标准（默认）/ 大（分别为任务栏高度的 21.5% / 24.5% / 28.5%，自动适配高 DPI） |
| 外观样式 → 符号 | 箭头 `↑ ↓` / 三角 `▲ ▼` / 无符号（只显示数值与单位） |
| 开机自动启动 | 写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\NetSpeedMonitor`，删除即取消 |
| 退出 | 退出程序 |

设置会保存在注册表 `HKCU\Software\NetSpeedMonitor`（`Mode`、`Unit`、`Theme`、`Palette`、`Layout`、`Backdrop`、`FontSize`、`ArrowStyle`、`Interface`、`InstallDir`），下次启动自动恢复。

## 实现要点

- **纯 Rust + Win32 API（零第三方 crate）**：`#[link]` 直接绑定 user32 / gdi32 / advapi32 / iphlpapi；GDI+ 通过 `LoadLibrary` + `GetProcAddress` 动态加载；导入表只含系统 DLL（`msvcrt`、`user32`、`gdi32`、`iphlpapi`、`advapi32` 等），可单文件拷贝到任意 Win10/11 x64 电脑运行。
- **嵌入式显示**：`WS_POPUP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE` 分层窗口，用 `UpdateLayeredWindow` 做逐像素透明抗锯齿文字（`AntiAliasGridFit` 让小字号更锐利），看起来就是直接画在任务栏上；字号随任务栏高度与「小 / 标准 / 大」档位缩放（150% 缩放 72px 任务栏 → 标准 18px）；每次刷新重新置顶（`HWND_TOPMOST`），避免被任务栏抢回最上层。不占任务栏按钮，也不抢焦点。
- **排版与外观**：数值列按参考宽度固定并右对齐（像仪表盘一样不抖动），符号单独用粗体字体平衡视觉重量，所有边距、行距、列宽随字号等比缩放；支持上下双行 / 左右单行两种排版、8 套配色 × 深色 / 浅色变体。半透明卡片背景通过 GDI+ 图形路径（`GdipCreatePath` / `GdipAddPathArc` / `GdipFillPath` / `GdipDrawPath`）绘制胶囊圆角底与 1px 描边，与文字一起合成到分层窗口中。
- **自动切换单位**：`≥1 GB/s` 显示 `GB/s`，`≥1 MB/s` 显示 `MB/s`，其余显示 `KB/s`（不再用 `B/s`）；数值按大小自动保留 0–2 位小数，列宽以参考文本固定，切换单位时不会左右跳动。
- **自动贴靠**：`FindWindow("Shell_TrayWnd")` 取任务栏矩形，`FindWindowEx(..., "TrayNotifyWnd")` 取系统托盘区域，贴在托盘左侧并与任务栏垂直居中；跟随 DPI（Per-Monitor V2）与任务栏尺寸变化。
- **流量采集**：`GetIfTable2` 读取 64 位 `InOctets / OutOctets`（按 Windows SDK `MIB_IF_ROW2` 布局偏移解析，包含 `InUcastOctets/...` 等新增字段），每秒采样一次，按真实时间差计算速率；带计数器重置 / 网卡切换保护。
- **安装包**：使用便携版 NSIS 3.10 + Modern UI 2 编译（`installer/NetSpeedMonitor.nsi`）；图标 `app.ico` 与欢迎页 / 页眉位图 `wizard.bmp`、`header.bmp` 均由 Python 脚本按 3 倍分辨率程序化生成（`make_icon.py`、`make_branding.py`），高 DPI 下依然清晰。
- **贴心细节**：任务栏自动隐藏（只剩极窄边缘）时自动隐藏挂件；前台是全屏应用时自动隐藏；退出或失去活动网卡不崩溃；字体按任务栏高度自适应。

## 从源码构建

环境：Rust 工具链（`x86_64-pc-windows-gnu` 或 `msvc` 均可，无需额外依赖）；重新打包需要 NSIS 3.x（`makensis.exe`）。

```bash
# 1. 编译主程序
cargo build --release
copy target\release\NetSpeedMonitor.exe NetSpeedMonitor.exe

# 2. 更新安装包载荷并编译安装包
copy NetSpeedMonitor.exe installer\payload\NetSpeedMonitor.exe
cd installer
python make_icon.py        # 生成 app.ico
python make_branding.py    # 生成 wizard.bmp / header.bmp
makensis NetSpeedMonitor.nsi
# 产物：dist\NetSpeedMonitor-Setup-1.1.0.exe
```

## 目录结构

```
NetSpeedMonitor/
├─ dist/
│  ├─ NetSpeedMonitor-Setup-1.1.0.exe     # 安装包（分发用）
│  └─ NetSpeedMonitor-Portable-1.1.0.zip  # 便携版（分发用）
├─ installer/
│  ├─ NetSpeedMonitor.nsi                 # NSIS 安装 / 卸载脚本
│  ├─ make_icon.py / make_branding.py     # 图标与品牌位图生成脚本
│  ├─ app.ico / wizard.bmp / header.bmp   # 生成的图标与位图
│  └─ payload/NetSpeedMonitor.exe         # 安装包内嵌的主程序
├─ NetSpeedMonitor.exe                    # 主程序（开发版，可直接运行）
├─ preview.png                            # 效果预览
├─ Cargo.toml
├─ Cargo.lock
├─ README.md
└─ src/main.rs                            # 全部源码
```

## 已知说明

- 仅挂靠**主显示器**的任务栏；副屏任务栏不显示。
- 配色主题的「深色 / 浅色」是配色变体：深色变体为深色任务栏设计（浅色文字），浅色变体为浅色任务栏设计（深色文字）；「跟随系统」会自动选用与当前任务栏匹配的变体。
- 旧版本（1.0.x）保存的 `Unit = 2`（固定 MB/s）在升级后会保持不变，可在右键菜单「速度单位 → 自动切换（按速度）」中切换；新安装默认使用自动切换。
- Win11 的「任务栏对齐方式」无论是居中还是靠左都可以，挂件始终贴在系统托盘左侧。
- 安装包与主程序均未做代码签名，首次运行可能被 SmartScreen 提示「更多信息 → 仍要运行」。
- 若开启「自动隐藏任务栏」，挂件会随任务栏一起隐藏 / 出现。
