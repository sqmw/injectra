# Injectra 使用指南与 AI Agent 调用手册

本页面向人类使用者与 AI Agent，提供 **30 秒路由决策表**、**可复制端到端工作流与 JSON Schema**、**`--machine` 退出码状态机**、**隔离与环境变量避坑表**以及**开箱即用的 Agent 提示词模板**。完整协议细节与 CI 契约见 [dev.md](dev.md)，跨引擎实测边界见 [current-matrix.md](compatibility/current-matrix.md)。

> **核心定位（[D-007](DECISIONS.md#d-007)）**：Injectra 只提供通用注入基础设施与共享 Web Runtime；实际业务插件与载荷保存在独立外部目录（如 `web-ui-plugins`），通过 `--bundle <MANIFEST>` 显式传入。载荷是受信任的本地代码，不构成安全沙箱。

<a id="route-matrix"></a>
## 1. 30 秒路由决策表（先只读 `inspect-app` + `session discover`）

始终先对目标应用运行只读探测（不启动、不改包）：

```sh
injectra --machine inspect-app --app "<APP_PATH>" --port 9222
injectra --machine session discover --app "<APP_PATH>"
```

根据返回的 `host_family`、`engine`、`routes[].supported`、`reason_codes` 与 `host_stage` 选择唯一正确路线：

| `inspect-app` 识别结果 | 推荐首选路线 | 启动 / 接入命令 | 后续交互 / 配方命令 | 关键前提与边界 |
| --- | --- | --- | --- | --- |
| **Electron**（CDP 可用） | **运行时 `cdp`**（零改包） | `injectra session launch --app "<APP>" --route cdp --port 9222 --user-data-dir "<DIR>"` | `dev --port 9222` / `targets --port 9222` / `recipe run --host` | 注意 `session launch` 默认 `--route` 是 `electron-gadget`，必须显式写 `--route cdp` |
| **Electron**（无外部调试口 / CDP 被应用层剥离 / 启用 Fuse） | **准备期 `prepare` → `bootstrap`** | `injectra prepare --app "<APP>" --output "<DERIVED_DIR>" --data-mode isolated` | `dev --artifact "<ART>" --bundle "<M>"`；实例运行后可用 `--backend bootstrap --artifact "<ART>"` 或 `recipe run --artifact "<ART>"` | 仅改派生副本，原包不动；`.jsc` 字节码或 `sandboxed` 宿主将返回 `suggested_routes`；`preload` 不支持 `bootstrap`（退出码 `3`） |
| **Electron（Windows 已运行且导出 V8 符号）** | **运行期 `windows-v8` → `bootstrap`** | `injectra session attach-v8 --app "<APP>" --bootstrap-output "<DIR>"`（或 `--pid <PID>`） | 同上 `--backend bootstrap --artifact "<ART>"` / `dev --artifact` | 免重启附加；多主实例时保守拒绝并列出候选 PID |
| **CustomChromium / CEF / NW.js** | **运行时 `cdp`**（零改包） | `injectra session launch --app "<APP>" --route cdp --port 9222 --user-data-dir "<DIR>"` | `dev --port 9222` / `targets --port 9222 [--include-frames]` / `recipe run` | Chromium 136+ 必须传非默认 `--user-data-dir`；macOS CEF 如遇崩溃重开弹窗可附加 `-ApplePersistenceIgnoreState YES`；**JCEF 为纯附着模式**（`inspect-app` 省略 `launch_plan`，`launch-plan`/`session launch`/`isolated-sandbox` 均按 `jcef_jvm_debug_property` 返回 `Unsupported`），需外部以 JVM `-Dide.browser.jcef.debug.port=<PORT>` 启动后用 `cdp` 或 `recipe compile --data-mode user-profile`（`allow_attach_running=true`、无 `--arg`/`--env`）附着 |
| **QtWebEngine** | **运行时 `cdp`（环境变量激活）** | `injectra session launch --app "<APP>" --route cdp --port 9222 --user-data-dir "<DIR>"` | `dev --port 9222` / `targets --port 9222` / `recipe run` | 自动设 `QTWEBENGINE_REMOTE_DEBUGGING` + `QTWEBENGINE_CHROMIUM_FLAGS=--remote-allow-origins=*` 且不传 `--user-data-dir` argv，并自动用隔离环境变量定向 profile |
| **Windows WebView2**（Tauri / Wails / .NET Blazor / WPF / WinForms / Win32） | **免 CDP `--backend webview2`**（免重启！）或 `cdp` | **直接附加运行中实例**（零调试参数）；或设 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 走 `cdp` | `targets --backend webview2 --app "<APP>"`（或 `--pid <PID>`）/ `dev --backend webview2 --pid <PID>` / `recipe run` | 仅 Windows x64，需 `node scripts/setup-frida.mjs`（或设 `INJECTRA_FRIDA_PYTHON` 指向 Python 3.13 + `frida==17.25.2`）；不支持子帧与 `preload`；`dev` 模式下空闲零附着 |
| **macOS WKWebView**（未启用阻断性 Hardened Runtime，如 ad-hoc 签名 / 自研构建） | **`--backend webkit`** | `injectra session launch --app "<APP>" --route webkit --gadget "<DYLIB>" --output "<SESS_JSON>"` | `targets --backend webkit --session "<SESS>"` / `dev --backend webkit --session "<SESS>"` | 需 `make setup-frida`（或 `node scripts/setup-frida.mjs`）+ `make setup-gadget`；`dev` 空闲零附着 |
| **macOS WKWebView**（公证发行版，`hardened_runtime_blocks_dyld`） | **OS 安全墙，停止** | 不可通过外部 `DYLD_INSERT_LIBRARIES` 注入 | — | 诚实报告 OS 限制，不绕过 Hardened Runtime |
| **Gecko**（Firefox / Zen / LibreWolf） | **`--backend gecko-bidi`** | `injectra session launch --app "<APP>" --route gecko-bidi --port 9222 --user-data-dir "<DIR>"` | `targets --backend gecko-bidi --port 9222` / `dev --backend gecko-bidi --port 9222` | 自动注入 `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1`；同实例仅 1 个活动 BiDi 会话槽，`dev`/`preload` 持有期间勿并发调短命令 |

<a id="workflows"></a>
## 2. 三条端到端可复制工作流

### 工作流 A · 实时热更新开发（`dev`）

**1) 零改包运行态 `dev`（支持所有已开放控制面的主流引擎）**：

```sh
# Chromium / Electron / CEF / QtWebEngine / NW.js（CDP）
injectra dev --port 9222 --bundle /path/to/manifest.json --reapply-on-reload

# Firefox / Zen / LibreWolf（Gecko BiDi）
injectra dev --backend gecko-bidi --port 9222 --bundle /path/to/manifest.json --reapply-on-reload

# Windows WebView2（免 CDP、免重启、空闲 0 附着）
injectra dev --backend webview2 --pid 12345 --bundle /path/to/manifest.json

# macOS WKWebView（已通过 session launch 建会话，空闲 0 附着）
injectra dev --backend webkit --session /path/to/session.json --bundle /path/to/manifest.json
```

**2) Electron `pre-runtime` 准备与实时开发（适用于无外部 CDP 口或剥离调试开关的 Electron 应用）**：

```sh
# 源码仓安装（macOS/Unix 用 make，Windows 无 make 时直接执行 node 脚本）：
make setup-preparation   # 或：node scripts/setup-preparation-tools.mjs
# 1. 仅准备一次，生成派生副本与 artifact.json（原应用保持只读不动）
injectra --machine prepare --app "/Applications/Example.app" --output "/tmp/derived" --data-mode isolated

# 2. 启动派生应用并监听外部 manifest 及 JS/HTML/CSS 改动；Ctrl-C 停止监听但不退出 App
injectra --machine dev --artifact "/tmp/derived/<ID>/artifact.json" --bundle /path/to/manifest.json --reapply-on-reload

# 3. 停止 dev 后（派生 App 仍存活），可用无状态单次命令或配方连接同一实例
injectra --machine targets --backend bootstrap --artifact "/tmp/derived/<ID>/artifact.json"
injectra --machine eval --backend bootstrap --artifact "/tmp/derived/<ID>/artifact.json" --target "<TARGET_ID>" --expression "document.title"
injectra --machine recipe run --artifact "/tmp/derived/<ID>/artifact.json" --binding /path/to/binding.json
```

> **重要**：`dev --artifact` 会自动拉起派生应用并独占持有 `dev.lock` 与回环端口；**单次命令**（`targets`/`apply`/`eval`/`remove`/`recipe run --artifact`）**不会自动拉起应用**，且不能与另一个正在运行的 `dev --artifact` 并发执行（会因 `dev.lock` 冲突返回连接错误）。

### 工作流 B · 零 LLM 确定性无状态重放（`recipe`）

```sh
# 1. 编译无状态 HostRecipe v1（绝不写入 pid/port/target_id）
injectra --machine recipe compile \
  --app "/Applications/Example.app" \
  --route cdp \
  --data-mode isolated-sandbox \
  --output /tmp/host.recipe.json

# 2. 快速 L1 指纹核验（小升级时可加 --write-renewed 原子续期）
injectra --machine recipe verify --host /tmp/host.recipe.json

# 3. 顺序执行多份 PayloadBinding v1（支持 bind_as -> target_alias 单次运行内零句柄复用）
injectra --machine recipe run \
  --host /tmp/host.recipe.json \
  --binding /tmp/b1-apply.json \
  --binding /tmp/b2-eval.json \
  --binding /tmp/b3-remove.json
```

### 工作流 C · 安全隔离与保留登录态测试边界

- **本地优先 / 离线应用**（如 `draw.io`、`Logseq`、`Super Productivity`、`Sigil`、`GoldenDict-ng`、`ONLYOFFICE`、`Tiny RDM`、`DevToys`、`TiddlyDesktop`）：可安全使用隔离目录或克隆本地配置（排除 `SingletonLock`/`SingletonCookie`/`SingletonSocket`/`DevToolsActivePort`/`parent.lock`/`LOCK`/`Cache`），测试后立即清理临时目录。
- **使用 OAuth 刷新令牌轮换（RTR）或同端单会话互踢的云应用**（如 IM、云笔记、设计工具、AI 客户端）：**切勿复制已登录 Profile 到第二个并发进程**（会导致刷新令牌家族吊销、把真实应用踢下线或触发风控）；如需实测已登录工作区，应使用独立测试账号，或在用户明确授权下直接对单一运行实例做只读/`[data-injectra]` 非破坏操作并在结束后 `remove`。
- **双端凭据加密差异**：macOS Electron/Chromium Cookie 密钥存放在登录钥匙串并绑定代码签名（`prepare` 重签派生副本无法解密原钥匙串 Cookie，默认传 `--use-mock-keychain` 避免弹窗卡死）；Windows 标准 Electron DPAPI 绑定交互登录会话 `Session 1` 与用户 SID（需保持真实 `APPDATA\Microsoft\Protect`，仅重定向 `--user-data-dir`），但 Chrome/Edge 127+ App-Bound Encryption 同时绑定原始可执行路径。

<a id="schemas"></a>
## 3. 最小可复制 JSON Schema 与 `--machine` 状态机

### `manifest.json` v1（严格 `deny_unknown_fields`）

```json
{
  "id": "demo.panel",
  "version": 1,
  "html": "view.html",
  "css": "style.css",
  "js": "main.js",
  "html_mode": "dom",
  "css_mode": "adopted-stylesheet",
  "mount_mode": "shadow"
}
```

- 必填：`id`（1–80 ASCII 字母/数字/`. _ -`）、`version: 1`，以及 `html`/`css`/`js` 至少一项非空（相对路径，禁止跳出 manifest 目录，单文件 ≤ 1 MiB）。
- 可选策略字段（默认值 → 严格策略页升级项）：
  - `html_mode`: `"inner-html"`（默认）→ `"dom"`（Trusted Types / 严格 CSP 页必选；静态编译 HTML 并拒绝 `<script>`、`on*`、`iframe[srcdoc]`，兼容 XHTML）。
  - `css_mode`: `"style"`（默认，静默 CSP `style-src` 拦截时返回 `PolicyBlocked`）→ `"adopted-stylesheet"`（Constructable Stylesheets，绕过内联 `<style>` 限制）。
  - `mount_mode`: `"light"`（默认）→ `"shadow"`（在受管宿主 `<div data-injectra="<id>">` 内建 open `ShadowRoot`）。
- `main.js` 作为 `async` 函数体运行，可用 `context.root`、`context.shadowRoot` 与 `context.onCleanup(() => { ... })`。

### `PayloadBinding` v1（严格 `deny_unknown_fields`）

```json
{
  "schema_version": 1,
  "binding_id": "step-1-apply",
  "bundle_manifest": "/abs/path/to/manifest.json",
  "selector": {
    "url_prefix": "https://app.example/",
    "title_contains": "Workspace",
    "context": "main-frame",
    "cardinality": "exact-one"
  },
  "bind_as": "main",
  "deliver": { "mode": "apply" }
}
```

后续步骤通过 `"target_alias": "main"` 复验同一页面（无需再写 `selector`）：

```json
{
  "schema_version": 1,
  "binding_id": "step-2-eval",
  "target_alias": "main",
  "deliver": { "mode": "eval", "expression": "document.title" }
}
```

- `selector.context`：`main-frame`（默认）| `sub-frame` | `guest-view` | `any`。
- `selector.cardinality`：**仅接受 `exact-one` 或 `all-matching`**（没有 `first`）。
- `deliver.mode`：`apply` | `remove`（需 `bundle_id`）| `eval`（需 `expression` 或 `file`）| `list` | `state` | `preload`（仅 CDP / Gecko BiDi 顶层页）。

### `--machine` 输出契约与确定性退出码

- 单次命令 stdout 为单行 JSON：`{"ok":true,"data":...}` 或 `{"ok":false,"error":{"kind":"...","phase":"...","certainty":"NotExecuted|Executed|Unknown","message":"...","causes":[...]}}`。
- **`dev --machine` 例外**：stdout 是 **JSONL 流**（每行一条 `{"event":"dev-ready"|"targets"|"target-selected"|"target-rebound"|"execution"|"source-error"|"log", ...}`，最终退出行或报错行才是 `{"ok":...}` 信封），请逐行解析而非整段 `JSON.parse`！

| 退出码 | 确定性 | 含义 | Agent / 调用方处理动作 |
| --- | --- | --- | --- |
| `0` | `Executed` / 只读成功 | 命令完成 | 读取 `data` 或各条 `execution` 回执 |
| `2` | `NotExecuted` | CLI 参数语法解析失败（`clap`） | 修正参数名/必填项后重试 |
| `3` | `NotExecuted` | 执行前拒绝（输入校验、`Unsupported`、`TargetNotFound`、`AmbiguousTarget`、连接/锁冲突） | **安全可重试**：检查 `error.kind`、`suggested_routes` 或 `observed`/`rejected_by`/`samples` 修正条件后再试 |
| `4` | `Executed` | 已有页面执行证据但失败（`PolicyBlocked`、脚本异常、多步配方中途失败） | **禁止盲目整条重试**：先用 `list`/`eval` 核对页面状态，按需切 `dom`/`adopted-stylesheet` |
| `5` | `Unknown` | 执行期间超时/断连，结果未知 | **严禁自动重放！** 先核对页面真实效果，确认后再显式传 `--acknowledge-unknown <REQUEST_ID>` 发起新请求 |

<a id="pitfalls"></a>
## 4. 环境变量与高频避坑表

| 常见坑点 | 正确做法 |
| --- | --- |
| 两套 `--data-mode` 词表混用 | `prepare --data-mode` 只接受 **`isolated` \| `shared`**；`recipe compile --data-mode` 只接受 **`isolated-sandbox` \| `user-profile`** |
| `session launch` 漏写 `--route` | `session launch` 默认 `--route` 为 **`electron-gadget`**，启动 CDP 或 Gecko 必须显式传 `--route cdp` 或 `--route gecko-bidi` |
| 单次命令漏写 `--backend` | `dev --artifact` 可省略 `--backend`，但 `targets`/`apply`/`eval`/`list`/`remove` 使用 `--artifact`/`--pid`/`--session` 时必须显式传 `--backend bootstrap\|webview2\|webkit\|electron-gadget\|gecko-bidi` |
| Gecko BiDi 用 `session wait` | `session wait --stage` 支持 `web-ready-cdp`、`web-ready-bidi` 与 `web-engine-loaded`；等待 Gecko BiDi 端点就绪直接传 `--stage web-ready-bidi`（或在端口已知时用 `targets --backend gecko-bidi --wait-ms 10000`） |
| `--reapply-on-reload` 作用范围 | 仅在 `bootstrap`、`cdp`、`gecko-bidi` 生效（同页同 URL 且 `Journal` 干净）；在按需 Frida 后端（`webview2`/`webkit`/`electron-gadget`）为空操作 |
| `Bootstrap` 单占有锁 | `dev --artifact` 运行期间独占 `dev.lock`；需发单次 `--backend bootstrap` 命令前先优雅停止 `dev`（App 保持运行） |
| 程序化优雅停止 `dev` / `preload`（跨平台信号） | Unix 发 `SIGINT` 或 `SIGTERM` 均触发优雅清理（释锁、卸载 `preload`、结束 BiDi 单槽位并退出 `0`；二次信号按 `130`/`143` 强退）。**Windows 前置条件**：Node `child.kill()` 会直接调用 `TerminateProcess` 硬杀且 `DETACHED_PROCESS` 无控制台；Windows 自动化调用方必须以 `CREATE_NEW_PROCESS_GROUP`（如 Python `subprocess.Popen(..., creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)`）在共享附着控制台的交互会话中启动，并发送 `CTRL_BREAK_EVENT` 才能触发优雅收尾 |
| JCEF 宿主冷启动拒绝 | JCEF 不接受 Chromium CLI `--remote-debugging-port`；`inspect-app` 省略 `launch_plan`，`launch-plan`/`session launch`/`isolated-sandbox` 统一 fail-closed 返回 `Unsupported`（退出码 `3`，零目录/零进程副作用）。请先在外部通过 `-Dide.browser.jcef.debug.port=<PORT>` 启动宿主，再用 `recipe compile --data-mode user-profile`（保持 `allow_attach_running=true` 且不传 `--arg`/`--env`）或直接 `--port <PORT>` 附着 |
| 启动闪屏切换窗口返回退出码 `4`（`Executed`） | 多窗口/闪屏宿主在主窗口接管时关闭旧窗口，可能导致在旧窗口 ID 上提交的 `apply`/`eval` 收到 `Execution` 异常（退出码 `4`）或断连 `Unknown`（退出码 `5`）；勿将其误判为注入失效，等待主窗口稳定后重新 `targets` 选定正式窗口即可 |

**环境变量速查**：

| 变量 | 用途 |
| --- | --- |
| `INJECTRA_CACHE_DIR` | 覆盖构建产物、测试/准备工具、Frida 与 `runtime-dev` 缓存根目录（默认 Unix `~/.cache/injectra`、Windows `%LOCALAPPDATA%\injectra`，始终置仓库外） |
| `CARGO_TARGET_DIR` | 单独覆盖 Cargo 构建产物目录 |
| `INJECTRA_PREPARATION_TOOLS` / `INJECTRA_NODE` | 指定外部准备工具目录（源码仓用 `make setup-preparation` 或 `node scripts/setup-preparation-tools.mjs` 准备）与 Node 可执行路径 |
| `INJECTRA_FRIDA_PYTHON` | 指定含 `frida==17.25.2` 的 Python 3.13 解释器（源码仓用 `make setup-frida` 或 `node scripts/setup-frida.mjs` 准备，供 Windows WebView2/V8 与 macOS Gadget/WebKit 后端使用） |
| `QTWEBENGINE_REMOTE_DEBUGGING` / `QTWEBENGINE_CHROMIUM_FLAGS` | QtWebEngine 远程调试绑定（`127.0.0.1:<PORT>` 与 `--remote-allow-origins=*`） |
| `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` / `WEBVIEW2_USER_DATA_FOLDER` | WebView2 可选 CDP 参数与独立用户数据目录 |
| `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1` | 允许 Gecko BiDi 在系统页执行脚本（`launch-plan`/`session launch` 自动设置） |

<a id="troubleshooting"></a>
## 5. 策略拦截与常见失败速查

- **`PolicyBlocked`（HTML / Trusted Types）**：把 `manifest.json` 的 `html_mode` 改为 `"dom"`（纯 DOM API 构建，绕过 `innerHTML`）。
- **`PolicyBlocked`（CSS / `style-src 'none'`）**：把 `css_mode` 改为 `"adopted-stylesheet"`，需要样式隔离时再加 `mount_mode: "shadow"`。
- **`TargetNotFound`**：查看错误中的 `observed`、`rejected_by`、`samples`；若目标是嵌套 iframe 或 `<webview>`，加 `--include-frames`（或 `selector.context: "sub-frame"` / `"guest-view"`）；若页面是 SPA 路由带 `#hash`，用 `url_prefix` 替代 `url_exact`。
- **`AmbiguousTarget`**：缩小 `url_*`/`title_*` 过滤条件或显式传 `--target <ID>`。
- **`Unsupported` / 静态受限**：读取 `reason_codes` 与 `suggested_routes` 切层（例如 `.jsc` 字节码切 `windows-v8` / `cdp`；macOS `hardened_runtime_blocks_dyld` 为 OS 限制，直接停止）。

<a id="agent-prompt"></a>
## 6. AI Agent 系统提示词模板（可直接复制使用）

```text
You are operating Injectra (a Rust CLI for injecting user-provided HTML/CSS/JS into accessible desktop Web UI hosts). Follow this strict workflow:

1. Always pass `--machine` for structured JSON output (note: `dev --machine` streams JSONL lines; parse line-by-line).
2. Read-only discovery first: run `injectra --machine inspect-app --app "<PATH>" --port 9222` and `injectra --machine session discover --app "<PATH>"`. Never kill, restart, or overwrite a user's running application without explicit approval.
3. Choose the lightest supported route from `inspect-app`:
   - Windows WebView2 (running): attach zero-CDP with `--backend webview2 --app "<PATH>"` (or `--pid <PID>`).
   - Chromium/Electron/CEF/QtWebEngine/NW.js with CDP: `session launch --app "<PATH>" --route cdp --port <P> --user-data-dir "<ISOLATED_DIR>"` (always pass `--route cdp` explicitly!).
   - Gecko (Firefox/Zen/LibreWolf): `session launch --app "<PATH>" --route gecko-bidi --port <P> --user-data-dir "<ISOLATED_DIR>"` and `--backend gecko-bidi` (1 active BiDi slot per instance; do not run parallel CLI calls while `dev`/`preload` holds it).
   - Electron blocking CDP / Fuse-protected: `prepare --app "<PATH>" --output "<EXTERNAL_DIR>" --data-mode isolated`, then `dev --artifact "<ARTIFACT>" --bundle "<MANIFEST>"` (stop `dev` before running single-shot `--backend bootstrap --artifact` commands).
   - macOS WKWebView with `hardened_runtime_blocks_dyld`: stop and report the OS boundary; never attempt to bypass Hardened Runtime.
4. Keep external Bundle manifests outside the Injectra repo (`version: 1`, `id`, relative `html`/`css`/`js`). Always prefer `html_mode: "dom"` on Trusted Types pages; on CSS `PolicyBlocked` (exit 4), switch to `css_mode: "adopted-stylesheet"` (and optional `mount_mode: "shadow"`).
5. Obey certainty exit codes strictly:
   - Exit 0: success.
   - Exit 2 or 3 (`NotExecuted`): safe to fix args/selector/route and retry. Check `observed`/`rejected_by`/`samples` on `TargetNotFound` and `suggested_routes` on `Unsupported`.
   - Exit 4 (`Executed`): partial/policy failure; inspect page with `list`/`eval` before retrying.
   - Exit 5 (`Unknown`): NEVER auto-replay. Inspect real page effects first, then pass `--acknowledge-unknown <REQUEST_ID>` only when explicitly starting a new attempt.
6. Remember vocabulary differences: `prepare --data-mode isolated|shared` vs `recipe compile --data-mode isolated-sandbox|user-profile`; `PayloadBinding` `selector.cardinality` is `exact-one` or `all-matching`.
7. After testing, clean up injected test bundles with `remove` and verify `list` is empty.
```

<a id="references"></a>
## 7. 深入参考

- 完整 CLI 契约、配方指纹续期与工作区 CI：[dev.md](dev.md)
- pre-runtime `dev` 模式与边界：[architecture/dev-mode.md](architecture/dev-mode.md)
- 可选 Frida / WebView2 / Windows V8 后端：[frida-backends.md](frida-backends.md)
- macOS WKWebView 接入条件：[webkit-backend.md](webkit-backend.md)
- 当前双端跨引擎实测兼容性矩阵：[compatibility/current-matrix.md](compatibility/current-matrix.md)
