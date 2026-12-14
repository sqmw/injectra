# M-005 Windows 大规模桌面应用正式 CLI 普查报告（T-098）

日期：2026-12-14。任务：[T-098@v1](../TODO.md#t-098) / 里程碑：[M-005](../TODO.md#m-005)，决策边界见 [D-018](../DECISIONS.md#d-018) 与 [M-005 规划](../plans/milestone-5-windows-breadth-and-core-closure.md)。

## 实测环境与隔离保护边界

- **目标主机**：Lenovo Windows（`DESKTOP-F4B6E6C`，`win32 x64`，`rustc 1.96.1`）。
- **验证二进制**：对应 macOS 本地提交 `e65b0d7`（包含 `3697fd8` 三项 `O(1)` 通用核心修复）同步至仓库外目录 `D:\exe\injectra-validation-20261112` 编译的 `injectra.exe`（工作树构建，Windows 全量检查 `cargo build`/`clippy`/`test` 与 `node` 测试全绿）。
- **交互会话与实例隔离**：所有非运行态 GUI 启动均通过临时计划任务（`-LogonType Interactive -RunLevel Limited`）在用户交互桌面会话（Session 2）拉起并附带独立 `--user-data-dir` / `-profile` / `WEBVIEW2_USER_DATA_FOLDER`，单实例测试结束后仅注销该临时任务并清理本次新产生 PID。
- **既有进程保护**：所有既有基础设施与系统驻留进程（`clash-verge`、`clash-verge-service`、`verge-mihomo`、`portbraid`、`syncthing`、`AweSun`、`RustDesk`、`codex`、`exitanchor-background`、`desk_tidy_sticky`、`lan-clipboard`）与用户已运行桌面应用全程保持未触碰；Wave 1 与 Wave 2 全部收尾审计均核实 `Injectra-*` 残留计划任务数为 `0`、Wave 2 测试残留进程数为 `0`。
- **正式 CLI 验收口径**：全程使用 `injectra.exe --machine`（无实验脚本、无跨机控制端）。对可连接目标统一执行 `apply`（`html_mode="dom"`）→ `list`（核对 `nodes=2, cleanups=1`）→ `eval`（点击回执 `clicks="1"` 与计算样式 `rgb(22, 44, 66)`）→ 同 ID `apply` 更新（`status="updated"`）→ `remove` → 再次 `list`（`bundles=[]`）。
- **仓库外工件目录**：
  - Wave 1 与复测：`D:\exe\injectra-validation-20261112\cache\runs\m5-win-census-wave1\`（`readonly-inventory.json`、`wave1-results.json`、`wave1-retest.json`）
  - Wave 2：`D:\exe\injectra-validation-20261112\cache\runs\m5-win-census-wave2\`（`install-manifest.json`、`wave2-inventory.json`、`wave2-results.json`）

## 总体统计与按引擎家族汇总

两波合计盘点 **65** 项 Windows 桌面应用样本（Wave 1 存量 **45** 项 + Wave 2 `winget` 新增候选 **20** 项）：
- **Wave 1（45 项存量）**：16 项因处于运行状态/受保护基础设施而只读保留；29 项非运行隔离实测中 **19 项完整通过正式 CLI**（含 3 项核心修复后复测新增通过 5 项），另 1 项（`Figma`）在 `cdp-no-page` 下完成零胶水 `session attach-v8 --pid` 调度验证，2 项 `native-pre-webview`，2 项 `exited-before-cdp`，4 项其余 `cdp-no-page`，1 项 `inspect-unsupported`。
- **Wave 2（20 项 `winget` 候选）**：12 项完成安装与正式扫测，8 项在 `winget` 安装阶段失败（其中 7 项 GitHub/CDN 大包下载触及脚本 300 秒单包超时，1 项 `Spotify` 因 SSH 管理员上下文拒绝安装退出码 `2316632150`）。在已安装并实测的 12 项中：**8 项完整通过正式 CLI**、1 项 `partial-formal-cli`（`Hoppscotch` 初始页跳转）、1 项 `apply-failed`（`LibreWolf` 系统页权限报错）、1 项 `native-pre-webview`（`Telegram` 登录壳）、1 项 `inspect-unsupported`（`Zed` 原生 UI 准确拒收）。
- **两波合计可隔离实测项（41 项 = Wave 1 非保留 29 + Wave 2 已装 12）**：**27 项完整通过正式 CLI**（剔除 2 项原生/残余程序准确拒收 `WXWork` 与 `Zed` 后为 `27/39`）；其中首次跨多款真实 Tauri/WebView2 与 Gecko 衍生浏览器在 Windows 端端到端打通正式 CLI 全链路。

| 引擎 / 宿主家族 | 样本来源范围 | 完整通过（`passed-formal-cli`） | 其他可测/部分/未通结果 | 保留或未安装 |
| --- | --- | --- | --- | --- |
| Electron（Chromium） | W1 23 实测 + 6 保留；W2 3 已装 + 6 未装完 | **20**（W1 `17` + W2 `3`：`VSCode`、`CherryStudio`、`Notesnook`） | `6`（W1：`Figma` 仅 V8 分派通过、`QQ` 双主进程拒猜选、`CocosCreator` 无工程、`BaiduNetdisk` 原生前壳、`Claude`/`Youku` 退出） | W1 `6` 保留；W2 `6` 安装超时 |
| WebView2 / Tauri（`system-webview`） | W1 2 实测 + 5 保留；W2 5 Tauri + `Telegram` 已装 | **6**（W1 `2`：`CockpitTools`、`CodexSwitcher`；W2 `4`：`Yaak`、`Pot`、`Readest`、`CCSwitch`） | `2`（W2：`Hoppscotch` `partial-formal-cli` 首屏跳转、`Telegram` `native-pre-webview`） | W1 `5` 保留 |
| Gecko（`xul.dll` / `gecko-bidi`） | W1 2 实测 + 1 保留；W2 2 已装 | **1**（W2 `1`：`ZenBrowser`） | `3`（W2 `LibreWolf` `apply-failed` `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1`；W1 `Thunderbird`/`Zotero` `cdp-no-page`） | W1 `1` 保留 |
| CEF（`libcef.dll`） | W1 1 实测 + 1 保留；W2 2 未装完 | **0** | `1`（W1 `WeCom` `native-pre-webview`） | W1 `1` 保留；W2 `2` 安装失败 |
| 原生控件 / 非标准或不可识别目录 | W1 1 实测 + 3 保留；W2 1 已装 | — | `2` 准确拒收 `inspect-unsupported`（W1 `WXWork` 残余升级器目录、W2 `Zed` 原生 GPUI） | W1 `3` 保留（含大包未覆盖 `Chrome`/`Doubao`） |

## 普查驱动的三项通用核心修复（提交 `3697fd8`）实效验证

在 Wave 1 首轮基线之后、复测与 Wave 2 之前，针对首轮暴露出的三类 `O(1)` 通用识别与就绪边界完成修复并同轮复验：

1. **静态链接 WebView2 / Tauri UTF-16LE 标记识别（`crates/hosts/src/inspect.rs`）**：新增 `EmbeddedBrowserWebView`（UTF-16LE）二进制扫描标记。只读 `inspect-app` 随即把 `Edge`、`ClashVerge`、`CockpitTools`、`CodexSwitcher`、`DeskTidySticky` 与 `LanClipboard` 共 **6** 项由 `Unsupported` 升级识别为 `system-webview` / `webview2`（`webview2-static-loader`），并推动 `CockpitTools`、`CodexSwitcher` 与 Wave 2 多款 Tauri 应用直接通过正式 CLI。
2. **嵌套 PE 合并与 `chrome.dll` 子目录覆盖（`crates/platform-windows/src/lib.rs`）**：将 `collect_pe_files(&root_dir, 4, 1024)` 合并进 `inspect_layout` 的 `component_files`，避免数百 `.pak` 资源文件截断目录列表导致版本子目录下的 `WebView2Loader.dll` / `libcef.dll` 漏检；Wave 1 只读复查同时使 `TencentVideo`（`D:\exe\TencentVideo\QQLive.exe`）由 `Unsupported` 升级识别为 `system-webview` / `webview2`（`WebView2Loader.dll`）。
3. **跨宿主 `DOMContentLoaded` 有界等待（`web/runtime.js`）**：当页面仍处于 `document.readyState === "loading"` 且尚无 `head`/`body` 时，挂载逻辑执行有界 `DOMContentLoaded` 等待（上限 `3000ms`，辅助 `50ms` 轮询）。Wave 1 复测阶段直接让首轮 3 项 `apply-failed` 应用（`Quark`、`TraeSoloCN`、`Xmind`）**3/3 全部转为 `passed-formal-cli`**。

## Wave 1 存量应用实测明细（45 项，含复测更新）

### 完整通过正式 CLI（19 项）

| 应用 | 宿主 / 引擎 | 路线 | 目标页 URL（实测截获） | 说明 |
| --- | --- | --- | --- | --- |
| `Antigravity` | Electron / Chromium | `cdp` | `https://127.0.0.1:62400/` | `pages=3` |
| `Anytype` | Electron / Chromium | `cdp` | `file:///D:/exe/Anytype/resources/app.asar/dist/index.html` | `pages=2`、`pe-asar-integrity` |
| `Bilibili` | Electron / Chromium | `cdp` | `https://bilipc.bilibili.com/index.html` | `pages=1` |
| `CockpitTools` | `system-webview` / `webview2` | `cdp` | `http://tauri.localhost/` | `3697fd8` 复测转通、`webview2-static-loader` |
| `CocosDashboard` | Electron / Chromium | `cdp` | `file:///D:/exe/CocosDashboard/resources/cocos.asar/dashboard-render/static/html/main.html#...` | `pages=1` |
| `CodexSwitcher` | `system-webview` / `webview2` | `cdp` | `http://tauri.localhost/tray.html` | `3697fd8` 复测转通、`pages=2` |
| `Devin` | Electron / Chromium | `cdp` | `vscode-file://vscode-app/d:/exe/Devin/resources/app/out/vs/code/electron-browser/workbench/workbench.html` | `pages=1` |
| `drawio` | Electron / Chromium | `cdp` | `file:///D:/exe/drawio/resources/app.asar/drawio/src/main/webapp/index.html?...` | `pages=1`、`pe-asar-integrity` |
| `Folo` | Electron / Chromium | `cdp` | `app://folo.is/D:/exe/Folo/app-1.17.0/resources/app.asar/dist/renderer/index.html#/timeline/articles/all/pending` | `pe-asar-integrity`、`esm` |
| `Logseq` | Electron / Chromium | `cdp` | `lsp://logseq.com/index.html` | `pages=1`、`pe-asar-integrity` |
| `Mockitt` | Electron / Chromium | `cdp` | `file:///D:/exe/Mockitt/app-1.6.6/resources/app.asar/renderer/tab-bar.html` | `pages=3`、`pe-asar-integrity` |
| `Quark` | Electron / Chromium | `cdp` | `chrome://new-tab-page/` | `3697fd8` 复测转通、`WebView2Loader.dll` 同在目录 |
| `SuperProductivity` | Electron / Chromium | `cdp` | `file:///D:/exe/SuperProductivity/resources/app.asar/.tmp/angular-dist/browser/index.html#/tag/TODAY/tasks` | `pe-asar-integrity` |
| `Trae` | Electron / Chromium | `cdp` | `vscode-file://vscode-app/d:/exe/Trae/resources/app/out/vs/code/electron-browser/setup/setup.html` | `pages=1` |
| `TraeCN` | Electron / Chromium | `cdp` | `file:///D:/exe/TraeCN/resources/app/out/vs/platform/iCubeFloatingChat/electron-main/media/floatingButton.html` | `pages=2` |
| `TraeSoloCN` | Electron / Chromium | `cdp` | `vscode-file://vscode-app/d:/exe/TraeSoloCN/resources/app/out/vs/code/electron-browser/solo/solo-lite.html` | `3697fd8` 复测转通 |
| `WeixinDevTools` | Electron / Chromium | `cdp` | `file:///D:/exe/WeixinDevTools/resources/app.asar/html/electron-entrance.html?...` | `pages=1` |
| `Xmind` | Electron / Chromium | `cdp` | `file:///D:/exe/Xmind/resources/app.asar/static/html/loading.html?_bg=%231f2326` | `3697fd8` 复测转通 |
| `ZCode` | Electron / Chromium | `cdp` | `file:///D:/exe/ZCode/resources/app.asar/out/renderer/index.html?...` | `pe-asar-integrity` |

### 非通过但已隔离运行完成诊断的存量项（10 项）

| 应用 | 状态分类 | 识别宿主 / 路线 | 实测现象与根因 |
| --- | --- | --- | --- |
| `Figma` | `cdp-no-page`（V8 附着已通过） | Electron / `cdp` | 无可用 CDP 页但进程存活（`web_engine_loaded`）；复测以 `INJECTRA_FRIDA_PYTHON` 执行 `session attach-v8 --pid 4512` 返回 `status=0, hooks=3, dispatched=true, certainty=Executed, marker_exists=true` |
| `QQ` | `cdp-no-page` | Electron / `cdp` | `web_engine_loaded` 且 `main_candidates` 为 `2` 个（按 `T-094` 安全边界未自动猜选 PID；`T-088` 已单独验证 `--pid` `attach-v8 --bootstrap-output → dev` 通过） |
| `CocosCreator` | `cdp-no-page` | Electron / `cdp` | `web_ready_cdp` 但裸启无工程参数未弹出编辑器页面 |
| `Thunderbird` | `cdp-no-page` | Gecko / `gecko-bidi` | `web_engine_loaded`（5 个相关进程）；非 Firefox Gecko 衍生客户端不在 `--remote-debugging-port` 暴露 BiDi |
| `Zotero` | `cdp-no-page` | Gecko / `gecko-bidi` | `web_engine_loaded`（8 个相关进程）；同上未在 `--remote-debugging-port` 暴露 BiDi |
| `BaiduNetdisk` | `native-pre-webview` | Electron / `cdp` | 仅打开原生登录壳，`WebView2Loader.dll` 与 `libcef.dll` 尚未进入 Web 页面阶段（需协同登录或延迟等待） |
| `WeCom` | `native-pre-webview` | CEF / `cdp` | 企业微信 CEF 仅打开原生登录窗口（`native_pre_webview`） |
| `Claude` | `exited-before-cdp` | Electron / `cdp` | 原包剥离/拒收外传 `--remote-debugging-port` 启动后退出；需 `prepare` → `dev` 路线 |
| `Youku` | `exited-before-cdp` | Electron（`pe-x86`） / `cdp` | 老架构 32 位包无调试参数或 Widevine 环境未建立即退出 |
| `WXWork` | `inspect-unsupported` | — | 目标路径仅含旧版升级器 `WXWorkUpgrader.exe`，无 Web 运行时组件 |

### 既有保护与运行中用户应用保留项（16 项，均只读跳过启动）

- **系统与防护基础设施（6 项）**：`ChatGPT_running`（Electron）、`ClashVerge`（复测 `inspect-app` 已识别 `webview2-static-loader`）、`DeskTidySticky`（同前 `webview2-static-loader`）、`LanClipboard`（同前 `webview2-static-loader`）、`Doubao_running`（只读 `Unsupported`）、`ExitAnchor`（`Unsupported`）。
- **用户活跃使用中的应用（10 项）**：`Chrome`（只读 `Unsupported`）、`CloudMusic`（CEF）、`Douyin`（Electron `pe-x86`）、`Edge`（复测识别 `webview2-static-loader`）、`Firefox`（Gecko）、`Notion`（Electron `pe-asar-integrity`）、`Qianwen`（Electron）、`TencentVideo`（复测识别 `WebView2Loader.dll`）、`WorkBuddy`（Electron）、`aDrive`（Electron）。

## Wave 2 多引擎扩展候选明细（20 项）

| 应用 (`winget` ID) | 预设引擎类别 | 实测状态 | 实际识别宿主 / 路线 | 目标页 URL 或实测说明 |
| --- | --- | --- | --- | --- |
| `Yaak` (`Yaak.app`) | Tauri / WebView2 | **`passed-formal-cli`** | `system-webview` / `webview2` / `cdp` | `http://tauri.localhost/`（`Yaak App`） |
| `Hoppscotch` (`hoppscotch.Hoppscotch`) | Tauri / WebView2 | **`partial-formal-cli`** | `system-webview` / `webview2` / `cdp` | `http://tauri.localhost/`；`apply1`/`list1`(`nodes=2, cleanups=1`)/`apply2`/`remove`/`list2` 通过，`title="about:blank"` 在 `apply1` 与 `eval` 间发生首屏跳转导致 `eval` 返回 `clicks=null, color=null` |
| `Pot` (`Pylogmon.pot`) | Tauri / WebView2 | **`passed-formal-cli`** | `system-webview` / `webview2` / `cdp` | `https://tauri.localhost/general`（`pages=2`） |
| `Readest` (`chrox.Readest`) | Tauri / WebView2 | **`passed-formal-cli`** | `system-webview` / `webview2` / `cdp` | `http://tauri.localhost/` |
| `CCSwitch` (`farion1231.CC-Switch`) | Tauri / WebView2 | **`passed-formal-cli`** | `system-webview` / `webview2` / `cdp` | `http://tauri.localhost/`（`Claude Code 供应商切换器`） |
| `VSCode` (`Microsoft.VisualStudioCode`) | Electron | **`passed-formal-cli`** | `electron` / `chromium` / `cdp` | `vscode-file://vscode-app/d:/exe/apps/VSCode/b26542a094/resources/app/out/vs/code/electron-browser/workbench/workbench.html` |
| `CherryStudio` (`kangfenmao.CherryStudio`) | Electron | **`passed-formal-cli`** | `electron` / `chromium` / `cdp` | `file:///.../Cherry%20Studio/resources/app.asar/out/renderer/windows/main/index.html`（含 `pe-asar-integrity`、`electron-fuse`） |
| `Notesnook` (`Streetwriters.Notesnook`) | Electron | **`passed-formal-cli`** | `electron` / `chromium` / `cdp` | `https://app.notesnook.com/signup`（含 `pe-asar-integrity`、`electron-fuse`） |
| `ZenBrowser` (`Zen-Team.Zen-Browser`) | Gecko | **`passed-formal-cli`** | `gecko` / `gecko` / `gecko-bidi` | `about:blank`；Windows 交互桌面首个非 Firefox Gecko 衍生浏览器正式 CLI 全链路通过 |
| `LibreWolf` (`LibreWolf.LibreWolf`) | Gecko | **`apply-failed`** | `gecko` / `gecko` / `gecko-bidi` | 默认进入 `about:home`，BiDi 确定性返回 `BiDi unsupported operation: System access is required. Start LibreWolf with the "MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1" environment variable set to enable it.` |
| `Zed` (`ZedIndustries.Zed`) | 原生控件对照 | **`inspect-unsupported`** | — | 原生 GPU/Rust 渲染器无 Web 视图组件，准确拒收（零误报） |
| `Telegram` (`Telegram.TelegramDesktop`) | 原生控件 / 混合 WebView2 | **`native-pre-webview`** | `system-webview` / `webview2` / `cdp` | `Telegram.exe` 实际静态链接了 WebView2（用于内置网页/小程序），启动后仅展示 Qt 原生登录界面，准确识别为 `native_pre_webview` |
| `Spotify` (`Spotify.Spotify`) | CEF | `install-failed` | — | 安装包退出码 `2316632150`（`The installer cannot be run from an administrator context.`） |
| `Obsidian` (`Obsidian.Obsidian`) | Electron | `install-failed` | — | `winget` 下载 `Obsidian-1.15.1.exe` 触及脚本 300s 单包超时 |
| `Bruno` (`Bruno.Bruno`) | Electron | `install-failed` | — | `winget` 下载 `bruno_4.4.0_x64_win.exe` 触及 300s 超时 |
| `Joplin` (`Joplin.Joplin`) | Electron | `install-failed` | — | `winget` 下载 `Joplin-Setup-3.7.24.exe` 触及 300s 超时 |
| `SiYuan` (`B3log.SiYuan`) | Electron | `install-failed` | — | `winget` 下载 `siyuan-3.9.0-win.exe` 触及 300s 超时 |
| `AFFiNE` (`ToEverything.AFFiNE`) | Electron | `install-failed` | — | `winget` 下载 `affine-0.27.4-stable-windows-x64.nsis.exe` 触及 300s 超时 |
| `Element` (`Element.Element`) | Electron | `install-failed` | — | `winget` 下载 `Element Setup 1.12.36.exe` 触及 300s 超时 |
| `OBSStudio` (`OBSProject.OBSStudio`) | CEF 混合 | `install-failed` | — | `winget` 下载 `OBS-Studio-33.0.3-Windows-x64-Installer.exe` 触及 300s 超时 |

## 暴露出的通用核心缺口（输入 T-099 / T-100 与可选协同复测）

1. **延迟 WebView 与跨导航预载缺口（直接输入 [T-099](../TODO.md#t-099)）**：
   - `BaiduNetdisk`、`WeCom` 与 `Telegram` 在登录前保持原生壳窗口（`native_pre_webview`），仅靠即时轮询无页可连；
   - `Hoppscotch` 在 `about:blank` → 正式路由跳转瞬间发生脚本丢失，证明 `T-099` 需要协议层有界等待 + 文档初始化预载（CDP `Page.addScriptToEvaluateOnNewDocument` + `Target.setAutoAttach`、BiDi `script.addPreloadScript`）。
2. **Gecko `about:home` / 特权系统页策略缺口（可直接纳入 [T-099](../TODO.md#t-099)）**：`LibreWolf` 首次开启的 `about:home` 被 Gecko BiDi 以缺少 `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1` 拒绝，`launch-plan` / `gecko-bidi` 需评估特权环境变量或非受限标签页策略；同时 `Thunderbird`/`Zotero` 证明部分桌面 Gecko 衍生程序不在 `--remote-debugging-port` 暴露 BiDi。
3. **特大型 Chromium DLL 静态扫描上限与组件层桥接（输入后续盘点 / [T-100](../TODO.md#t-100)）**：Wave 1 中 `Chrome` 与 `Doubao_running` 只读 `inspect-app` 仍报 `Unsupported`，需核实超大体量 `chrome.dll` 二进制扫描上限是否截断了标记匹配；另 `Claude`、`WeCom`、`BaiduNetdisk` 与 `QQ` 分别验证了需走 `prepare`/`dev`、协同登录或免重启组件层探测（`T-100`）的边界。
4. **可由用户协同解锁的待测范围**：
   - 登录依赖项：`BaiduNetdisk`、`WeCom`、`Telegram`、`CocosCreator`（打开任意项目）。
   - 关闭后即可隔离实测的用户活跃项：`Chrome`、`Edge`、`Firefox`、`Notion`、`CloudMusic`、`Douyin`、`Qianwen`、`TencentVideo`、`WorkBuddy`、`aDrive`。
   - 需普通权限重装的 CEF 样本：`Spotify`（非管理员任务安装）及网络平稳时可补装的 CEF/Electron 候选（`OBSStudio`、`Obsidian`、`Bruno` 等）。

## T-099 运行期修复后 Windows 回归摘要

2026-12-14 在不修改既有 Wave 1 / Wave 2 历史明细的前提下，针对上节暴露出的第 1–3 类核心缺口在联想 Windows 完成 [T-099](../TODO.md#t-099) 实机闭环回归（汇总边界见 [兼容性总表](../compatibility/current-matrix.md) 与 [T-099 归档](../archive/T-099.md#t-099)）：

- **`Chrome` / `Doubao`（大体积 Chromium DLL）**：静态 UTF-16LE `DevToolsActivePort` 标记与流式扫库生效，两者均识别为 `custom-chromium`（`chrome.dll` / `Doubao.dll`）；另记录 `Doubao` 目录启发式当前选中 `User Data\update_data\update.exe` 为 `executable` 的待改进观察。
- **`LibreWolf`（Gecko 系统页访问）**：`launch-plan` 自动注入 `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1` 后，`about:home` 整组 `apply`/`list`/`eval`/`remove` 通过；`Zen Browser` 完成 `gecko-bidi` 跨导航 `preload` 全通过。
- **`Hoppscotch` & `Quark`（闪屏交接与跨导航预载）**：`Hoppscotch` 在 `about:blank` 瞬时目标销毁时严格保真 `Certainty::Unknown`，而在 `http://app.hoppscotch/` 主页通过重加载 `preload` 与 `auto_attached=2`；`Quark` 通过 `session wait --stage web-ready-cdp` 与跨导航 `preload` 全通过。
- **留待 [T-100](../TODO.md#t-100)**：`BaiduNetdisk`、`WeCom`、`Telegram`、`CocosCreator` 等需登录/工程触发的延迟 WebView，以及活跃/免重启场景下 WebView2/CEF 组件层桥接探针仍留待阶段 3 收口。

## T-100 组件层桥接与 M-005 收口回归摘要

2026-12-14 完成阶段 3 收口（决策见 [D-019](../DECISIONS.md#d-019)，完整记录见 [T-100 归档](../archive/T-100.md#t-100)）：

- **Stage 1 核心修复与 CEF 定界**：`gecko-bidi` 连接超时清理与 `platform-windows::select_executable`（`Doubao` 只读 `inspect-app` 修正为 `Application\Doubao.exe`）已在联想 Windows 实证通过；`P-001` Track C 对 `LeAppStore`、`PCManager`、`Ready For Assistant`、`BaiduNetdisk`、`CloudMusic`、`WeCom` 共 6 份实装 `libcef.dll` 完成导出审计，确认均依赖 `cef_api_hash` 且无全局创建后浏览器枚举导出，故不建 CEF 后接入后端。
- **WebView2 COM 免重启正式入核（`crates/webview2`，`1e29bbe`）**：通过冻结 `IID_ICoreWebView2` 与 PE `.pdata` 边界动态定位（适配 `/GR-` 剥离 RTTI 的 `EmbeddedBrowserWebView.dll`）及 UI 线程安全投递，在未开启 CDP 调试口的运行中 `pot.exe`（双视图）与 `hoppscotch-desktop.exe` 上通过正式 CLI `--backend webview2 --app` 全链路注入/更新/求值/失配拒绝/移除与宿主存活复测。
- **诚实边界与留存可选跟进**：`crates/webview2` 当前限定 Windows x64 且仅声明 `PAGE_EVALUATE`；另原记录中依赖账号登录或工程打开触发视图的客户端（如 `BaiduNetdisk`、`WeCom`、`Telegram`、`CocosCreator` 等）在本轮无人值守自动化闭环中未触发强行登录，待用户交互登录后可按需使用既有正式 CLI/预载能力复核。
