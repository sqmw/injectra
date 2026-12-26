# 版本与交付映射

<a id="v0.2.0"></a>
## v0.2.0 · 双端 7 引擎核心冻结基线与消费拉动维护态（2026-12-26）

- 对应 [T-162](archive/T-162.md#t-162) 注解源码标签 **`v0.2.0`**（覆盖 `M-006`..`M-012`、`T-160`、`T-161` 及 `T-162` 提交 `60fe05a`、`6e16520`、`fa51978`、`6642ce4` 与本版本收口提交），工作区 CLI 包版本由 `0.1.0` 升级至 **`0.2.0`**，不含预编译二进制安装包（支持通过 `cargo install --git https://github.com/sqmw/injectra --tag v0.2.0 --locked injectra-cli` 独立构建安装）。
- 在 `T-161` 基础上进一步完成：`session wait --stage web-ready-bidi` 补齐、`std::fs::File::try_lock()` 替换停更 `fs2`（净减 4 crate）、`sha2 0.11.3` / `hmac 0.13.0` / `ureq 3.6.0` 联合升级消除 `Cargo.lock` 重复 crate、跨平台 `scripts/setup-frida.mjs` 与 Windows 默认缓存根 `%LOCALAPPDATA%\injectra` 对齐、5 项历史任务合规结案及 [D-034](DECISIONS.md#d-034) 分层核心冻结门禁落盘。
- 双端验证基线（`6642ce4`）：macOS `arm64` 全 11 项检查与 6 套自有夹具、联想 Windows `x64`（归档 SHA-256 `4370ba57c534f761b1dd93197950615c2f4157a21250e35b4ff4babd536d2aab`，Rust `1.93.0` / Node `24.6.0`）全量 `check-workspace.mjs`、`windows-formal-smoke.mjs`、Session 1 `gecko-smoke.mjs` 与 `signal_shutdown` 全部零告警通过且双端零残留。

<a id="t-161"></a>
## T-161 · Post-M-012 核心微硬化、永久自有夹具 CI 闭环与受限双项商业收口（2026-12-26）

- [T-161 归档](archive/T-161.md#t-161)对应提交 `64572ab`、`e77f637`、`dec12c4`、`3e2217a`、`5589882` 及收口文档提交 `fcf96c6`（同期包含 [T-160](archive/T-160.md#t-160) `ecf93d8` 勘误与 [D-033](DECISIONS.md#d-033) 商业止损门），交付时 CLI 包版本为 `0.1.0`，已快进推送至 `origin/main`（未另建独立 tag）。
- 完成跨平台优雅信号退出（`with_shutdown_flag`：Unix `SIGINT`/`SIGTERM`、Windows `CTRL_C`/`CTRL_BREAK`/`CTRL_CLOSE`）与 `ws-rpc` `EINTR` 修复、JCEF 四面 fail-closed 对齐（含 `PyCharm.app` 8 项零启动 CLI 核验）、CDP 与 `electron-gadget` `<webview>` `GuestView` 隔离修复、全 6 套双端永久自有夹具 CI 闭环（覆盖 `<webview>`、`preload`、`electron-gadget` 与双端 Firefox 160.0 立即释槽），以及受限双项商业收口（`W08 CocosDashboard` 通用 `bootstrap.cjs` `syncWebContents()` 修复与 `ONLYOFFICE 10.0.0` `frameEditor` 子帧零句柄配方）。

<a id="m-012"></a>
## M-012 · 双端全量商业应用 7 引擎 × 5/6 实测后端与 Wave B 通用修复及使用手册收口（2026-12-26）

- [M-012 收口归档](archive/T-159.md#m-012)对应 Wave B 代码基线 `f174d24`（5 笔原子 `O(1)` 通用修复 `30a59eb`、`a7bb1e4`、`4c0101a`、`a94a5f7`、`f174d24`）与收口提交 `5547ff1`，当时 CLI 包版本为 `0.1.0`；原提交暂留本地 `main`，已随 [T-160](archive/T-160.md#t-160) 快进同步至 `origin/main`，未另建 M-012 独立 tag 或预编译安装包。
- 包含三个已完成阶段：[T-157](archive/T-157.md#t-157) 在双端通过免安装便携包补齐缺失引擎并在冻结基线 `cb1bd37` 上完成全部 7 大主流 Web-UI 引擎 × 5/6 套实测 CLI 后端（不含 `electron-gadget`）的隔离商业实测（含 5/5 跨 3 框架 Windows WebView2 免 CDP + 空闲 0 附着 + D-030 `HOLD` 遥测、Windows `Claude` 4-Control 独占解锁与 6 项通用缺陷分型）；[T-158](archive/T-158.md#t-158) 落地 5 笔 `O(1)` 通用修复（Finder Alias 拒绝 + QtWebEngine 隔离环境、Windows 辅/安装包 exe 过滤 + Go/Wails UTF-8 WebView2 静态检测、无 `<?xml?>` `Info.plist` 容错、ASAR `append_rewrite` 结构校验与双端统一、`SessionStore` 确定性排序 + `did-navigate` 存活修复 + `dev` 重绑 URL 守卫），在双端通过全工作区合同（含 Windows `check-workspace.mjs` `injectra-contracts-L8hJ0C`、`5/5` 形式验收）与 14 组配对复验；[T-159](archive/T-159.md#t-159) 完成双端 `Post − Pre` 临时便携样本 100% 精准回收、交付面向人类与 AI Agent 的[使用指南与调用手册](usage-and-agent-guide.md)及瘦身矩阵归档[m12-commercial-matrix](validation/m12-commercial-matrix/README.md)。
- **勘误与远端同步（2026-12-26，[T-160](archive/T-160.md#t-160)）**：`5547ff1` 已获授权快进推送至 `origin/main`；[M-012 报告勘误](validation/m12-commercial-matrix/README.md#errata)同步修正三处文字/摘要笔误（5/6 实测后端不含 `electron-gadget`、Wave B `git archive --format=tar.gz` 64 位 SHA-256 `bd195b7187efac3b61d30f904476a0cafdd0778587e48a6694d6f408d749695a`、Wave A 45 行）并按 [D-033](DECISIONS.md#d-033) 生效商业测试止损门。

<a id="m-011"></a>
## M-011 · pre-runtime 通用化分层、Bootstrap 传输硬化与跨引擎零改包 DevTransport（2026-12-26）

- [M-011 收口归档](archive/T-156.md#m-011)对应代码基线 `af68252`（分阶段提交 `9f730df`、`e610e21`、`b6fa8b9`、`7c9aa8a`、`af68252`）与收口提交 `cb1bd37`，当时 CLI 包版本为 `0.1.0`；原提交暂留本地 `main`，已随 M-012 / [T-160](archive/T-160.md#t-160) 快进同步至 `origin/main`，未另建 M-011 独立 tag 或预编译安装包。
- 包含四个已完成阶段：[T-153](archive/T-153.md#t-153) 采集 Anchor 0 基线并修复 `dev` 哈希、`routes.rs` 解析前 `Origin` + 回环 `Host` `403` 中间件、4 项 `inspect-app` ↔ `prepare` 契约失配、NTFS `ReadOnly`（Bug #8）、Windows `esm_asar` 5/5 补齐与 `preparation/tools <= 3` 机检；[T-154](archive/T-154.md#t-154) 退役 642 行 `prepare.mjs`，落地纯 Rust 4 阶段管线、不可绕过安全 `workspace`、宿主无关打包层（去 Electron 化 `platform.py`）、惰性 `node_ops.mjs` 与数据驱动 `LaunchSpec`（`draw.io.app` `prepare_ms` 降 57.7%，Windows `Folo` 降 71.2%）；[T-155](archive/T-155.md#t-155) 落地独立线程 `BootstrapHost`、确定性 24 hex `public_id`、`401`/`503` 快速唤醒、`bootstrap.cjs` 重入与断连修复、`with_ctrl_c_flag` 修复、统一 `--backend bootstrap` + `pending.json` 读写围栏、`recipe run --artifact` 与默认关闭的 `dev --reapply-on-reload`；[T-156](archive/T-156.md#t-156) 落地零改包跨引擎 `DevTransport`（`cdp`/`gecko-bidi`/`webview2`/`electron-gadget`/`webkit`）、修复 Windows `nested_asar` 路径对称 `canonicalize`，并在 macOS Apple Silicon（Electron 21/21 + Firefox 160.0 `gecko-bidi` 运行态 `dev` + 商业 `draw.io.app`）与联想 Windows x64（归档 SHA-256 `40f099bf...`、5/5 形式验收、商业 `drawio`/`Folo`、运行态 CDP `dev`）完成零残留闭环，详见[双端验证报告](validation/m11-pre-runtime/README.md)。

<a id="m-010"></a>
## M-010 · 核心通用能力硬化、传输减重与双端自有夹具实测闭环（2026-12-25）

- [M-010 收口归档](archive/T-149.md#m-010)对应代码基线 `025ce39`（分阶段提交 `4b51052`、`96195b4`、`fee4d07`，以及双端实机验收阶段沉淀的 WebView2 根因硬化提交 `07d2646`、`f991d64`、`95629a3`、`03f546d`、`025ce39`、收口文档提交 `f5e89fe`、[T-150](archive/T-150.md#t-150) 远端同步记录、[T-151](archive/T-151.md#t-151) 双端 10 款商业多引擎回测报告 [m10-commercial](validation/m10-commercial/README.md) 及 [T-152](archive/T-152.md#t-152) 静态识别补齐 `1050e0d`），CLI 包版本仍为 `0.1.0`。已随 T-150 与 T-152 快进同步至 `origin/main`，未创建 tag 或预编译安装包。
- 包含四个已完成阶段：[T-146](archive/T-146.md#t-146) 落地跨引擎 `WebBackend::discovery_capabilities()` 快速 `Unsupported`、CDP `undefined -> null` 归一、Gecko BiDi 懒加载预过滤紧超时 fail-open 真实 `document.title` 并固化 macOS Hardened Runtime `WKWebView`/`Tauri` OS 安全墙边界；[T-147](archive/T-147.md#t-147) 落地 `GeckoBidiBackend` 单次运行内部连接槽复用（遇错即 poison、`PreloadSession` 隔离）与 `PageRpc::validates_target_on_eval()` 消除 `connect()` 阶段 33% 冗余 Frida 附着；[T-148](archive/T-148.md#t-148) 落地 `web/runtime.js` 静默 CSP `style-src` 拦截检测（`!style.sheet` → `PolicyBlocked`）、显式 opt-in `css_mode`（`adopted-stylesheet`）与 `mount_mode`（`shadow`）、XHTML/XML 命名空间安全与 `dom.rs` `iframe[srcdoc]` 拦截；[T-149](archive/T-149.md#t-149) 在 macOS Apple Silicon 与联想 Windows x64 完成全量多引擎实机验收（并在实机排查中根治 WPF 43× 堆扫描膨胀、非侵入式 `WH_CALLWNDPROC` + `WM_NULL` 同步卸载屏障、Frida 连续附着卸载等待及孤立单虚表指针误析构导致的 `0xc0000374` 堆损坏，实现自有 Win32 / WinForms / 纯 WPF 三宿主 WebView2 全部 `0x0` 退出闭环）与文档收口。

<a id="m-009"></a>
## M-009 · 通用多引擎注入底座与零句柄配方演进（2026-12-25）

- [M-009 收口归档](archive/T-144.md#m-009)对应代码基线 `8ee46f4`（分阶段提交 `05462ab`、`9cc3ee6`、`bab6ccd`、`8ee46f4`、收口提交 `1247e62` 与 [T-145](archive/T-145.md#t-145) 单测防抖 `bdb6cc8`），CLI 包版本仍为 `0.1.0`。已随 T-145 同步至 `origin/main`，未创建 tag 或预编译安装包。
- 包含四个已完成阶段：[T-141](archive/T-141.md#t-141) 落地无状态多操作配方（`remove`/`list`/`eval`/`state`）、单次执行内 `bind_as` → `target_alias` 身份复验与选择器诊断；[T-142](archive/T-142.md#t-142) 落地 `QtWebEngine`/JCEF/Electron Fuse v1 识别、macOS 多可执行与嵌套扫描、Windows 零 `unsafe` PE Import/Delay-Import 与深层扫描、跨平台回环监听端口与 RFC 6455 `/session` + `GET /status` BiDi 探活；[T-143](archive/T-143.md#t-143) 修复 Windows WebView2 COM 多 STA UI 线程编组、超时 UAF、COM 引用计数、真实 `get_DocumentTitle` 标题与大堆分块扫描并在自有 Win32 与 WinForms 宿主双通；[T-144](archive/T-144.md#t-144) 完成架构/双语文档同步与 macOS Apple Silicon + 联想 Windows x64 全量闭环验证。

<a id="m-008"></a>
## M-008 · 跨应用通用性复验与兼容性基线建设（2026-12-19）

- [M-008 收口归档](archive/T-118.md#m-008)对应产品源码 `4e280bb`，收口提交 `05c8df4`，CLI 包版本 `0.1.0`。本次交付为 [m8-v1 双端基线](validation/m8-baseline/README.md)与[后续版本回归规则](validation/m8-baseline/regression.md)，未发布新二进制、安装包或标签。
- `b7502ba` 规划，`99596d2` 锁定清单，`197c523` 记录双端首轮与补测，`3ea93af` 完成逐项归因。[指标表](validation/m8-baseline/metrics.csv)与[同款配对表](validation/m8-baseline/pairs.csv)只汇总本批记录，45 项未验证保留在原分母。

## M-007 · 核心工程加固、全工作区 CI 门禁与模块解耦（2026-12-19）

- [M-007 验收归档](archive/T-107.md#m-007)对应代码基线 `4e280bb`，收口提交 `4cec2b2`。CLI 包版本 `0.1.0`，本次交付范围为 `main` 源码与文档，未创建标签或发布安装包。远端核对见 [T-111](TODO.md#t-111)。
- [T-106](archive/T-106.md#t-106) 的公开入口、全工作区检查和 D-010 反例在 `380d587` 双端验收。[T-107](validation/m7-webview2-latency.md) 在 `a8a7320` 隔离助手标准流，在 `4e280bb` 验收目录留存和动态选页。GitHub Actions 未触发。T-108 为独立候选。

## M-006 · 启动链解耦、双层宿主指纹与确定性配方重放（2026-12-19）

- [M-006 验收归档](archive/T-105.md#m-006)对应代码基线 `534f22c`，`dd4b414` 登记自有 WebView2 验收样本，收口提交 `879b3e3`。CLI 包版本 `0.1.0`，随 [T-111](TODO.md#t-111) 一并同步源码与文档，未创建标签或发布安装包。
- [双端验证](validation/m6-recipe.md)包括 macOS 和联想 Windows 的 Electron 45.2.1 CDP 重放，以及联想 Windows 自有 Win32 宿主的独立 `webview2` 重放。自有 WinForms 的无 CDP 对照未通过，Windows 输出管道和 Python 平台差异见同一记录。

## milestone/windows-census-and-webview2-bridge · 2026-12-14

- 对应 [M-005 · Windows 大规模实测普查与通用核心补全收口](TODO.md#m-005)（[规划](plans/milestone-5-windows-breadth-and-core-closure.md) · [D-018](DECISIONS.md#d-018) · [D-019](DECISIONS.md#d-019) · [收口档案](archive/T-100.md#m-005)）的注解式里程碑 tag。能力与双端实测闭环基线提交为 `21d880d`（源码基线 `1e29bbe`）；本条目所属提交仅补充发布映射，不移动既有 tag、不改动产品源码或重跑已通过产物。CLI 包版本仍为 `0.1.0`，本标识仅对应源码 tag，不含预编译安装包或 GitHub Release。
- 包含 `M-005` 三个已完成阶段：
  1. [T-098](archive/T-098.md#t-098)（`3697fd8`、`e65b0d7`、`a5dbe47`）：在联想 Windows 交互桌面隔离会话完成 Wave 1＋Wave 2 共 `65` 项真实 Web 桌面应用正式 CLI 普查，产出结构化通过分类与核心缺口清单（[M-005 Windows 普查报告](validation/m5-windows-census.md)）。
  2. [T-099](archive/T-099.md#t-099)（`a22ad9c`、`c98d088`、`6090e45`）：落地 `web/runtime.js` `waitMs`、`session wait`、`targets --wait-ms`、`preload`（CDP `Page.addScriptToEvaluateOnNewDocument` + `Target.setAutoAttach` / Gecko BiDi `script.addPreloadScript` + `session.subscribe`）、`MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1` 与 UTF-16LE `DevToolsActivePort` 扫描，通过 Electron `45.2.1`、Firefox `160.0` 与联想 Windows `Chrome`/`Doubao`/`Hoppscotch`/`LibreWolf`/`Zen Browser`/`Quark` 双端回归。
  3. [T-100](archive/T-100.md#t-100)（`b411481`、`1e29bbe`、`21d880d`）：完成 `gecko-bidi` `session.new` 超时 `Drop` 释放与 `platform-windows::select_executable` 主程序优先排序修正；经独立探针 `P-001` 实证确立 6 份 `libcef.dll` 创建后枚举缺失边界（`D-019` 明确拒绝 CEF 后接入）与 WebView2 `/GR-` 下冻结 `IID_ICoreWebView2` + PE `.pdata` 动态定位可行性，正式入核 `crates/webview2`（`16 crate` 架构、`--backend webview2 --app|--pid`、`PAGE_EVALUATE`），通过 macOS 全量门检与联想 Windows 无调试口 `pot.exe`（双视图）/`hoppscotch-desktop.exe` 闭环验收。
- 明确保留既有边界：`crates/webview2` 当前限定 Windows x64 且仅声明 `PAGE_EVALUATE`（不暴露未实证的 `preload` 与子帧能力）；CEF 创建后 C API 免重启后接入明确拒收；需人工交互登录客户端（`BaiduNetdisk`、`WeCom`、`Telegram`、`CocosCreator` 等）保留为按需协同复核项；`web-ui-plugins` 与 `UI Annotation Lab` 保持核心仓库外隔离。

## milestone/agent-discovery-frames-and-gecko-bidi · 2026-12-14

- 对应 [M-004 · 面向 Agent 的通用发现、嵌套帧树与多引擎覆盖扩展](TODO.md#m-004)（[规划](plans/milestone-4-general-agent-engine.md) · [D-017](DECISIONS.md#d-017) · [收口档案](archive/T-096.md#m-004)）的注解式里程碑 tag。能力与双端实测基线提交为 `3bcbdfb`；本条目所属提交仅补充发布映射与 [T-097](archive/T-097.md#t-097) 归档记录，不移动既有 tag、不改动产品源码或重跑已通过产物。CLI 包版本仍为 `0.1.0`，本标识仅对应源码 tag，不含预编译安装包或 GitHub Release。
- 包含 `M-004` 三个已完成阶段：
  1. [T-094](archive/T-094.md#t-094)（`478afa7`）：在 `platform-windows` 落地零 `unsafe` PE `.edata` V8 导出扫描与跨平台只读进程/模块枚举（`session discover`），落地零胶水 `session attach-v8 --app|--pid`（多主实例冲突返回 `InvalidInput` / `NotExecuted` 退出码 `3` 与候选列表）及受控 `session launch --route cdp`，通过 macOS（`t094-macos-0L3T3F`）与 Lenovo Windows（`win-m4-PnqaXO`）双端实证。
  2. [T-095](archive/T-095.md#t-095)（`14dafdb`）：扩展 `PageContext`（`MainFrame` / `SubFrame` / `GuestView`）与 `targets --include-frames`，在保持单一 [web/runtime.js](../web/runtime.js) 及旧版默认 `targets` / 单窗 `dev` 100% 向后兼容的前提下打通 CDP、Bootstrap 与 ElectronGadget 子帧隔离注入，通过 macOS（`electron-BmaqPv` / `preparation-fixtures-EMwrDn` 5/5）与 Lenovo Windows（`win-m4-PnqaXO` / `win-formal-qlBAW9`）双端实证。
  3. [T-096](archive/T-096.md#t-096)（`133ec19`、`bbe9685`、`3bcbdfb`）：基于 BMH 二进制特征标记通用覆盖 `CustomChromium` 与 `Gecko`、输出结构化 `reason_codes` / `suggested_routes` 切层引导，并新建正式 [gecko-bidi](../crates/gecko-bidi/src/lib.rs) 后端（`15 crate` 架构、`D-010` `9/32` 策略计数、`gecko-tab:` 稳定标识 + 数字子帧树 + `Drop` 强制 `session.end` 释放），在 macOS（`Quark.app`、Firefox `160.0` `firefox-bidi-llLCAR`）与 Lenovo Windows（`Quark`、Firefox `160.0.1` `--headless` `win-m4-PnqaXO`）双端验收通过。
- 明确保留既有边界：Thunderbird Marionette 仍保持独立测试客户端路径而不纳入正式 CLI；Windows `gecko-bidi` 实机在非交互 SSH 无 D3D11 合成器环境下限定于 `--headless` 条件验证（完整桌面合成另见交互会话）；`.jsc` 字节码与原生二进制只读段改写继续报 `Unsupported` 并由 `suggested_routes` 引导切换运行期路线；`web-ui-plugins` 与 `UI Annotation Lab` 保持核心仓库外隔离。

## milestone/empirical-closure-and-rust-asar · 2026-11-27

- 对应 [M-003 · 商业宿主正式 CLI 实证闭环与准备器减重收口](TODO.md#m-003)（[规划](plans/milestone-3-empirical-closure.md) · [D-016](DECISIONS.md#d-016) · [收口档案](archive/T-090.md#m-003)）的注解式里程碑 tag。能力与双端实测基线提交为 `74f3eb2`；本条目所属提交仅补充发布映射与 `T-091` 归档记录，不移动既有 tag、不改动产品源码或重跑已通过产物。CLI 包版本仍为 `0.1.0`，本标识仅对应源码 tag，不含预编译安装包或 GitHub Release。
- 包含 `M-003` 三个已完成阶段：
  1. [T-088](archive/T-088.md#t-088)（`9b76703`、`e471385`）：四类代表商业宿主双端正式 CLI 闭环回测（零实验脚本介入）——macOS `Devin.app`、Windows `Devin` 与 Windows `Quark` 验证 `PolicyBlocked` 分离与 `html_mode="dom"` 全链路通过；Windows `Folo`（ESM + PE `INTEGRITY`）经原生 `prepare`→`dev` 通过；Windows `QQ`（`QQNT.dll`）经原生 `session attach-v8 --bootstrap-output`→`dev` 通过；顺带修复 `platform-windows` 多版本主 exe 排序与 `web`/`application` UTF-8 BOM 剥离两项通用缺陷（零品牌代码），详见[M-003 商业宿主实证报告](validation/m3-commercial-cli.md)。
  2. [T-089](archive/T-089.md#t-089)（`32e2458`）：刷新唯一兼容性总入口[current-matrix.md](compatibility/current-matrix.md)至 `2026-11-27` 正式 CLI 口径并同步双语 `README`，历史普查与阶段原证据零改写。
  3. [T-090](archive/T-090.md#t-090)（`f96d020`、`74f3eb2`）：将 `prepare` 的 macOS `rebuild` 与 Windows `append_rewrite` 统一切换至纯 Rust [asar](../crates/asar/src/lib.rs)（原 `crates/preparation/src/asar.rs`），移除 `@electron/asar` 与 `chromium-pickle-js`（外部准备工具 `16 → 3` 包，零弃用告警），通过 macOS 五布局（`preparation-fixtures-0ZNnlg`）与 Lenovo Windows 四布局（`win-formal-gCAie4`）实机全绿验收，见[依赖减重评估](architecture/dependency-reduction.md)。
- 明确保留既有非目标边界：显式子帧（`PageContext::SubFrame`：`iframe` / `<webview>`）按真实目标触发另行立项；外部生态仓库（`web-ui-plugins`、`UI Annotation Lab`、Agent Skill/MCP 薄封装）保持核心仓库外隔离；`.jsc` 字节码、重加壳与原生二进制只读段改写继续报 `Unsupported`。

## milestone/core-engine-cli-foundation · 2026-11-27

- 对应 [M-002 · 通用底层注入引擎与 CLI 底座夯实](TODO.md#m-002)（[规划](plans/milestone-2-core-engine.md) · [D-015](DECISIONS.md#d-015) · [收口档案](archive/T-086.md#m-002)）的注解式里程碑 tag。能力与双端验证基线提交为 `e6b11dc`；本条目所属提交仅补充发布映射说明，不移动既有 tag、不改动产品源码或重跑已通过产物。CLI 包版本仍为 `0.1.0`，本标识仅对应源码 tag，不含预编译安装包或 GitHub Release。
- 包含 `M-002` 四个已完成阶段：
  1. [T-083](archive/T-083.md#t-083)（`64e00bb`）：`--machine` 单行 JSON 错误信封与 `0/2/3/4/5` 确定性退出码、`list` 与只读 `eval` 原语。
  2. [T-084](archive/T-084.md#t-084)（`aa8e194`）：只读 `inspect-app`、通用 `launch-plan`（Electron/NW.js/CEF/WKWebView/WebView2 与未知目标 `Unsupported`）及非 CDP `session launch/register/verify` 收敛。
  3. [T-085](archive/T-085.md#t-085)（`ad76b92`）：[多架构宿主机制基线](architecture/host-mechanisms.md)、无 `unsafe` 的 `injectra-platform-windows`、跨平台 `preparation`（支持 macOS 与 Windows x64/x86、Electron ESM `esm-delegate`、包内 Junction 重建与 PE `INTEGRITY`/`ELECTRONASAR` 更新）及正式 Windows MSVC V8 `session attach-v8`（在 macOS 5 布局与 Lenovo Windows `win-formal-0XELcm` 实机通过）。
  4. [T-086](archive/T-086.md#t-086)（`e6b11dc`）：`ErrorKind::PolicyBlocked` 策略拦截分离、`manifest v1` 可选 `html_mode="dom"` 与纯 Rust 声明式 DOM 编译（Electron 45.2.1 `trusted-types 'none'` 实机通过）、纯 Rust `asar.rs` 与[外部依赖减重评估](architecture/dependency-reduction.md)。
- 明确保留既有非目标边界：不支持 `.jsc` 字节码与原生二进制段改写、`iframe` / `<webview>` 子帧注入不在本里程碑范围内、不包含内置 MCP Server 或图形工作台。

## milestone/generic-cli-windows-validation · 2026-11-13

- 已创建并推送的注解式里程碑，见[T-046](TODO.md#t-046)。tag精确指向`aaa254a3ddc0d48ff61bc3109cd2b736b45eb36e`；能力/实测基线134cf12，里程碑提交仅新增映射/任务元数据。远端tag对象`b4e82e3955c1d947cf583f903fc1881221c8033e`及解引用提交已核对一致。
- CLI路线已收敛：runtime连接既有Web页面；pre-runtime为轻量prepare/dev、现有编辑器和真实App反馈。共享Web runtime及core/web/native边界保留；没有工作台、内置编辑器或完整工作区系统。
- prepare/dev实测：目录/ASAR/嵌套ASAR夹具、macOS Apple Silicon上的QQ主页面与Claude本地壳；普通增量更新免重新准备App。见[CLI dev](validation/cli-dev.md)、[QQ修复与复验](validation/qq-cli-dev.md)。不外推Windows正式prepare/dev支持。
- Windows累计35/38安装项取得页面注入证据，含现有原生Rust CLI/CDP、Gecko测试客户端、实验Bootstrap/V8等不同通道；3款仅JS DOM路线通过且HTML字符串限制仍保留。不表示35款均有正式CLI后端或所有业务页面通过。见[逐项历史](validation/windows-apps.md)、[当前复验与网易云通过](validation/windows-retries.md)。
- 剩余3项：优酷启动依赖/Widevine404；百度网盘与企业微信当前原生欢迎/登录窗口下的Web入口仍未取得。保留旧失败与Unknown，不把接口/夹具当成兼容性证明。
- 沿用已记录的make check、独立Electron、Windows格式/受控ABI及实机证据；本次仅发布元数据，重新检查映射、链接、任务身份和diff，不重启App或重写原run。CLI包版本仍为0.1.0；本里程碑为源码tag，不含安装包或GitHub Release。

## milestone/pre-runtime-web-injection · 2026-11-11

- 用户认定的pre-runtime里程碑，本地annotated tag；精确指向`04a7013e2b3838db635850daf12edb810f064b36`。标记创建见[T-036](TODO.md#t-036)。
- [T-037](TODO.md#t-037)已推送origin并核对远端：tag对象`75a2b12a867866c2f07db648e5337127cd3fe732`及解引用提交与本地一致。
- 已验证：阿里云盘6.9.3独立测试副本的真实本地登录壳页面执行共享runtime，随机标记、计算样式和按钮交互回执通过。
- 条件：资源补丁与ASAR完整性重建、本地测试签名允许库加载、独立目录及测试钥匙串；fuses和Hardened Runtime保留。原普通窗口已恢复。
- [实机证据与复现](compatibility/adrive-resource-patch.md)；不外推原包runtime兼容、登录后业务或正式pre-runtime后端。该tag不改变CLI版本号。

下方阶段记录保留当时的合入/发布状态；其后已合入的源码由本次里程碑tag包含，当前验证范围以前述映射及对应实机记录为准。

## T-021/T-022 · Gecko验证成果（未发布）

- Firefox2c0117c、Thunderbird9531cad已由[T-023](TODO.md#t-023)快进合入本地main，尚未推送；未移动tag或创建发布。
- 本次交付为官方下载/安装、可重复验证工具与证据；正式CLI仍只有CDP/Electron Gadget/WKWebView。
- [Firefox160.0](gecko-validation.md)验证通过；[Thunderbird159.0](thunderbird-validation.md)内容页及主界面DOM路线通过，HTML按钮字符串与BiDi枚举限制保留，严格整组仍为partial。
- make check不启动这些应用；make test-thunderbird当前仍以严格合同返回非0，不能因合入而改写其原始失败。

## T-019 · 控制端与目标设备边界解耦（未发布）

- 已通过[T-020](TODO.md#t-020)快进合入本地main，尚未推送；未移动旧tag或创建发布。
- 24ca687分离控制端、目标身份与传输，01cbf7f分离WK宿主并补强回调及诊断，c6d0cf3关闭验收。
- v2会话与v1只读兼容；旧Frida页面ID需重新发现。手机实现未加入；[接口与支持范围](architecture/device-boundaries.md)、[验证与限制](validation/device-boundaries.md)。

## T-017 · macOS多引擎开发交付（未发布）

- 已通过T-018快进合入本地main，尚未推送；既有MVP tag不移动。CLI包版本暂沿用0.1.0，新增能力以本分支提交及--help为准，不把旧tag当作新后端版本。
- 1c02dca建立基线，6c1655b交付Electron Gadget，5f2d013补CEF/NW.js合同；eb42869交付WKWebView；T-017关闭提交c2f090f；T-018接收与验证记录见[任务状态簿](TODO.md#t-018)。
- 默认CDP保持兼容，新增electron-gadget/webkit显式后端；可选依赖安装和使用见[Frida说明](frida-backends.md)、[WebKit说明](webkit-backend.md)。
- 验收与限制见[Mac交付](macos-delivery.md)和[当前矩阵](compatibility/current-matrix.md)；未创建安装包或GitHub Release。源码回退按独立提交处理，不自动撤销页面副作用或删除运行证据。

## v0.1.0-mvp · 2026-10-31

- 状态：用户已亲自验证并确认MVP通过；本次交付为源码与Git版本标识，无安装包或GitHub Release附件。
- 仓库：[sqmw/injectra](https://github.com/sqmw/injectra)。
- 精确源码映射：Git tag `v0.1.0-mvp`。用 `git rev-list -n 1 v0.1.0-mvp` 获取该交付提交；不因main后续演进而移动既有标识。
- 核心实现：`ba1e003`；真实豆包兼容性与验证命令：`bc4bff9`；用户验收与仓库初始化历史在交付tag中一并保留。
- 远端原初始化提交 `5ba11c2` 的Apache-2.0许可证已保留并合入，没有覆盖远端历史。
- 功能：显式本地CDP页面发现、共享CSS/HTML/JS注入、相同ID更新、受管理清理、macOS标准Electron启动规划。
- 证据：[自动验证与用户验收](validation.md)、[豆包2.33.5实机报告](compatibility/doubao.md)。
- 边界：豆包为定制Chromium147，不计作标准Electron覆盖；自动重注入、GUI及WebKit适配未实现；任意JS副作用无法保证完全回滚。
- 恢复：源码可检出上述tag；运行页面改动使用remove清理；调试启动的应用应正常退出后无参数重启。Git回退本身不撤销正在运行页面中的副作用。
