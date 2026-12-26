# Web 桌面架构接入机制与控制层基线

本文件为 [M-002 阶段 3](../plans/milestone-2-core-engine.md) 与 [T-085](../TODO.md#t-085) 的跨平台架构调研基线，记录 macOS 与 Windows 下主流 Web 桌面宿主在运行期（runtime）和运行前（pre-runtime）两类控制面上的可核验机制、前置条件、核心 crate 映射及明确的 `Unsupported` 边界。

## 核心判据：控制层而非磁盘 JS 文件

判断一款 Web 桌面应用是否具备通用注入入口，依据两条独立维度：

1. **运行期协议／进程控制面（Runtime）**：宿主进程是否暴露受控页面调试协议（如回环 CDP），或允许在保持安全边界的前提下通过受控运行时桥接访问页面求值接口（如 macOS `FridaGadget` → V8/WKWebView，或 Windows MSVC V8 事件泵派发 → Bootstrap）。
2. **运行前磁盘控制层（Pre-runtime）**：在宿主启动到创建 `WebContents` / `WebView` 之间，是否存在宿主按公开模块契约加载的磁盘入口（如 Electron `package.json` 的 `main`），且派生副本在保持入口语义、归档完整性与平台签名策略后仍能正常启动。磁盘上存在静态前端 `.js` 文件本身不构成可执行控制层。

## 主流架构跨平台对比

| 架构 | macOS 结构与控制面 | Windows 结构与控制面 | 正式主路线 | Pre-runtime 边界 |
| --- | --- | --- | --- | --- |
| **Electron** | `.app/Contents/Frameworks/Electron Framework.framework`（`com.github.Electron.framework`），资源位于 `Contents/Resources/app[.asar]`；`Info.plist` 存 `ElectronAsarIntegrity`，41+ 框架二进制含 34 字节 Fuse 摘要槽；`CodeResources` 封存资源；解码 Electron Fuse v1 位（`asar-integrity`、`only-load-asar`、`inspect-disabled`） | 主目录或版本子目录（如 `app-<ver>/`、`versions/<ver>/`）含主 `.exe`/宿主 `.dll` 与 `resources/app[.asar]`；解码 Electron Fuse v1 位与 PE 资源 `INTEGRITY` / `ELECTRONASAR` 校验 ASAR 头摘要；可能含包内 Junction | Runtime：`cdp`；macOS 可选 `electron-gadget`（需导出 `_ZN2v811HandleScopeC1EPNS_7IsolateE` 且签名允许）；Windows 可选 `windows-v8` 附加派发至 Bootstrap。<br>Pre-runtime：`prepare` / `dev` → `BootstrapBackend` | 支持目录、`app.asar`、目录内嵌套 `.asar` 及 CommonJS（`cjs-insert`、`main-delegate`）与 ESM（`esm-delegate`）。拒绝 `.jsc` 字节码、自定义加壳与无法保持签名/容器权限的原包 |
| **QtWebEngine** | `Contents/Frameworks/QtWebEngineCore.framework` 或 PyQt6/PySide6 嵌套目录中的 `Qt*WebEngineCore*` 框架/动态库（支持 `.app/Contents/MacOS/<sub-exe>` 上溯与有界递归扫描） | `Qt5WebEngineCore.dll` / `Qt6WebEngineCore.dll`（深层目录扫描与零 `unsafe` PE Import/Delay-Import 表检测，过滤 `qtwebengineprocess.exe` 辅助进程） | Runtime：环境变量 `QTWEBENGINE_REMOTE_DEBUGGING=127.0.0.1:<port>` + `QTWEBENGINE_CHROMIUM_FLAGS=--remote-allow-origins=*` → `cdp`（不向 Qt/Python 主程序传 `--user-data-dir` argv） | **不支持 pre-runtime 改包**：不修改 Qt 原生二进制或打包资源，优先走环境变量激活的回环 CDP 与运行中端口复用 |
| **Tauri（v1 / v2）与系统 WebView** | 链接系统 `WebKit.framework`（`WKWebView`）；生产包通常将前端压缩编译进原生 Mach-O 只读段 | 携带或经 PE Import/Delay-Import 链接 `WebView2Loader.dll`（Edge WebView2）；生产包通常将前端压缩编译进原生 PE 只读段 | Windows：`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 开启回环 `cdp`，或免重启组件层 `--backend webview2`（非侵入式 `WH_CALLWNDPROC` + `WM_NULL` 同步屏障按 STA 线程编组、多接口 COM 聚类过滤与真实 `get_DocumentTitle`，已在自有 Win32、WinForms 与纯 WPF 三类宿主全通；WinUI 3 具备窗口桥接发现但待安装 SDK 后实测）。<br>macOS：`webkit` Gadget 路由（要求 `codesign` 允许动态库加载；未开放调试/动态库授权的普通商业 Hardened Runtime 包按 [D-030](../DECISIONS.md#d-030) 固化为 OS 安全墙边界，详见 [WebKit 说明](../webkit-backend.md)） | **不支持 pre-runtime 改包**：不修改原生二进制只读数据段或提取重打包自定义协议资源 |
| **CEF / JCEF** | `Contents/Frameworks/Chromium Embedded Framework.framework`（`org.cef.framework`）及嵌套 `Contents/jbr/` `libjcef.dylib`（JCEF） | 携带或经 PE Import/Delay-Import 链接原生 `libcef.dll` / `jcef.dll` / `jcef_helper.exe`（支持 `bin/` 启动器上溯兄弟 `jbr`/`jre`/`runtime` 及深度 ≤7 子目录扫描；仅含 Java stub `.jar` 而无原生 CEF/JCEF 二进制的 JBR 发行版正确保持 `Unsupported`） | Runtime：普通 CEF 走标准回环 `--remote-debugging-port` 与 `--remote-debugging-address=127.0.0.1` → `cdp`；**JCEF 为纯附着模式**（`inspect-app` 省略 `launch_plan`，`launch-plan` / `session launch` / `isolated-sandbox` / `allow_attach_running=false` 与冷启动回退统一按 `jcef_jvm_debug_property` fail-closed 返回 `Unsupported`，仅在外部启用 `-Dide.browser.jcef.debug.port=<PORT>` 后允许 `cdp` 或 `UserProfile { allow_attach_running: true }` 附着） | 宿主由原生 C/C++/JVM 控制页面创建；停留在原生登录/欢迎窗且未初始化 CEF 页面时目标列表为空，不伪造 Web 目标；结构体偏移 Hook（`tests/windows/cef-init.js`）因强耦合版本布局保留在实验工具层 |
| **NW.js** | `Contents/Frameworks/nwjs Framework.framework`（`io.nwjs.nwjs.framework`） | 携带 `nw.dll` | Runtime：标准回环 `cdp`（已在 NW.js `0.119.2` 只读诊断与规划核验） | 当前不建专用 NW.js pre-runtime 包装，优先沿用标准 CDP |
| **CustomChromium** | 不依赖标准框架目录名；基于可执行体/私有框架中的 BMH 二进制标记（`remote-debugging-port` + `DevToolsActivePort`）通用识别，且当外层 `.app` 为原生包装壳时自动回退探测 `Contents/Helpers/*.app` 与 `Contents/Applications/*.app`（已在 macOS `Quark.app` 与外层壳 `Doubao.app` 实测） | 同左，扫描主模块与同目录核心 `.dll` 中的 Chromium 调试开关与端口标记 | Runtime：`cdp`（标准回环调试开关规划，并附 Chromium 136+ 需搭配非默认 `--user-data-dir` 说明）；Windows 若导出 MSVC V8 符号同时开放 `windows-v8` | 不假设标准 ASAR 布局；如未检出 `package.json`/ASAR，不提供 `prepare-dev` |
| **Gecko（Firefox 等）** | 通过可执行体/`Info.plist`/系统包内的 `XUL` 标记通用识别 | 携带 `xul.dll` 通用识别（过滤 `plugin-container.exe` 辅助进程） | Runtime：正式 `--backend gecko-bidi`（WebDriver BiDi，支持单次运行连接槽复用、`web_ready_bidi` 运行中实例复用与按需懒加载真实 `document.title`，声明 `WEB_TARGETS_FRAMES` 并对 `guest-view` 快速返回 `Unsupported`） | 不改写浏览器内置资源包（`prepare-dev` 返回引导切换 `gecko-bidi`） |

## Electron 跨平台准备与完整性细则

### 1. 入口策略（无应用品牌分支）

- **`cjs-insert`**：明文 UTF-8 CommonJS 主入口，使用 Acorn 解析并保留 `#!` 与顶层指令（如 `'use strict'`），在其后插入 `module.require('./.injectra/bootstrap.cjs')`，保持原 `require.main === module`、`process.mainModule` 与相对模块解析。
- **`main-delegate`**：目录内嵌套 `.asar`（如 `application.asar/app_launcher/index.js`）或不透明 CommonJS 入口，原归档字节逐字节保留；改写外层 `package.json` 的 `main` 为 `./.injectra/entry.cjs`，由其先加载 `./bootstrap.cjs`，再以 `Module._load(filename, null, true)` 恢复原主模块身份与 `process.argv[1]`。
- **`esm-delegate`**：当 `package.json` 声明 `"type": "module"`（且入口非 `.cjs`）或主入口后缀为 `.mjs` 时，用 Acorn 按 `sourceType: "module"` 校验语法后保留原入口字节，改写 `package.json` 的 `main` 为 `./.injectra/entry.mjs`。该委托模块通过 `createRequire(import.meta.url)('./bootstrap.cjs')` 同步完成 Bootstrap 注册（含 `preflight` 提前退出，不执行原入口业务），再通过相对 ESM 路径 `await import('../<encoded_main>')` 加载原 ESM 入口，保留原模块的 `import.meta.url`、相对 `import` 与顶层 `await`。

### 2. 平台完整性与隔离差异

| 维度 | macOS `.app` | Windows 目录 / `.exe` |
| --- | --- | --- |
| 派生目录命名 | `<output>/<uuid>/Prepared.app` | `<output>/<uuid>/PreparedApp` |
| 复制过滤与链接安全 | 按 `CodeResources` 封存清单复制，排除未封存运行数据；拒绝逃出包的符号链接 | `copyTree` 预检全部符号链接与 Junction（处理尾部分隔符），拒绝外部/循环链接，将包内链接重建指向派生副本；跳过未包含包路径的顶层运行日志/缓存目录 |
| ASAR 改写策略 | 保留 `unpacked`/`link`/`executable` 标志并逐项校验摘要 | `appendRewrite` 保留原载荷字节与不透明/虚拟/缺失 unpacked 元数据，按 `4 MiB` 块计算 SHA-256 `integrity` 并追加新条目 |
| 完整性摘要更新 | 更新 `Info.plist` 的 `ElectronAsarIntegrity`；命中 `AGbevlPCksUGKNL8TSn7wGmJEuJsXb2A` 时在核对原基线后更新 34 字节摘要槽 | 扫描宿主目录 `.exe`/`.dll` 的 PE 资源 `INTEGRITY`/`ELECTRONASAR`，仅在 `sha256` 原基线匹配时更新对应 ASAR 头摘要 |
| 代码签名影响 | 本地 ad-hoc `codesign` 并附 `com.apple.security.cs.disable-library-validation`；`isolated` 模式剥离团队/钥匙串权限组；沙箱应用需显式 `--data-mode shared` | 修改 PE 资源会使派生副本上的原 Authenticode 签名失效；原安装目录保持只读不变，派生前后复核原关键文件 SHA-256 |
| 预检与隔离运行 | `HOME` / `CFFIXED_USER_HOME` / `--user-data-dir` / `--use-mock-keychain` | `USERPROFILE` / `APPDATA` / `LOCALAPPDATA` / `--user-data-dir` / `--no-first-run`；通过 `INJECTRA_PREFLIGHT_FILE` 兼容无控制台的 Windows GUI 子系统 `.exe` 预检回执 |

### 3. Windows 运行期 MSVC V8 附加与零胶水发现（`windows-v8` / `session discover`）

针对忽略 CDP 开关或不便改包的已运行 Windows Chromium/Electron/Node 进程，Agent 与调用方优先使用零胶水入口（也保留显式 `--pid`/`--exe`/`--started`/`--module` 精确覆盖）：

1. 先通过 `session discover --app <PATH> | --pid <PID>` 与纯 Rust `pe::exports_msvc_v8`（读取 PE `.edata` `IMAGE_EXPORT_DIRECTORY`，零 `unsafe`）自动分离主进程与 `--type=*`/引擎辅助进程，枚举目标进程实际监听的回环 TCP 端口并探测 `DevToolsActivePort`、HTTP `/json/version`（CDP）与 RFC 6455 `/session` + `GET /status`（WebDriver BiDi），将宿主分类为 `not_running` / `native_pre_webview` / `web_engine_loaded` / `web_ready_cdp` / `web_ready_bidi`。
2. 调用 `session attach-v8 --app <PATH>` 或 `--pid <PID>` 时自动解析主进程、规范化可执行路径与导出 V8 符号的主/DLL 模块（多主实例冲突直接以 `TargetNotFound`/`NotExecuted` 返回候选 PID，不猜选）；核对 PID 与创建时间戳防止复用误附加。
3. 支持完整路径与唯一短模块名匹配的 MSVC C++ 导出符号（`x64` `win64` 或 `ia32` `thiscall`/`mscdecl` 下的 `v8::Isolate::GetCurrent`、`GetCurrentContext`、`HandleScope`、`String::NewFromUtf8`、`Script::Compile`、`Script::Run`）。
4. 挂钩 Win32 事件泵（`GetQueuedCompletionStatusEx`、`GetQueuedCompletionStatus`、`PeekMessageW`）的返回点，在目标 I/O 线程上执行单次受控派发（例如加载独立物化的 `.injectra/bootstrap.cjs`），随后立即卸载全部 Hook；仅当卸载确认零尝试时判定 `NotExecuted`，明确返回时判定 `Executed`，其余不确定状态保守判定 `Unknown` 且不自动重放。

## 核心 Crate 抽象映射

| 职责 | 正式 Crate | 依赖边界 |
| --- | --- | --- |
| macOS `.app` 元数据、子可执行上溯、嵌套框架、`otool`/`codesign` 与进程/回环端口枚举 | [platform-macos](../../crates/platform-macos/src/lib.rs) | 仅依赖 `injectra-core`、`platform-common` |
| Windows 目录/深层布局、PE 架构、`INTEGRITY`/`ELECTRONASAR`、`.edata` V8 导出、Import/Delay-Import 与进程/回环端口枚举 | [platform-windows](../../crates/platform-windows/src/lib.rs) | 仅依赖 `injectra-core`、`platform-common` |
| 跨宿主只读识别（`inspect-app` 含 QtWebEngine/JCEF/Fuse v1）、运行态进程/回环端口/BiDi 发现（`discover_running`）、受控启动（`launch_loopback_session`）与 `launch-plan` | [hosts](../../crates/hosts/src/inspect.rs) | 依赖 `core`、`platform-common`、`asar`、`platform-macos`、`platform-windows` |
| 正式 Firefox WebDriver BiDi 协议后端（含递归子帧、`gecko-tab:` 稳定标识与退出 `session.end`） | [gecko-bidi](../../crates/gecko-bidi/src/lib.rs) | 依赖 `core`、`web` |
| 跨平台 Electron 派生副本准备、纯 Rust 4 阶段管线、宿主无关打包层、ESM/CJS 入口处理、预检与数据驱动派生实例启动/重连 | [preparation](../../crates/preparation/src/lib.rs) | 依赖 `core`、`bootstrap`、`platform-common`、`asar`、`platform-macos`、`platform-windows`（与 `hosts` 水平隔离） |
| 可选 Frida 会话管理（macOS Gadget `launch/register/verify` 与 Windows `attach-v8`） | [frida](../../crates/frida/src/lib.rs) | 仅依赖 `core` |
| 认证回环 Bootstrap 桥接（独立线程 `BootstrapHost`、`Origin`+回环 `Host` `403` 中间件、确定性 `public_id` 与 `${wcId}_frame_${proc}_${rout}` 子帧）与共享页面后端 | [bootstrap](../../crates/bootstrap/src/lib.rs) | 依赖 `core`、`web` |

## 明确 `Unsupported` 与切层引导边界

以下场景不纳入通用静态/侵入路线，遇到时明确返回 `ErrorKind::Unsupported`；同时 `inspect-app` 在 `RouteAssessment` 中输出结构化 `reason_codes` 与 `suggested_routes`，引导调用方切换到适用的 runtime/pre-runtime 控制层：

- V8 预编译字节码入口（`.jsc` / bytenode）或自定义加密/混淆打包器（拒绝 `prepare-dev`，引导 `windows-v8` / `cdp` / `electron-gadget` 等运行期路线）；
- 原生可执行文件只读段（`.rodata` / Mach-O / PE 嵌入资源）二进制补丁（系统 WebView 拒绝 `prepare-dev`，引导 `cdp` 环境变量或 `webkit` 路线）；
- 绕过操作系统保护（SIP、Hardened Runtime 强制校验、沙箱容器/钥匙串权限绕过）；
- 针对特定应用品牌的硬编码路径、窗口名或业务规则分支；
- 顶层 `service worker`/`shared worker` 与独立第三方进程（不伪造为页面；`SubFrame` 与 `GuestView` 已通过 `targets --include-frames` 纳入页面执行支持）。
