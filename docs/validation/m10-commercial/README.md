# T-151 · M-010 商业多引擎双端隔离回测与 D-030 遥测评估

2026-12-25 · [任务](../../TODO.md#t-151) · [执行归档](../../archive/T-151.md#t-151) · [M-010 收口](../../archive/T-149.md#m-010) · [后续版本回归规则](../m8-baseline/regression.md) · [D-030](../../DECISIONS.md#d-030)

本批次按 [后续版本回归规则](../m8-baseline/regression.md) 独立建批，不重开 `M-008`，不改写历史 `m8-v1` / `M-006` / `M-007` 证据。本轮不修改产品源码（不提前修补 `Doubao.app` 与 `studio64.exe` 两处静态识别缺口），仅在严格隔离、零登录、零碰触既有用户进程与用户数据的前提下，对 macOS Apple Silicon 与联想 Windows x64（交互 Session 1）共 **10 款跨引擎闲置商业应用 + 1 组只读 WKWebView 负向对照**执行正式 CLI 实机回测，并采集 `D-030` 门禁与静态识别遥测。

## 批次与构建元数据

| 项目 | macOS Apple Silicon | 联想 Windows x64 |
| --- | --- | --- |
| 基准对比版本 | `m8-v1`（产品源码 `4e280bb`） | `m8-v1`（产品源码 `4e280bb`） |
| 候选代码基线 | `025ce39` / `60845ff`（M-010，`60845ff` 为文档同步，二进制等价） | `025ce39` / `60845ff`（M-010） |
| CLI 二进制 SHA-256 | `999cf7f29b9f6e015f3d88749e2e90982e3b67447fce97d49e6947d8a7464a87` | `9cae553b0e0af551eac507b94451ba79173d2779e6971e8ee93717c0ef7f4121` |
| 系统与执行会话 | `macOS arm64`（Darwin `25.5.0`），本机交互桌面 | `Windows 10.0.26300 x64`，交互桌面 `Session 1`（临时计划任务 `LogonType Interactive`，执行后立即注销） |
| 隔离边界 | 启动前核对目标进程数为 `0`；独立临时 `HOME` / `XDG_*` / `--user-data-dir` / `-profile` / `INJECTRA_CACHE_DIR` 均在仓库外缓存目录；结束后仅终止本批次自启 PID 树 | 启动前核对目标进程数为 `0`；独立临时 `USERPROFILE` / `APPDATA` / `LOCALAPPDATA` / `--user-data-dir` / `WEBVIEW2_USER_DATA_FOLDER` / `-profile` / `INJECTRA_CACHE_DIR` 均在仓库外验证目录；结束后仅终止本批次自启 PID 树 |
| 仓库外原始证据目录 | `<cache>/runs/t151-macos-2026-12-25T14-22-30-086Z` 与 `t151-macos-onlyoffice-2026-12-25T14-25-40-001Z` | `<win-verify>/t151-win-commercial/runs/2026-12-25T14-22-42-994Z` 与 `librewolf-complete-2026-12-25T14-28-33-538Z` |
| 终态回收核验 | `MACOS_ZERO_LEFTOVERS`（所有自启 PID 与子进程 `leftover=0`） | `TASK_RESULT=0`、`WIN_LEFT_TASKS=0`、`WIN_LEFT_PROCS=0`、`leftoverRequestDirs=[]` |

## 10 款商业应用 + 1 组负向对照实机总表

统一正式 CLI 验证内容：`inspect-app`、`recipe compile` + `recipe verify`（`L1 fast-hit`）、`session discover`、`eval undefined -> null`、多操作零句柄 `recipe run`（`bind_as` → `apply(html_mode="dom")` → `state` → `eval` 计算样式与点击计数 `A0 → A1` → `list` → 同 ID `apply` 更新 → `remove` → 二次 `remove(absent)` → `list` 归空）以及 `M-010` opt-in `mount_mode="shadow"` + `css_mode="adopted-stylesheet"` 挂载/样式读回/移除。

| # | 平台 | 产品与实测版本 | 引擎 / 路线 | `m8-v1` 编号 | 实测结论 | 关键验证事实与限制 | 清理 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | macOS | `draw.io` `32.8.8` | Electron / `cdp` | `P02-MAC`（原 `32.8.0`，小版本漂移） | **完整通过** | `session discover` 命中 `web_ready_cdp`；`L1 fast-hit`；8 步零句柄配方 `A0→A1`、`rgb(37, 99, 235)`、`cleanups: 1`、更新与移除全通；`shadow` + `adopted-stylesheet` 通过；另测 `isolated-sandbox` 自动拉起（`spawned_new_process: true`）通过 | `leftover=0` |
| 2 | macOS | `Super Productivity` `16.5.3` | Electron / `cdp` | `P05-MAC`（同版本） | **注入全通（首启有导览弹层）** | `web_ready_cdp`、`L1 fast-hit`、8 步零句柄配方（`A0→A1`、计算样式、清理）与 `shadow` + `adopted-stylesheet` 均通过；页面位于 `#/tag/TODAY/tasks`，但如实检出 1 个可见首启 Shepherd 导览层（`.shepherd-element`），与 `m8-v1` 停在无遮挡业务角色口径一致 | `leftover=0` |
| 3 | macOS | `Sigil` `2.8.7` | QtWebEngine / `cdp` | — | **部分通过（宿主默认禁脚本）** | M-009 零 Chromium 参数环境变量启动（`QTWEBENGINE_REMOTE_DEBUGGING` + `QTWEBENGINE_CHROMIUM_FLAGS`）与无参数回环端口 `session discover` 命中 `web_ready_cdp`；在真实 `application/xhtml+xml`（`Section0001.xhtml`）通过 T-148 XHTML 命名空间挂载、计算样式 `rgb(37, 99, 235)`、更新、移除及 `shadow` + `adopted-stylesheet`；点击计数保持 `A0`（`0→0`），`@media (scripting: none)` 为真，复现 [T-130](../t130/sigil.md) 宿主默认 `JavascriptEnabled=false` 限制 | `leftover=0` |
| 4 | macOS | `ONLYOFFICE` `10.0.0 (564)` | CEF / `cdp` | — | **完整通过（另记重开弹窗现象）** | 紧接前次 `SIGTERM` 启动时曾触发 macOS AppKit 崩溃重开模态窗阻塞 CEF UI 线程（`/json/list` 超时返回 `Connection / NotExecuted`）；使用标准 `-ApplePersistenceIgnoreState YES` 启动后 13 s 内完成 `web_ready_cdp`、8 步零句柄配方（`A0→A1`、`cleanups: 1`、更新与移除）与 `shadow` + `adopted-stylesheet` | `leftover=0` |
| 5 | macOS | `Zen Browser` `1.27.1b` | Gecko / `gecko-bidi` | — | **完整通过（自有本机页）** | `web_ready_bidi`；`--context guest-view` 快速失败 `Unsupported`（`session.new` 增量 `0`）；默认 `targets` 零 `script.evaluate`（5 目标），`--title-contains` 跳过 3 个特权页后仅 `2` 次求值命中真实 `document.title`；9 步零句柄配方全程仅 **`1` 次 `session.new` / `1` 次 `session.end`**；严格 `style-src 'none'` 拦截默认 `<style>` 返回 `PolicyBlocked`（退出码 `4`）而 `adopted-stylesheet` + `shadow` 通过 | `leftover=0` |
| 6 | macOS | `Hoppscotch` `26.11.1`（负向对照，未启动） | WKWebView / 无可用路线 | — | **只读负向对照确认** | `inspect-app` 识别 `system-webview` / `wkwebview`、`supported_routes: []`、`reason_codes: ["hardened_runtime_blocks_dyld"]`；`launch-plan` 返回 `Unsupported / NotExecuted`（退出码 `3`），直接复核 [D-030](../../DECISIONS.md#d-030) 与 [webkit-backend.md](../../webkit-backend.md) 固化的 macOS Hardened Runtime OS 安全墙 | 未启动 |
| 7 | Windows | `draw.io` `32.6.10.0` | Electron / `cdp` | `P02-WIN`（同版本） | **完整通过** | `web_ready_cdp`、`L1 fast-hit`、`eval undefined -> null`、8 步零句柄配方（`A0→A1`、`rgb(37, 99, 235)`、`cleanups: 1`、更新与移除）与 `shadow` + `adopted-stylesheet` 全通 | `leftover=0` |
| 8 | Windows | `Devin` `3.12.43` | Electron / `cdp` | `W01-WIN`（同版本） | **完整通过（含 Trusted Types 对照）** | 真实商业严格 Trusted Types 对照：`html_mode="inner-html"` 被拦截返回 `PolicyBlocked`（退出码 `4`，`This document requires 'TrustedHTML' assignment`），`html_mode="dom"` 8 步零句柄配方与 `shadow` + `adopted-stylesheet` 全部通过；工作台页面 `visibleDialogCount: 0` | `leftover=0` |
| 9 | Windows | `Pot` `3.0.7` | WebView2（Tauri） / `webview2`（**免 CDP**） | `W07-WIN`（同版本） | **完整通过** | 零调试参数、零 CDP 端口（`activeCdpPorts: []`）；发现 3 个真实 WebView2 视图且 `get_DocumentTitle == document.title`；`--context sub-frame` `26 ms` 快速 `Unsupported`（**`0` 次 Frida 附着**）；单次 `eval undefined -> null` 仅 **`1` 次附着（`-50%`）**；4 步挂载配方 **`8` 次附着（`-33%`）**、3 步清理配方 **`6` 次附着（`-33%`）**；`shadow` + `adopted-stylesheet` 通过（`1` 次附着）；`maxPostExitWaitMs: 0`，宿主存活、`leftoverRequestDirs: []` | `leftover=0` |
| 10 | Windows | `Hoppscotch` `26.11.1` | WebView2（Tauri） / `webview2`（**免 CDP**） | `W06-WIN`（同版本） | **完整通过** | 与 macOS 同版本 `26.11.1` 形成直接双端对照：零调试参数、零 CDP 端口；单视图 `http://app.hoppscotch/` 真实标题匹配；`--context sub-frame` `26 ms` 快速 `Unsupported`（`0` 附着）；单次 `eval` `1` 次附着；4 步挂载 **`8` 次附着（`-33%`）**、3 步清理 **`6` 次附着（`-33%`）**；`shadow` + `adopted-stylesheet` 通过；`maxPostExitWaitMs: 0`，宿主存活 | `leftover=0` |
| 11 | Windows | `LibreWolf` `162.0-1` | Gecko / `gecko-bidi` | — | **完整通过（自有本机页）** | `web_ready_bidi`、`L1 fast-hit`、`--context guest-view` 快速 `Unsupported`、`--title-contains` 懒加载真实 `document.title` 命中、9 步零句柄配方（`A0→A1`、`undefined -> null`、更新与移除）与严格 `style-src 'none'`（`PolicyBlocked` 对比 `adopted-stylesheet` + `shadow`）全通；注：LibreWolf 加固配置 `librewolf.cfg` 屏蔽 `dump`，Trace 日志不可读（`traceLogAvailable: false`），BiDi 单连接复用日志计数由 macOS `Zen 1.27.1b` 与 `T-149` `Firefox 160.0` 直接证实 | `leftover=0` |

### 批次子集计数与 `m8-v1` 可比项并行报告

按 [regression.md](../m8-baseline/regression.md) 要求，本批仅覆盖 `10` 款商业样本 + `1` 组负向对照（不将子集通过率外推至 `m8-v1` 完整 `51` 项分母，亦不因旧批次未验证项在本批通过而断言旧版存在缺陷）：

- **本批自身分母（10 款可启动商业软件）**：`9` 款完整通过（含 `Super Productivity` 运行时注入完整通过但保留首启导览层标注、`Zen`/`LibreWolf` 限自有本机页）、`1` 款预期部分通过（`Sigil` 因宿主默认关闭预览脚本）、`0` 款产品失败、`0` 款确认回归；另 `1` 组只读负向对照（macOS `Hoppscotch` `26.11.1`）如期拒绝。
- **跨平台同款对照组**：
  - **`P02` `draw.io`**：`m8-v1` 为双端完整通过（macOS `32.8.0` / Windows `32.6.10.0`）；本批为双端完整通过（macOS 漂移至 `32.8.8`，Windows 保持 `32.6.10.0`），稳定无回归。
  - **同版 Tauri 系统 WebView 双端对照（`Hoppscotch` `26.11.1`）**：macOS 因 Hardened Runtime 明确拒绝（`hardened_runtime_blocks_dyld`）；Windows 免 CDP `--backend webview2` 完整通过并实证 `-33%` 附着降幅。
- **历史 `m8-v1` 未验证项在本批产生的新增有效测量（不计作旧版缺陷）**：
  - `P05-MAC` `Super Productivity` `16.5.3`：旧批因可见首启对话框停在页面角色；本批证实隔离模式下可稳定完成运行时 8 步零句柄配方与清理，同时客观保留可见 Shepherd 导览层观察。
  - `W01-WIN` `Devin` `3.12.43`：旧批因可见对话框停在页面角色；本批在隔离 Profile 工作台页无阻塞对话框，并实证严格 Trusted Types `PolicyBlocked` 对比 `html_mode="dom"` 全通。
  - `W06-WIN` `Hoppscotch` `26.11.1` 与 `W07-WIN` `Pot` `3.0.7`：旧批在准入阶段排除未测；本批通过独立临时 `WEBVIEW2_USER_DATA_FOLDER` + `APPDATA`/`LOCALAPPDATA` 隔离启动，在免 CDP `--backend webview2` 路线完成全链路闭环（注：仅作受控测试隔离实证，不推翻 `m8-v1` 原锁定准入口径）。

### 运行过程透明度记录

按回测审计口径，全部中间运行均如实记录：

1. macOS 首批运行（`t151-macos-2026-12-25T14-18-46-349Z`）因测试脚本 `panel.js` 误写裸变量 `root`（应为 `context.root`）触发预期 `ReferenceError`；修正测试脚本后重跑（`t151-macos-2026-12-25T14-22-30-086Z`），`draw.io`、`Super Productivity`、`Sigil`、`Zen` 均一次收口。
2. macOS 第二次运行中 `ONLYOFFICE` 紧接第一次 `SIGTERM` 后启动，macOS AppKit 恢复弹窗阻塞 CEF UI 线程导致 `/json/list` 超时；独立补跑（`t151-macos-onlyoffice-2026-12-25T14-25-40-001Z`）加传 `-ApplePersistenceIgnoreState YES`（不改动任何用户文件）后 13 s 完整通过。
3. Windows 首批运行中 `LibreWolf` 全部 9 步零句柄配方已通过，仅因 `librewolf.cfg` 禁止 `dump` 导致测试脚本日志断言 `0 !== 1` 中断在 CSP 步骤之前；独立补跑（`librewolf-complete-2026-12-25T14-28-33-538Z`）补齐严格 `style-src 'none'` 与 `shadow`/`adopted-stylesheet` 闭环并如实标注 `traceLogAvailable: false`。

## D-030 门禁遥测与 M-011 评估结论

| 评估维度 | 本批 10 款商业软件实测遥测 | 结论与触发状态 |
| --- | --- | --- |
| **`D-030` 门禁 1：`PayloadBinding.ready_when`**（SPA `DOMContentLoaded` 后二次水合竞态） | 仅 macOS `draw.io` `isolated-sandbox` 自动拉起瞬间观测到初始 `<title>` `"Flowchart Maker & Online Diagram Software"` 短暂出现（随后水合为 `"Untitled Diagram - Page-1"`，节点增量 `+8`）；其余 9 款在 `t0`→`t+3.5s` 均无标题跳变或水合失败，且现有 `TargetSelector` + `wait_ms` 已覆盖标题/URL 等待；`Super Productivity` 的 Shepherd 层属于首启业务导览而非 DOM 竞态 | **暂不触发（HOLD）** — 保持 `D-030` 延迟口径，当前无需引入新的等待 DSL |
| **`D-030` 门禁 2：WebView2 `P-002`**（`CallDevToolsProtocolMethod` / 跨源子帧支持） | 两款真实商业 Windows WebView2（Tauri）应用 `pot.exe`（3 视图）与 `hoppscotch-desktop.exe`（1 视图）实测 `domIframeCount` 均为 **`0`**，全部通过现有 COM `ExecuteScript` 完成闭环且实现 `-33%` 附着降幅与 `0 ms` 退出等待 | **未触发（HOLD）** — 无真实商业 WebView2 子帧刚需证据，不立项 `P-002` |
| **静态识别缺口遥测（按本轮口径仅记录，不修补源码）** | ① macOS `/Applications/Doubao.app`（`2.41.16`）：外层原生启动器包裹 `Contents/Helpers/豆包.app` 与 `Contents/Helpers/Doubao Browser.app`，顶层 `inspect-app` 返回 `Unsupported`（退出码 `3`）；② Windows `android-studio\bin\studio64.exe`（`261.23567.138.0-AI`）：未探测兄弟目录 `..\jbr\bin\jcef.dll`，返回 `Unsupported`（退出码 `3`），而 macOS JetBrains 包可识别 `cef`；③ 顺带观察到 macOS `Zen.app` `inspect-app` 的 `alternate_executables` 包含 15 个带可执行位的 `.dylib`（不影响主可执行选中） | **轻量单点候选（非阻塞）** — 不足以支撑重型里程碑，可在需要时单独以小任务收口 |

### 综合判断：暂不开设 `M-011`

`M-010` 核心通用注入引擎在双端 5 大主流引擎家族（`Electron`、`QtWebEngine`、`CEF`、`Gecko`、`Windows WebView2`）的真实商业软件隔离回测中零回归通过，`D-030` 预留的两项重型演进门禁（`ready_when` 与 WebView2 `P-002`）均未被真实样本触发。建议保持当前核心冻结稳态，不盲目开设 `M-011`；仅在需要覆盖外层壳包装应用或 Windows JetBrains JCEF 静态发现时，安排一次轻量静态识别补齐任务。
