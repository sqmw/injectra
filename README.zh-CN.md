# Injectra

**为基于 Web 的桌面应用补充可复用的扩展能力。**
**Retrofitting extensibility into Web-based desktop applications.**

[English](README.md) · [简体中文](README.zh-CN.md) · [使用指南与 Agent 手册](docs/usage-and-agent-guide.md) · [论文](https://arxiv.org/abs/2611.20713) · [文档入口](docs/README.md) · [验证矩阵](docs/compatibility/current-matrix.md)

Injectra 是一套 **Rust CLI 与可复用代码注入基础设施**，将使用者提供的 JavaScript、HTML、CSS 送入可接入的桌面 Web UI 上下文。它把应用接入与增强逻辑分开：不同增强可以复用目标发现、目标绑定、代码执行、增量迭代和诊断反馈，减少重复搭建接入链路的工作。

使用自己的编辑器修改代码，直接在**真实应用窗口**中查看效果。Injectra 负责接入与执行；载荷作者负责选择器、应用业务行为、重渲染覆盖与脚本副作用。

## 论文与引用

Qin Sun (2026). *Injectra: Retrofitting Extensibility into Web-Based Desktop Applications*. arXiv:2611.20713 [cs.SE].

[arXiv 论文页](https://arxiv.org/abs/2611.20713) · [PDF 全文](https://arxiv.org/pdf/2611.20713) · [BibTeX](https://arxiv.org/bibtex/2611.20713) · [DOI](https://doi.org/10.48550/arXiv.2611.20713)

点击仓库侧栏的 **Cite this repository** 即可复制论文引文。报告使用本软件得到的结果时，请同时注明实际使用的 Git 提交或标签。[引用元数据](CITATION.cff)

## 提供什么

| 能力 | 用途 |
| --- | --- |
| runtime 运行期注入 | 通过进程回环端口与协议探活发现运行中的应用（`web_ready_cdp` / `web_ready_bidi`），用 `session wait` 等待引擎或 CDP 就绪，再用 `targets`（`--url-exact`/`--url-prefix`/`--url-glob`/`--url-exclude-glob`/`--title-exact`/`--title-contains`/`--title-glob`/`--context`/`--ignore-case`）筛选页面。CDP 和 Gecko BiDi 支持子帧选择。可选的 Windows WebView2（支持按 STA 线程编组与 `get_DocumentTitle` 真实标题）、Electron Gadget、WKWebView 和 Windows MSVC V8 路线各有接入前提。 |
| 会话与配方 | 在显式会话中使用 `preload`。通过 `recipe compile`、`recipe verify` 和 `recipe run` 跨启动执行全生命周期无状态操作（`apply`/`preload`/`remove`/`list`/`eval`/`state` 与单次运行内 `bind_as` → `target_alias` 身份复验），配方不保存瞬态进程、端口或页面 ID。 |
| 轻量 pre-runtime 与跨引擎零改包 `dev` | 对**派生应用副本**准备少量 Bootstrap 引导（`prepare` / `dev --artifact`），或直接零改包连接运行态通道（`dev --port` / `--backend gecko-bidi|webview2|electron-gadget|webkit`，外部缓存锁/Journal 隔离且 Frida 空闲零附着）；日常修改载荷无需重新准备应用，静态受限布局（如 `.jsc`/系统 WebView）给出结构化 `reason_codes` 与 `suggested_routes` 切层引导。 |
| 单一共享 Web runtime | 加载 JS/HTML/CSS、按相同 ID 更新 Bundle，并提供自有节点移除和已登记的清理回调。 |
| 明确的执行反馈 | 保留目标身份、零命中时输出 `observed`/`rejected_by`/`samples` 选择器诊断，并区分 `NotExecuted`、`Executed`、`Unknown`；不自动重放不确定结果。 |
| 可替换的接入实现 | 协议、宿主布局、平台操作和执行域分别隔离；通过通用结构、PE 导入表与二进制特征识别 `Electron`（含 Fuse v1 位）、`QtWebEngine`、`CEF`/`JCEF`、`NW.js`、`CustomChromium`、`Gecko` 与系统 WebView，不在共享 runtime 按应用品牌分支。 |

**两种时机，同一执行路径：** runtime 连接已有入口；pre-runtime 在开发实例启动前建立入口，后续页面更新继续复用 Web 契约与共享 runtime。

## 架构

```mermaid
flowchart TD
    CLI["Rust CLI"] --> APP["应用用例 / dev 执行循环"]
    CLI --> RECIPE["HostRecipe + PayloadBinding"]
    RECIPE --> APP
    CLI --> WAIT["session wait"]
    WAIT --> HOST["宿主就绪状态"]
    APP --> SELECT["目标筛选"]
    SELECT --> WEB
    APP --> RT["Bundle + 共享 runtime 程序"]
    RT --> WEB["WebBackend / WebSession"]
    WEB -.-> PRELOAD["会话预载（受支持的顶层页面）"]
    WEB --> CDP["CDP（顶层页与子帧）"]
    WEB --> GECKO["Gecko BiDi"]
    WEB --> WV2["WebView2（Windows x64）"]
    WEB --> GADGET["Electron Gadget / V8 桥接"]
    WEB --> WK["WKWebView 桥接"]
    WEB --> BOOT["Bootstrap 通道"]
    CLI --> PREP["prepare：宿主 / 资源格式 / 平台"]
    PREP --> COPY["派生开发应用"]
    COPY --> BOOT
    CDP --> PAGE["选定的真实应用页面 / 子帧"]
    GECKO --> PAGE
    WV2 --> PAGE
    GADGET --> PAGE
    WK --> PAGE
    BOOT --> PAGE
```

通用 `core` 只包含身份、能力、错误与执行确定性，不预设页面、JavaScript 或 JSON。`web` 定义页面执行；独立 `native` 域定义进程、目标地址和内存操作契约。**通用原生进程内存访问尚未实现。** 平台和宿主准备与通用核心分开。详见[执行域边界](docs/architecture/boundaries.md)与[代码地图](docs/architecture/code-map.md)。

## 实现与验证范围

| 方向 | 当前证据与边界 |
| --- | --- |
| macOS | 仅 Apple Silicon。CDP、Electron Gadget、WKWebView 有指定版本与接入条件下的夹具或应用验证；Intel Mac 不在当前范围。 |
| CLI `prepare` / `dev` | macOS 与 Windows x64 全部 5 类 Electron 布局（`directory`、`asar`、`nested-asar`、`esm`、`esm-asar`）夹具及商业宿主（macOS `draw.io`、`Logseq`、`Folo`、`Super Productivity`、`Obsidian`、`Anytype`、`抖音`；Windows `draw.io`、`Folo`、`Logseq`、`Super Productivity`、`Claude`、`Devin`、`VS Code`、`CocosDashboard`），以及 Windows `QQ` `session attach-v8 --bootstrap-output` → `--backend bootstrap` / `dev`。零改包运行态 `dev` 已覆盖 CDP（Electron、CustomChromium、CEF、QtWebEngine、NW.js）、Gecko BiDi（`Firefox`、`Zen`、`LibreWolf`）、Windows WebView2（Tauri / Go Wails / .NET Blazor 三框架 5 款商业软件）、非加固 macOS WKWebView（`Tiny RDM`）与 macOS `electron-gadget`（`Electron 36.4.0`）。未支持布局（如 `.jsc` 字节码）明确拒绝。 |
| Trusted Types / CSP | 声明式安全 DOM 挂载（`html_mode: "dom"`，拦截 `<script>`、`on*` 与 `iframe[srcdoc]` 并兼容 XHTML/XML 命名空间）、静默 `style-src` 拦截检测（`style.sheet === null` → `PolicyBlocked`）、显式 opt-in `css_mode: "adopted-stylesheet"` 与 `mount_mode: "shadow"` 已在真实 Electron 45.2.1（`trusted-types 'none'` 与 `style-src 'none'`）、Firefox 160.0（`style-src 'none'`）、纯 WPF WebView2（`shadow` + `adopted-stylesheet`）及真实商业宿主（macOS `Devin.app`、Windows `Devin`、Windows `Quark`）完成实机验收。 |
| Windows | 既有历史批次（`T-043`/`T-044`）的 **38 款安装应用中，35 款取得页面注入证据**（包含本机 CLI/CDP、Gecko 测试客户端与早期实验 Bootstrap/V8，历史计数原样保留）。后续以正式 CLI 完成的代表商业宿主回测单列于 `T-088`。 |
| Windows 缺口 | 优酷：启动/Widevine 依赖失败；百度网盘、企业微信：观测到原生欢迎/登录窗口时仍未取得 Web 入口。FlowUs、Manus 按用户要求另行跳过。 |
| [配方重放](docs/validation/m6-recipe.md) | macOS 和 Windows 的自有 Electron 45.2.1 副本通过 CDP 重放（M-009/M-010 已在双端验证 7 步零句柄 `bind_as` → `target_alias` 全生命周期重放）。M-006 原批次（WebView2 Runtime 159.0.4402.55）中，Win32 自有宿主经 `webview2` 通过而 WinForms 失败；M-009（[T-143](docs/archive/T-143.md#t-143) / [T-144](docs/archive/T-144.md#m-009)）与 M-010（[T-147](docs/archive/T-147.md#t-147) / [T-149](docs/archive/T-149.md#m-010)，WebView2 Runtime 159.0.4402.78）已在 Win32、WinForms 与自有纯 WPF 三类 WebView2 宿主上全通免 CDP 多操作配方重放，实测真实 `ICoreWebView2::get_DocumentTitle` 标题、配方 Frida 附着直降 33%（`12→8` / `9→6`，单次 `eval` `2→1`）、`--context sub-frame` 零附着快速返回 `Unsupported`、退出后管道等待 0 ms、无残留（WinUI 3 因验证机未安装 `Microsoft.WindowsAppSDK` 尚未实机验证）。详见 [WebView2 计时与清理](docs/validation/m7-webview2-latency.md)和单列的 [Electron 管道限制](docs/dev.md#machine-output)。 |
| Gecko | 正式 Firefox WebDriver BiDi CLI 后端（`--backend gecko-bidi`）已在 macOS Firefox 160.0 与 Windows x64 Firefox 160.0（含运行中实例 `web_ready_bidi` 发现、`session wait --stage web-ready-bidi`、单次运行 BiDi 连接槽复用使 5 步零句柄 `recipe run` 仅 1 次 `session.new`/`session.end`、预过滤懒加载真实 `document.title`、`guest-view` 快速 `Unsupported`、严格 `style-src 'none'` / `adopted-stylesheet` / `shadow`，以及 Unix `SIGTERM` 与 Windows `CTRL_BREAK_EVENT` 跨导航 `preload` 立即释槽）完成双端实机验证；Thunderbird Marionette 仍为独立测试客户端路线。 |
| Linux 与原生内存 | 没有 Linux 真实应用兼容性声明；原生内存操作仅有自有缓冲区合同测试。 |

验证单位是**版本 × 平台 × 路线 × 页面 × 验证合同**。存在 DLL、开放端口、附加成功或测试替身通过，都不等于页面执行成功。不同历史批次不合并成一次实验；本页不宣称一个统一的 macOS 成功率。

证据与手册入口：[使用指南与 AI Agent 调用手册](docs/usage-and-agent-guide.md)、[当前矩阵](docs/compatibility/current-matrix.md)、[M-012 双端 7 引擎商业矩阵报告](docs/validation/m12-commercial-matrix/README.md)、[M-011 pre-runtime 报告](docs/validation/m11-pre-runtime/README.md)、[M-008 双端应用基线](docs/validation/m8-baseline/README.md)。

## 快速开始

[mise.toml](mise.toml) 声明 Rust **1.93.0**、Node **24.6.0**；Rust CLI 构建还需要本机链接工具。Node 用于开发检查和可选准备工具；编译后的 CDP CLI 无需 Node 或 Frida。

```sh
git clone https://github.com/sqmw/injectra.git
cd injectra
make build
make run ARGS="--help"

# 或安装独立 Release 可执行文件（第一方助手脚本均已内嵌）：
cargo install --path crates/cli --locked
# 也可直接按标签安装（无需先克隆源码）：
cargo install --git https://github.com/sqmw/injectra --tag v0.2.0 --locked injectra-cli
```

默认缓存根在 Unix 为 `${XDG_CACHE_HOME:-$HOME/.cache}/injectra`，在 Windows 为 `%LOCALAPPDATA%\injectra`；`INJECTRA_CACHE_DIR` 覆盖缓存根，`CARGO_TARGET_DIR` 覆盖构建目录。运行数据放仓库外。

### runtime：发现、选择、应用

下列 CDP 示例要求应用已开放获授权的**回环调试入口**。启动规划为只读操作。可选 Gadget 与 WKWebView 会话有独立前提。

```sh
make run ARGS="inspect-app --app PATH --port 9222"
make run ARGS="launch-plan --app PATH --port 9222"
make run ARGS="targets --port 9222"
make run ARGS="apply --port 9222 --target PAGE_ID --bundle MANIFEST_PATH"
make run ARGS="list --port 9222 --target PAGE_ID"
make run ARGS="eval --port 9222 --target PAGE_ID --expression 'document.title'"
make run ARGS="remove --port 9222 --target PAGE_ID --id BUNDLE_ID"
# 可选 Gadget/WKWebView 会话（需先运行 make setup-frida 与 make setup-gadget）：
make run ARGS="session launch --app APP_BUNDLE --route webkit"
make run ARGS="session verify --session SESSION_JSON --route webkit"
# 机器调用方可使用 --machine 获取单行 JSON 信封及按确定性区分的退出码（0/2/3/4/5）。
make run ARGS="--machine targets --port 9222"
```

路径含空格时，直接调用构建后的二进制并正确引用参数。Windows 原生 CDP 构建可使用 PowerShell：

```powershell
cargo build --workspace --locked --target-dir "$env:LOCALAPPDATA\Injectra\build"
$Injectra = "$env:LOCALAPPDATA\Injectra\build\debug\injectra.exe"
& $Injectra targets --port 9222
& $Injectra apply --port 9222 --target '<PAGE_ID>' --bundle '<MANIFEST_PATH>'
```

Electron、CEF 或定制 Chromium 应用需要提供可用的页面入口才能使用 CDP。详见[CLI 使用](docs/dev.md)、[可选 Frida 后端](docs/frida-backends.md)、[WKWebView 条件](docs/webkit-backend.md)。

### 等待就绪、跨导航预载与配方重放

以下检查使用已授权的测试应用。将应用路径、页面标题和回环端口替换为实际值，`injectra` 表示构建后的 CLI。

```sh
injectra session wait --app "$APP" --stage web-ready-cdp --wait-ms 15000
# Gecko BiDi 宿主（Firefox / Zen / LibreWolf）：
injectra session wait --app "$APP" --stage web-ready-bidi --wait-ms 15000
injectra targets --port 9222 --title-contains "Fixture" --wait-ms 5000
injectra preload --help
injectra recipe compile --help
injectra recipe verify --help
injectra recipe run --help
```

- **等待就绪**时，即使已达到 `web-engine-loaded` 阶段，页面也可能尚未出现。可用 `--url-exact`、`--url-prefix`、`--url-glob`、`--url-exclude-glob`、`--title-exact`、`--title-contains`、`--title-glob`、`--context` 与 `--ignore-case` 过滤 `targets`，再核对目标。过滤结果可能有多个。
- **跨导航预载**由 `preload` 显式持有受支持的 CDP 或 Gecko BiDi 顶层会话。默认应用到当前页面，并在会话存续期间为后续文档注册预载。`--skip-initial-apply` 跳过当前页面，正值 `--duration-ms` 限定时长。结束会话不会撤销任意脚本副作用。
- **配方重放**时，`recipe compile` 为应用和路线生成无状态 `HostRecipe`（可选 `--env` 与 `--executable-override`），`recipe verify` 核对兼容性。`recipe run` 通过 `--host` 读取宿主配方，通过 `--binding` 读取一份或多份外部 `PayloadBinding`，支持 `apply`、`preload`、`remove`、`list`、`eval`、`state` 与单次运行内 `bind_as` → `target_alias` 实时身份复验。绑定按顺序执行，`ExactOne` 遇到歧义即拒绝。后续失败时可能已有操作执行，重试前先看[执行确定性](docs/dev.md#machine-output)。
- **Windows WebView2** 的独立路线 `--backend webview2` 要求 Windows x64 宿主已运行并加载 WebView2，且已准备 [Frida 环境](docs/frida-backends.md)。用 `--app` 或 `--pid` 指定获授权的实例。该路线按 STA UI 线程分组编组并读取 `ICoreWebView2::get_DocumentTitle` 真实标题，只声明页面求值能力，不提供子帧或预载支持，无需 CDP 端口或重启应用。

详见 [CLI 选项](docs/dev.md#runtime-access)、[配方兼容性](docs/dev.md#recipe-compatibility)与[双端验证报告](docs/validation/m6-recipe.md)。

### pre-runtime：准备一次，修改外部增量

当前流程针对已支持的 **macOS 与 Windows Electron** 布局（`directory`、`asar`、`nested-asar`、`esm`、`esm-asar`）：

```sh
# macOS / Unix（Windows 无 make 时直接执行 node 命令）：
make setup-preparation   # 或：node scripts/setup-preparation-tools.mjs
# APP 为原应用；DERIVED_DIR 为新派生目录；BUNDLE_MANIFEST 为外部载荷。
# ARTIFACT_JSON 使用 prepare 返回的 artifact_file。
injectra prepare --app "$APP" --output "$DERIVED_DIR" --data-mode isolated
injectra dev --artifact "$ARTIFACT_JSON" --bundle "$BUNDLE_MANIFEST"
```

其中 `injectra` 表示构建后的可执行文件。原安装保留；`dev` 首先执行当前载荷，再监听声明的 JS/HTML/CSS，编辑器保存后更新选定真实页面。多页面须明确选择，页面重建或关闭后停止当前更新会话。Ctrl-C 停止 CLI 连接，不撤销任意 JS，也不自动退出 App。共享数据模式需针对该应用明确接受。详见[dev 语义](docs/architecture/dev-mode.md)与[完整命令](docs/dev.md)。

## 外部 Bundle 与插件归属

manifest v1 包含 `version: 1`、唯一 `id` 和相对 `js` / `html` / `css` 资源路径（至少一项资源非空），并支持可选 `html_mode`（默认 `"inner-html"`；在启用 Trusted Types / 严格 CSP 的页面可显式设为 `"dom"`，由纯 Rust 编译为安全 DOM 节点树并以 `createElement`/`createElementNS`/`createTextNode` 挂载，策略拦截会以 `PolicyBlocked` 与用户脚本异常分离报告）。JS 以 async 函数体执行，支持可选 `context.root` 与 `context.onCleanup(callback)`。执行前检查路径、文件大小、版本和 ID，详见[Bundle 合同](docs/dev.md)与[依赖减重评估](docs/architecture/dependency-reduction.md)。

**所有实际插件和可分发示例归独立 `web-ui-plugins` 仓库。** 本库只保存注入器、接入实现、共享 runtime 和最小测试夹具，不内置应用插件目录；请传入外部 manifest，不复制插件进 Injectra。


## 开发与检查

```sh
make setup-tests       # 锁定依赖安装到仓库外缓存
make check             # Rust格式/lint/测试、Web测试、架构与文档
make test-electron     # 独立Electron夹具，不操作用户应用
make test-recipe       # 自有 Electron 配方夹具
make check-workspace   # Windows CI 隔离检查，也可在 macOS 运行
make setup-preparation
make test-preparation  # 显式准备与dev验收
```

[手动 CI 工作流](docs/github.md)运行源码检查与受控合同。Rust 测试使用 Python 运行只读写本地文件的助手夹具。[隔离工作区检查](docs/dev.md#workspace-contracts)需要 Python 3.11+，会在仓库外按两份锁文件安装 Node 测试环境。真实应用测试须明确授权并指定精确目标。

## 责任边界

- 载荷是受信任的本地代码，不是沙箱扩展，权限受目标页面可用能力决定。
- `remove` 与已登记清理只负责拥有的资源，不保证撤销任意外部或持久化副作用；替换失败不自动恢复旧 Bundle。
- `Unknown` 不会自动重放。没有活动的 `preload` 会话时，导航或页面重建后须重新发现并显式执行。
- 常驻后台守护、会话结束后自动重注入、插件市场、内置编辑器/工作台、任意 JS 回滚和应用业务适配不在当前产品范围。

## 贡献、支持与许可

协作前阅读[贡献指南](CONTRIBUTING.md)、[支持说明](SUPPORT.md)、[安全说明](SECURITY.md)及[行为规范](CODE_OF_CONDUCT.md)。请把可复现的引擎/入口失败与载荷专属 UI 行为分开报告；参考增强的修改属于其独立项目。

项目使用 [Apache-2.0](LICENSE)，第三方组件保留各自许可。

[GitHub repository configuration and checks / GitHub协作配置](docs/github.md)
