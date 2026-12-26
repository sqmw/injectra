# 开发与核心使用

本页主要记录已有runtime CLI契约与构建细节，快速上手、30 秒路由决策表、JSON Schema 与 AI Agent 调用模板见[使用指南与 AI Agent 调用手册](usage-and-agent-guide.md)，完整职责见[产品边界](requirements.md)。当前方向为[pre-runtime dev模式](architecture/dev-mode.md)：现有编辑器改外置增量，真实App看效果，CLI prepare/dev实现见下文；旧平台命令已移除。使用者编写载荷并处理应用控件、重渲染覆盖和再次注入；本页的remove及清理回调是既有辅助接口，不是任意JS撤销或一键回滚承诺。

## 环境与构建

版本入口：[mise.toml](../mise.toml)。已有匹配Rust/Node即可运行；使用mise管理时先按其正常信任与安装流程准备工具。`make build`构建debug CLI，`make run ARGS="--help"`显示命令。交付二进制无需Node；Node与Electron只服务开发测试。

构建脚本默认最多2个Cargo编译任务，所有Make入口通过[scripts/cargo.sh](../scripts/cargo.sh)调用。`Cargo.lock`锁定Rust依赖；不要在复现时随意更新锁文件。

架构已迁移为core/Web/native/application/CDP/平台/宿主模块；对外命令兼容。原生接口与测试边界见[执行域契约](architecture/boundaries.md)。

<a id="runtime-access"></a>
## 目标应用接入

1. 只读识别与运行态发现、参数规划：
   - `inspect-app --app <PATH> [--port <PORT>]`只读探测目标应用的宿主架构（Electron 含 Fuse v1 位解码 / QtWebEngine / NW.js / CEF 与 JCEF / CustomChromium / Gecko / WKWebView / WebView2）、macOS 子可执行 `.app` 上溯与嵌套框架、Windows PE Import/Delay-Import 表与深层目录、ASAR/目录入口形态（含 ESM 或字节码识别）、代码签名/符号阻塞项、结构化`reason_codes`与切层引导`suggested_routes`及可选启动规划，不启动或修改目标；未知或原生无Web应用明确返回`Unsupported`。
   - `session discover --app <PATH> | --pid <PID>`只读枚举目标应用正在运行的主进程、排除`--type=*`与引擎辅助进程、枚举目标进程实际监听的回环 TCP 端口并探测活动 CDP/WebDriver BiDi（RFC 6455 `/session` 与 `GET /status`）与 V8 引擎模块加载状态（分类为`not_running`、`native_pre_webview`、`web_engine_loaded`、`web_ready_cdp`、`web_ready_bidi`）。
   - `session wait (--app <PATH> | --pid <PID>) --stage <web-engine-loaded|web-ready-cdp|web-ready-bidi> [--wait-ms <MS>] [--poll-ms <MS>]`在限定时间内等待引擎加载、CDP 就绪或 WebDriver BiDi 就绪（仅做无状态探测，不占用 Gecko 单实例 BiDi 会话槽）。`not_running` 和 `native_pre_webview` 仅为发现结果，不能作为等待目标。
   - `launch-plan --app <PATH> --port <PORT>`复用同一只读识别层输出回环CDP、`QtWebEngine` 环境变量（`QTWEBENGINE_REMOTE_DEBUGGING` 与 `QTWEBENGINE_CHROMIUM_FLAGS`，不传 `--user-data-dir` argv）、`WebView2`环境变量、Chromium 136+ 非默认 `--user-data-dir` 说明或`gecko-bidi`启动参数规划（含`MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1`，供受限系统页如`about:home`启用BiDi脚本能力）；无调试协议参数路由如WKWebView，以及不能通过 Chromium CLI 参数开启调试端口的 `JCEF` 宿主（`inspect-app` 省略 `launch_plan`，`launch-plan` / `session launch` / `isolated-sandbox` / `allow_attach_running=false` 统一按 `jcef_jvm_debug_property` 返回 `Unsupported` / `NotExecuted`，仅允许附着已外部以 `-Dide.browser.jcef.debug.port=<PORT>` 启动的实例）均明确 fail-closed 拒绝。
2. 如已有目标进程，是否退出与如何保存工作由用户决定。使用规划参数自行启动目标，或使用`session launch --app <APP> --route cdp|gecko-bidi [--port <PORT>] [--user-data-dir <DIR>]`启动独立受控实例（自动清除`ELECTRON_RUN_AS_NODE`并在检测到同可执行文件冲突会话时保守拒绝；对`QtWebEngine`宿主通过隔离环境变量`XDG_CONFIG_HOME`/`XDG_DATA_HOME`/`XDG_CACHE_HOME`/`HOME`/`APPDATA`/`LOCALAPPDATA`定向配置目录而不传`--user-data-dir` argv）。部分应用不会开放或继承调试参数，不据此自动改包、重签名或绕过保护。
3. 使用`electron-gadget`或`webkit`路由时，可通过`session launch --app <APP> --route <ROUTE> [--gadget <DYLIB>]`、`session register --state <STATE_JSON> --output <SESSION_JSON> --route <ROUTE>`与`session verify --session <SESSION_JSON> [--route <ROUTE>]`管理受控实例与v2会话（见[Frida说明](frida-backends.md)），不自动终止已运行的同可执行文件实例。在Windows x64/x86上可使用`session attach-v8 (--app <PATH> | --pid <PID>) [--exe <EXE>] [--module <PATH_OR_NAME>] (--bootstrap-output <DIR> | --source-file <JS>)`零胶水自动解析单主实例及V8模块路径并派发Bootstrap或受控脚本（多主实例冲突时拒绝并返回候选PID）。
4. 核对监听为回环地址或确认会话就绪后，执行`targets --port <PORT> [--wait-ms <MS>] [--url-exact <URL>] [--url-prefix <PREFIX>] [--url-glob <GLOB>] [--url-exclude-glob <GLOB>] [--title-exact <TITLE>] [--title-contains <TEXT>] [--title-glob <GLOB>] [--context <main-frame|sub-frame|guest-view|any>] [--ignore-case]`（支持`--backend gecko-bidi --port <PORT>`、`--backend electron-gadget|webkit --session <SESSION_JSON>`、Windows x64免重启/免调试口组件的`--backend webview2 (--app <PATH> | --pid <PID>)`，以及连接已运行派生/附加实例的无状态`--backend bootstrap --artifact <ARTIFACT_JSON>`）；需要包含同源iframe、跨源OOPIF或Electron `<webview>`子帧时追加`--include-frames`（指定`--context sub-frame|guest-view|any`时自动启用帧发现；后端缺失对应发现能力时，如 `gecko-bidi` 请求 `guest-view` 或 `webview2`/`webkit` 请求 `sub-frame`/`guest-view`，在执行发现前快速返回 `Unsupported` / `NotExecuted`，不产生无谓会话或 Frida 附着）。`gecko-bidi` 默认快速路径保持 URL 作标题且零脚本求值，仅在指定标题过滤条件时对经预过滤的非特权候选页（上限 8、单页 500 ms、fail-open）懒加载真实 `document.title`，并在单次执行内复用单条 BiDi 连接。`--backend bootstrap --artifact` 中，`targets`/`list` 仅做只读观测（不拉起应用、不被 `pending.json` 阻塞），`apply`/`remove`/`eval` 强制 `dev.lock` 与 `Journal` 围栏（支持 `--acknowledge-unknown <REQUEST_ID>`），`preload --backend bootstrap` 明确返回 `Unsupported`（退出码 `3`）。检查title/url并使用精确ID。没有页面、页面消失或不支持时停止，不默选第一个窗口。关于`webview2`边界：（a）`--app`要求零歧义命中单一运行中主实例（无实例返回 `TargetNotFound`，多实例返回 `AmbiguousTarget` 并列出候选 PID，两者均为 `NotExecuted`）；（b）当前仅声明`PAGE_EVALUATE`，`apply`/`remove`/`list`/`eval`均支持，而不支持 `preload` 或子帧发现（`--context sub-frame|guest-view` 快速返回 `Unsupported`）；（c）支持非侵入式 `WH_CALLWNDPROC` + `WM_NULL` 同步屏障按 STA UI 线程编组、多接口 COM 聚类过滤与真实 `ICoreWebView2::get_DocumentTitle` 文档标题，并在 `connect()` 跳过冗余附着（单次 `eval`/`apply` 附着 2→1，4 步配方 12→8，在自有 Win32、WinForms 与纯 WPF 三类宿主全通，见[T-143](archive/T-143.md#t-143)与[T-149](archive/T-149.md#m-010)）；（d）自有 Win32 宿主的约 30 秒额外等待位于 CLI 退出与调用方收到流关闭通知之间，修复后实测为 0–1 ms，见[分段计时](validation/m7-webview2-latency.md)。
5. 需要将首次探索固化为零LLM无状态重放配置时，可使用`recipe compile --app <PATH> --route <cdp|gecko-bidi|webview2|electron-gadget|webkit> --data-mode <isolated-sandbox|user-profile> [--env KEY=VALUE] [--executable-override <PATH>] --output <HOST_RECIPE>`编译`HostRecipe` v1（严格禁止写入`pid`/`port`/`target_id`），配合`recipe verify --host <HOST_RECIPE> [--write-renewed]`核对L1 `exe_digest`（跳过`inspect-app`大文件扫描）与L2 `host_fingerprint`（小升级续期、架构变化报`RecipeStale`），再用`recipe run (--host <HOST_RECIPE> | --artifact <ARTIFACT_JSON>) --binding <BINDING_1> [--binding <BINDING_N>] [--acknowledge-unknown <REQUEST_ID>]`获取一次宿主会话（或托管连接已有 Bootstrap 产物）后按声明式`TargetSelector`顺序执行多份`PayloadBinding` v1（支持 `apply`/`preload`/`remove`/`list`/`eval`/`state`，支持单次运行内 `bind_as` → `target_alias` 实时复验 `key+context+url` 消除外部 `target_id` 续传，零命中 `TargetNotFound` 输出 `observed`/`rejected_by`/`samples` 诊断，`UserProfile` 绝不注入空 `--user-data-dir`，运行中 `gecko-bidi` 与环境变量激活的回环 CDP 宿主均可按 `allow_attach_running` 复用，`ExactOne` 多命中立即报 `AmbiguousTarget`，整条命令按已有进度判定退出码）。
6. `apply --port <PORT> --target <ID> --bundle <MANIFEST>`单次应用（`web/runtime.js`在`document.readyState === 'loading'`时支持有界`waitMs`等待`DOMContentLoaded`），`remove --port <PORT> --target <ID> --id <BUNDLE_ID>`移除。
7. 显式持有受支持的 CDP 或 Gecko BiDi 顶层页面会话时，可使用`preload --port <PORT> --target <ID> --bundle <MANIFEST> [--skip-initial-apply] [--remove-on-exit] [--duration-ms <MS>] [--ready-file <PATH>]`。默认立即应用，`--skip-initial-apply` 仅注册后续文档。`--duration-ms 0` 默认持续至停止，正值限定时长。该功能依赖活动会话，不建立后台守护。通过CDP `Page.addScriptToEvaluateOnNewDocument` + `Target.setAutoAttach`或BiDi `script.addPreloadScript` + `session.subscribe`注册文档初始化预载脚本。注意两点边界：（a）`Firefox`/`LibreWolf` WebDriver BiDi按实例限制最多1个活动`session.new`槽位，`preload`持有长连接期间不能并发调用短命令，退出时经`Drop`发送`session.end`释放；长生命周期命令（`dev`/`preload`/`recipe run`）在 Unix 响应 `SIGINT`/`SIGTERM`（`ws-rpc` 容忍 `SO_RCVTIMEO` 下的 `EINTR`）、在 Windows 响应 `CTRL_C`/`CTRL_BREAK`/`CTRL_CLOSE`（需以 `CREATE_NEW_PROCESS_GROUP` 共享附着控制台，二次信号强制按 `130`/`143` 退出防止收尾挂死）并先于释放锁/返回前完成清理。若初始CLI加载阻塞超过`session.new`连接超时或特权页如`about:home`阻断`location.href`外跳，应先让`targets --wait-ms`就绪并在非特权页触发导航。（b）若目标页在注入瞬间被宿主销毁（如启动闪屏切换为正式主窗口），协议层返回`Certainty::Unknown`（退出码`5`）或窗口已关闭时脚本异常返回`Executed`（退出码`4`），调用方与核心均不自动盲目重放，需重新列举`targets`并显式绑定新目标ID。
8. `list --port <PORT> --target <ID>`查询当前页面在共享runtime注册表中的受管Bundle（`id`、`nodes`、`cleanups`）；此操作只读注册表状态。
9. `eval --port <PORT> --target <ID> (--expression <JS> | --file <PATH>)`在目标页面上下文执行JavaScript表达式并等待Promise返回JSON（顶层`undefined`归一为`null`；文件上限1 MiB）。`eval`以目标页面权限运行，并非沙箱或技术意义上的只读隔离；调用方负责所提交表达式的副作用。

<a id="machine-output"></a>
## 机器输出契约（`--machine`）

默认模式保留原有输出：单次命令成功输出格式化JSON并返回退出码`0`；命令失败向`stderr`输出`injectra: <错误>`并返回`1`；CLI参数解析失败返回`2`。

传入全局参数`--machine`后，单次命令统一向`stdout`输出单行JSON信封并按执行确定性返回退出码：

- 成功：`{"ok":true,"data":...}`，退出码`0`。
- 失败：`{"ok":false,"error":{"kind":"...","phase":"...","certainty":"NotExecuted|Executed|Unknown","message":"...","causes":[...]}}`。
- 退出码映射：`2`为CLI参数无效（`NotExecuted`），`3`为执行前拒绝或目标缺失（`NotExecuted`，可在修正条件后重试），`4`为已有执行证据但命令失败（`Executed`），`5`为结果未知（`Unknown`，禁止自动重试）。`dev`子命令继续按JSONL流式输出事件，在启动前或异常终止错误时在`--machine`下返回同结构错误信封与退出码。

`recipe run` 顺序执行绑定，遇错停止。机器调用方读取 `error.certainty` 判定整条命令的目标执行进度，`kind` 和 `phase` 仍指向局部失败。首份绑定只成功执行一页、预载注册后写就绪文件失败、前一份完成而后一份选页失败均返回 `Executed`（4）。任一已提交操作结果未知则返回 `Unknown`（5）。两种情况都不能整条自动重试。已完成目标数和绑定数仅供诊断。

进程处置与目标执行分开诊断。只有本次创建临时隔离配置、仍持有原始子进程句柄且未提交目标操作时，运行失败才回收该进程。用户配置、新旧用户实例、指定目录或归属未明时保留。等待就绪超时也遵循此规则。错误详情中的 `process=exited`、`retained`、`cleanup_failed` 表示已确认退出、保留、回收未确认，可用时附 PID 与端口。退出 3 不代表宿主从未启动，重试前需核对会话。

`make test-recipe` 在 macOS 或 Windows 的外部缓存中复制独立的 Electron 测试实例。测试只使用自有配置与夹具，通过[生命周期断言](../tests/electron/recipe-lifecycle.mjs)核对进程去留，结束时由夹具读取专属停止文件并退出。[指纹用例](../tests/electron/recipe-fingerprint.mjs)在实例退出后验证副本的附属包和旧配方。每轮证据保存在 `runs/recipe-*/`。

Windows 上的 Electron CDP 启动路径曾观察到 Node `spawnSync` 默认管道在 CLI 退出后因长寿命宿主仍存活而等待超时。Windows 配方夹具用独立文件接收标准输出与错误输出，保留逐条 JSON、退出码及进程存活断言。文件重定向验证不覆盖默认管道。此路径不经过 [Frida 请求启动器](frida-backends.md#request-lifecycle)，独立 WebView2 路线的改进不能外推到它。

<a id="recipe-compatibility"></a>
## 配方指纹与续期

- 默认校验同时比较主程序摘要与 `exe_digest.companions`。L1 从当前安装布局重新收集输入，不使用配方中的路径打开文件。目录入口清单按内容比较，常规业务脚本改动不改变入口类别时允许 `fast-hit`。大包与组件采用路径、大小及修改时间提示，无法保证发现保留这些信息的任意内容变化。
- 旧 v1 缺少哨兵或命中条件变化时转 L2。结构兼容返回 `renewed`，不兼容返回 `RecipeStale`，无法完成校验时保留实际错误。默认校验不写配方。`--skip-verify` 不提供上述验证。
- `recipe verify` 或 `recipe run` 显式传入 `--write-renewed` 时，首次升级旧格式会在同目录保留 `<配方文件名>.legacy-<时间戳>.bak`，再原子替换。备份使用硬链接，文件系统不支持时保留原文件并报错。旧 CLI 不能读取新增字段，需并用时为旧 CLI 指定备份路径。

可执行文件路径中存在空格时，使用`make build`产出的二进制并对路径正确加引号；Make的ARGS只适合自己编写的简单参数，不接收未经检查的第三方命令文本。二进制位置为外部缓存根下的`cargo-target/debug/injectra`，或显式`CARGO_TARGET_DIR`下的`debug/injectra`。

Electron官方列出了[remote-debugging-port](https://www.electronjs.org/docs/latest/api/command-line-switches)；本适配仅使用[CDP Runtime协议](https://chromedevtools.github.io/devtools-protocol/)中的JS执行能力。调试入口提供页面控制能力，只为受信任的本地操作开放；客户端限制目标为127.0.0.1并不替目标应用证明其监听地址。

## 插件归属与Bundle合同

所有实际插件和可复用载荷统一在独立插件库（独立 web-ui-plugins 仓库内 README.md），Injectra不维护主题/应用插件副本。通过`BUNDLE_MANIFEST`或CLI的`--bundle`显式传入所选文件；不把插件库路径写入构建依赖。核心测试只生成仓库外临时Bundle，不读取插件库。


外部插件manifest包含`version:1`、唯一`id`、可选`css`/`html`/`js`相对文件名（至少一个非空）以及可选`html_mode`（`"inner-html"`默认，或`"dom"`声明式安全DOM树模式，供启用Trusted Types / 严格CSP的页面绕过`innerHTML`沉槽；`"dom"`模式在准备期由纯Rust静态编译HTML片段并拒绝`<script>`、`on*`内联事件属性与`iframe[srcdoc]` TrustedHTML 沉槽，页面侧仅以`createElement`/`createElementNS`/`createTextNode`挂载并兼容 XHTML/XML 文档命名空间）、可选`css_mode`（`"style"`默认，静默 CSP `style-src` 拦截 `style.sheet === null` 时清理节点并返回`PolicyBlocked`；或显式 opt-in `"adopted-stylesheet"` 经 Constructable Stylesheets 挂载并随卸载释放，不偷取宿主 `[nonce]`）与可选`mount_mode`（`"light"`默认，或显式 opt-in `"shadow"` 在单一受管宿主 `<div data-injectra="<id>">` 内挂载 open `ShadowRoot`，向脚本暴露 `context.root` 与 `context.shadowRoot`）。若`inner-html`或`<style>`触发宿主策略拦截，`--machine`返回`ErrorKind::PolicyBlocked`与用户脚本`Execution`异常区分。ID限1–80个ASCII字母、数字、点、下划线或连字符；未知字段、未知版本、绝对资源路径、解析后逃出manifest目录的路径/符号链接均拒绝。单文件上限1 MiB。

JS文件作为async函数体执行，可使用`context.root`访问本bundle插入的HTML容器；没有HTML时root为null。可选的既有接口`context.onCleanup(callback)`由载荷作者登记清理，回调按逆序执行；需要使用时先登记，再执行对应副作用，不要求所有脚本可撤销。HTML中的script标签不作为脚本加载机制，行为代码放JS文件；HTML事件属性等仍属于受信任代码，不进行净化。

CSS/HTML以JSON数据嵌入共享程序，任意引号不应改变生成程序结构；JS作为显式执行源码。本版本不是沙箱，不允许把未知来源载荷当成安全主题。CSS也可能发起资源请求或影响其他模块；不同ID的所有权分离不等于样式隔离。

## 失败与恢复

- 相同ID更新先清旧再执行新；失败后不会自动恢复旧版。可修正文件后手动再次apply。
- remove移除拥有的节点并调用登记回调；任意网络、持久化、第三方状态变化不能自动撤销。
- cleanup报错仍尝试其余回调并移除节点，但已经失败的清理不自动重试。必须按错误核对页面，不能把下一次`absent`视为所有副作用已撤销。
- 超时/断线时执行结果未知，脚本可能仍在运行；不自动重放。重新核对页面状态后再决定清理或重载。
- 页面刷新或重建后，由使用者决定并手动重注入；React/Vue更新覆盖节点等应用行为由载荷作者处理，自动DOM守护不属当前职责。

## 测试与运行数据

Rust 的助手生命周期测试需可调用 Python（Windows 为 `python`，其他平台为 `python3`），不加载 Frida。`make setup-tests`把tests的锁文件复制到外部测试工具目录，再执行npm ci；`make architecture-check`检查 Cargo 依赖方向、插件归属及 [D-010 适配策略](architecture/boundaries.md)的登记、漏项与数量边界；`make check`运行静态检查、Rust/Web测试（含跨平台信号退出与 `bootstrap.cjs` `app.removeAllListeners()` 恢复单测）、文档检查；自有夹具实机回归覆盖 `make test-electron`（含 `<webview>` `GuestView` 隔离与 CDP `preload` 跨导航/信号卸载）、`make test-preparation`（5 布局 + Bootstrap `<webview>` + 零句柄 `recipe run --artifact`）、`make test-gadget`（`Electron 36.4.0` `<webview>` + 零改包 `dev` + CLI 合同）与 `make test-gecko`（Firefox BiDi `preload` 跨导航 + Unix `SIGTERM` / Windows `CTRL_BREAK_EVENT` 立即释槽），结束时只退出自己启动的fixture。

<a id="workspace-contracts"></a>
### Windows CI 与本地同口径检查

在仓库根目录运行 `node scripts/check-workspace.mjs`，有 Make 的环境也可用 `make check-workspace`。需要 [mise.toml](../mise.toml) 指定的 Rust、Cargo、Node，另需 rustfmt、Clippy、npm、可用的原生链接器和带 `tomllib` 的 `python`（3.11+，工作流使用 3.13）。

1. [检查入口](../scripts/check-workspace.mjs)在系统临时目录新建 `injectra-contracts-*`，只对检查子进程设置环境。日志首行给出本次目录，记录版本与锁文件 SHA-256。Cargo 产物使用新的 `cargo-target`，包管理器可复用下载缓存。
2. [依赖准备](../scripts/setup-tests.mjs)分别按 [Web 锁文件](../tests/package-lock.json) 和 [Windows 准备/测试锁文件](../crates/preparation/tools/package-lock.json) 执行 `npm ci`。`INJECTRA_CACHE_DIR` 下的 `test-tools` 提供 `jsdom`，`INJECTRA_WIN_TEST_TOOLS` 指向同级 `windows-test-tools`，提供 `resedit`。检查跳过 Electron 二进制下载，不启动应用。
3. 每次只把一组工具路径指向空目录，要求运行时、Gecko HTML 或 Windows PE 测试明确报出对应的缺失模块。随后以正常目录逐文件运行 Node 测试，输出实际清单。Windows 目录中新增的 `*.test.mjs` 自动纳入，缺少既有四个入口会失败。
4. 验证 WebView2、请求启动器与 Windows V8 附加的 Python 合同、全工作区格式、构建、Clippy、Rust 测试、依赖与 D-010 策略检查、文档链接。此处 Python 运行 `tests.frida.test_webview2_route`、`tests.frida.test_request_runner` 和 `tests.frida.test_v8_attach`；历史验证归档离线复算可按需运行 `make test-validation-archives`。完整 macOS Frida 合同与应用实机验证仍由各自入口执行。

检查不改现有测试安装。失败后可按日志路径保留现场，重新执行会使用新的目录。离线运行需要 Cargo 与 npm 下载缓存已预热。GitHub 作业仅[手动触发](github.md)，本地结果与云端运行分开记录。

### 缓存与构建产物

默认缓存根在 Unix 为 `${XDG_CACHE_HOME:-$HOME/.cache}/injectra`，在 Windows 为 `%LOCALAPPDATA%\injectra`（当未设置 `INJECTRA_CACHE_DIR` 与 `XDG_CACHE_HOME` 时）：`cargo-target/` 构建产物、`test-tools/` 锁定测试依赖、`frida/` 可选 Frida 虚拟环境、`preparation-tools/` 可选准备工具、`runs/electron-*/` 每次验证的 profile、日志与结果。`INJECTRA_CACHE_DIR` 可整体覆盖；`CARGO_TARGET_DIR` 可单独覆盖构建位置。覆盖路径仍应选仓库及同步目录之外。

独立安装二进制可使用 `cargo install --path crates/cli --locked` 或 `cargo install --git https://github.com/sqmw/injectra --tag v0.2.0 --locked injectra-cli`；第一方 JS/Python 助手均已内嵌，但可选 Frida 与准备工具仍需按上述环境变量或 `node scripts/setup-frida.mjs` / `node scripts/setup-preparation-tools.mjs` 准备。

这些数据不是源码真相；恢复时使用Cargo/npm锁文件重建，历史测试证据保留在原run，项目[验证摘要](validation.md)记录相对run身份。不要把cache、profile、日志和调试输出提交Git。没有正式发布或远端服务。

## 可选Mac后端

默认CDP命令保持兼容。新增后端、会话准备和锁定依赖见[Frida](frida-backends.md)；WKWebView执行与边界见[WebKit](webkit-backend.md)。构建产物可以离开源目录，第一方helper已嵌入Rust可执行文件；外部可选依赖与缓存仍须准备。开发工作树可通过CARGO_TARGET_DIR选择独立编译缓存，避免不同窗口覆盖同一个开发可执行文件。

## pre-runtime CLI dev 与跨引擎零改包 dev

对已开启运行态通道的任意主流宿主（Electron / CEF / QtWebEngine / NW.js / Firefox Gecko / WebView2 / WKWebView），无需改包或安装准备工具，可直接启动零改包运行态 `dev`（锁与 `Journal` 保存在 `INJECTRA_CACHE_DIR/runtime-dev/<hash>/`）：

```sh
injectra dev --port 9222 --bundle "$MANIFEST" [--target "$TARGET_ID"] [--reapply-on-reload]
injectra dev --backend gecko-bidi --port 9222 --bundle "$MANIFEST" [--target "$TARGET_ID"] [--reapply-on-reload]
injectra dev --backend webview2 --pid "$PID" --bundle "$MANIFEST" [--target "$TARGET_ID"]
```

需要为无外部调试口的 Electron 宿主准备派生副本时，先运行 `make setup-preparation`（Windows 无 `make` 时运行 `node scripts/setup-preparation-tools.mjs`）安装锁定工具（`<= 3` 包）到仓库外缓存，或以 `INJECTRA_PREPARATION_TOOLS` 指定已有工具目录，然后使用构建的 `injectra`：

```sh
injectra prepare --app "$APP" --output "$DERIVED_DIR" --data-mode isolated
injectra dev --artifact "$ARTIFACT_JSON" --bundle "$MANIFEST" [--reapply-on-reload]
# 有多个页面时交互选择，或显式指定该开发实例的网页ID：
injectra dev --artifact "$ARTIFACT_JSON" --bundle "$MANIFEST" --target "$PAGE_ID"
# 或对已运行的派生/attach-v8 实例执行无状态单次命令与多绑定配方：
injectra targets --backend bootstrap --artifact "$ARTIFACT_JSON"
injectra recipe run --artifact "$ARTIFACT_JSON" --binding "$BINDING_JSON"
```

prepare输出artifact_file；将其作为ARTIFACT_JSON。APP为原应用路径（macOS `.app` 或 Windows 应用目录/可执行文件），DERIVED_DIR为仓库外新副本父目录；manifest沿用v1格式，用户用现有编辑器修改声明的文件（变更 `css_mode` 或 `mount_mode` 同样触发新版本应用）。shared需要用户明确接受该应用共享数据；isolated不是账号安全沙箱承诺，沙箱宿主无法建立条件时拒绝。不支持用户startup.cjs或`.jsc`字节码入口。准备记录`entry_strategy`为`cjs-insert`、`main-delegate`或`esm-delegate`（Windows V8附加模式为`windows-v8-attach`），并增量写入 `packaging`/`control_plane`/`preparer_family`/`launch`；旧记录缺少这些字段仍可加载。macOS端通过`make test-preparation`验收5类布局与无状态 Bootstrap/配方/重载回归；Windows端提供`make test-windows`（`scripts/windows-formal-smoke.mjs`）验收全部5类布局（含 `esm_asar` + PE `INTEGRITY`）与 `attach-v8`。

dev为前台命令，stdout为JSONL事件：dev-ready、目标列表/选择、target-rebound（仅显式 `--reapply-on-reload` 时）、execution、source-error和可关联log（Bootstrap）；stderr仍以injectra前缀报告最终失败。execution包含request_id、version、target、files、certainty、result/error与可确定的JS位置。窗口效果直接在App查看。

默认页面重建/关闭后停止监听并由使用者重新运行dev；显式传入 `--reapply-on-reload` 且 `Journal` 干净时，允许在同页同 URL 重载后自动重绑并重应用当前增量（URL 变化或跨源跳转仍停止；Frida 后端 `webview2`/`electron-gadget`/`webkit` 为保持空闲零附着不执行后台重载轮询）。Bootstrap 客户端同时在心跳与上报前通过 `webContents.getAllWebContents()` 对齐活跃页面，防止宿主入口或二次启动壳调用 `app.removeAllListeners()` 清除 `web-contents-created` 监听后漏报新窗口。已运行的精确派生实例会复用，不自动退出原实例。Unix `SIGINT`/`SIGTERM` 与 Windows `CTRL_C`/`CTRL_BREAK`/`CTRL_CLOSE` 均优雅停止监听、释锁并退出 `0`（不退出 App、不撤销代码；二次信号强制按 `130`/`143` 退出）。文件改变不会重新准备应用包。端口在prepare时选择并保存，冲突明确失败，不自动修改已签名配置。

Unknown或上次异常退出遗留pending时，先核对App实际效果；明确接受新一次执行后使用：

```sh
injectra dev --artifact "$ARTIFACT_JSON" --bundle "$MANIFEST" --acknowledge-unknown "$REQUEST_ID"
```

这会开始新请求，不是重放旧请求。准备记录、配对密钥、最新回执、锁和进程日志在仓库外派生目录；不要将pairing.json或带密钥的包内config.json发布。make test-preparation运行自有目录/ASAR Electron验收，不触碰安装应用。
