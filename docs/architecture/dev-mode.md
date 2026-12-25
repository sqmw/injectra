# 通用注入核心与 pre-runtime dev 模式

当前定义：[T-040@v3](../TODO.md#t-040)。用户批准CLI收敛与平台代码删减；决策见[D-013](../DECISIONS.md#d-013)。

## 两条路线

| 路线 | 行为 |
| --- | --- |
| runtime | `targets`/`apply`/`remove`/`list`/`eval`/`preload`/`recipe run` 与零改包 `dev` 连接 `cdp`、`gecko-bidi`、`webview2`、`electron-gadget` 或 `webkit`，不依赖派生副本或准备器工具 |
| pre-runtime | `prepare` 在派生副本准备小型 dev 引导；支持通过 `dev --artifact`、无状态 `--backend bootstrap --artifact`（`targets`/`apply`/`remove`/`list`/`eval`）与 `recipe run --artifact` 在真实 App 网页执行并观测外置 `manifest` v1 增量 |

一次准备入口 → 现有编辑器保存JS/HTML/CSS → CLI发送最新增量 → 真实App显示效果。普通修改不重新打包或签名；仅页面增量，无用户startup.cjs、导出、自动重启、模拟预览或工作台。

## 模块边界

- application/dev：读取一致增量（哈希覆盖 `js`/`css`/`html`/`html_mode`/`css_mode`/`mount_mode`）、内容版本、来源与通过 Web 契约执行。只读用户文件，不创建或维护完整工作区。
- preparation：纯 Rust 4 阶段管线（`Identify -> Stage/Copy -> Patch -> Finalize`）、不可绕过 `workspace` 安全基座与宿主无关 OS 打包层（`packaging/{macos,windows}`、去 Electron 化 `platform.py` 与惰性 `node_ops.mjs`），按 Electron CommonJS/ESM、目录/ASAR/嵌套归档与完整性格式识别入口并仅修改派生副本；`PreparedArtifact` v1 以 `#[serde(default)]` 向后兼容扩展 `packaging`/`control_plane`/`preparer_family`/`launch`，原入口身份、同步顺序和模块解析保持；不支持则明确拒绝。
- Bootstrap：App 内小型 Node 引导（`agent: false`、`flush()` 重入保护、`401`/`503` 快速重连）和独立 OS 线程 `BootstrapHost` + `BootstrapBackend`；随机挑战/角色认证、确定性 24 hex `public_id`，并在 JSON 提取前经中间件拒绝任意浏览器 `Origin` 与非回环 `Host`（`403`）。没有浏览器文件 API 或界面。
- CLI：`prepare`/`dev`（基于 `DevTransport` 同时支持 `--artifact` 与零改包运行态后端）、无状态 `--backend bootstrap --artifact` 与 `recipe run --artifact`（不修改无状态 `HostRecipe` Schema）；监听与 JSONL 回执，异步仅用于连接 I/O，不反向改变 core/Web/native 契约。

准备器支持 macOS Apple Silicon 与 Windows x64/x86 上的 Electron（CommonJS 与 ESM）宿主，覆盖目录、ASAR 及目录内嵌套 ASAR 布局。明文 CommonJS 入口采用 `cjs-insert`；嵌套/不透明 CJS 通过 `main-delegate` 保留原字节并使用原宿主加载器建立原主模块身份；ESM 入口（`type: "module"` 或 `.mjs`）通过 `esm-delegate` 先同步加载 `./bootstrap.cjs` 再相对 `import` 原 ESM 入口并保留原入口字节。macOS 侧按框架元数据纯 Rust 定位与 BMH Fuse v2 补丁并重签派生副本；Windows 侧通过 `copyTree` 隔离包内 Junction 并清除只读位、以 `appendRewrite` 保留原归档数据段并按基线更新 PE `INTEGRITY`/`ELECTRONASAR` 资源。V8 字节码（`.jsc`）、Fuse v1 `only_load_asar` 非 ASAR 布局、外层嵌套包装壳、非 UTF-8/含 NUL 字节入口与无法保持语义/签名/资源条件的目标返回 `Unsupported`。外部准备工具严格受控于 `crates/preparation/tools <= 3` 锁定 npm 包（`acorn`、`pe-library`、`resedit`），仅在准备需要时惰性加载；runtime 命令与零改包 runtime `dev` 不要求这些工具已安装。详见[多架构宿主机制](host-mechanisms.md)与 [D-031](../DECISIONS.md#d-031)。

## 目标与更新

仅一个网页时直接使用；多个时终端选择一次或传 `--target`。参数支持该开发实例的网页 ID（Bootstrap）或运行态目标 ID，内部使用后端/连接/文档身份；不凭 PID 代替页面。非交互歧义返回列表和错误，不猜测。默认情况下，页面销毁、重建或失联后停止本次自动更新，不自动转移或重注入；仅当调用方显式传入 opt-in `--reapply-on-reload` 且 `Journal` 干净时，允许在同页同 URL 重载后触发 `target-rebound` 并重新应用当前增量（URL 变化或 `Unknown` 仍 fail-closed 停机）。

零改包运行态 `dev`（`dev --port <PORT>`、`--backend gecko-bidi --port <PORT>`、`--backend webview2 --pid|--app`、`--backend webkit|electron-gadget --session <SESSION>`）在外部缓存 `INJECTRA_CACHE_DIR/runtime-dev/<hash>/` 下独立持有 `dev.lock` 与 `Journal`，不改动目标应用目录，并在 Frida 按需后端上跳过空闲轮询。无状态 `--backend bootstrap --artifact` 中，`targets`/`list` 为只读观测（不拉起应用、不被 `pending.json` 阻塞），`apply`/`remove`/`eval` 与含写步骤的 `recipe run --artifact` 强制 `dev.lock` 与 `Journal` 围栏，`preload --backend bootstrap` 明确返回 `Unsupported`（退出码 `3`）。

监听manifest及声明的JS/CSS/HTML内容，连续两次稳定捕获后应用；内容相同不重复。串行执行，执行期间的新修改在下次捕获时合并为最新内容。manifest或文件临时无效时报告NotExecuted并等待修正，不运行上次旧版本。

每次提交携带请求ID、版本与目标；每次执行前保存一个pending记录，明确结果后保存最新receipt并清除pending。Unknown停止监听，进程异常退出遗留pending也阻止重放；用户核对后可用--acknowledge-unknown精确确认，再发起新执行。不是历史数据库或自动恢复系统。

文件、内容摘要、目标、执行确定性和匹配的用户JS行号随回执返回。无法归因的堆栈保留原始信息；不承诺自动追踪任意副作用。重复JS、DOM选择器、业务及清理逻辑由增量作者负责。共享Web runtime与既有remove/context.onCleanup保留。

Ctrl-C只停止CLI与连接，保留App和页面效果。不会自动终止已有用户实例。数据模式显式选择；QQ已有共享数据授权有效，其他应用不自动继承。

## 恢复与历史

Studio、studio-ui和完整workspace已从当前产品删除；有效通道和最小增量能力提取复用。历史代码保留在main提交07d55a3及旧工作树；删除前源码/补丁快照位于仓库外缓存recovery/t040-cli-20261112。恢复须新建恢复分支，不覆盖当前工作区。

[v1方案](../archive/T-040-platform-v1.md)、[v1执行](../archive/T-040.md#t-040)、[v2定义](../archive/T-040-v2.md)及原应用实测不改写。core/Web/native分域、原生独立内存契约及第33个正式适配方案前插件装配约束保留。

使用见[CLI开发说明](../dev.md)，验收见[CLI dev验证](../validation/cli-dev.md)。

[T-042 QQ复验](../validation/qq-cli-dev.md)补齐嵌套入口覆盖，不将T-040当次Unsupported推断为QQ不可注入。
