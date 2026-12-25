# 代码地图

当前方向见[dev模式](dev-mode.md)。代码存在、当前需求和完成验收是三件事；下列v1留存模块不作为继续开发工作台的指令。


先读本页，按关键词进入对应模块；不要批量读取整个源码树。

[35 款接入能力审计](../validation/t138/README.md) · [固定分母、逐步证据、配方与回收离线复算](../../tests/validation/macos-reuse.test.mjs)。按产品拆分正式命令、声明式配置、外围逻辑和独立验收职责。

[普通版公开接口与自有标记](../validation/t137/README.md) · [脚本字典、观察缺口和新增静态样本复算](../../tests/validation/macos-public-interfaces.test.mjs)。仅读取归档。

[普通版 WebKit 接入边界](../validation/t136/README.md) · [六轮界面观察、参数负对照和跨批次归并](../../tests/validation/macos-webkit-access.test.mjs)。离线核对，不连接应用或读取真实会话。

[Mac 非浏览器主内容区验证](../validation/t135/README.md) · [CEF、QtWebEngine、WebKit 准入及回收归档复算](../../tests/validation/macos-business.test.mjs)。仅离线读取证据。

[Mac 兼容性定向补验](../validation/t134/README.md) · [独立页面、重启与增量核验](../../tests/validation/macos-priority.test.mjs)。针对原未验证产品逐 ID 对齐，不启动真实应用。

[Mac 兼容性矩阵](../validation/t133/README.md) · [去重、历史隔离、准入和导出一致性](../../tests/validation/macos-closure.test.mjs)。仅核对静态归档，不访问应用、用户配置或外部服务。

[普通发行版及重启复验](../validation/t132/README.md) · [跨轮身份、页面读回、样式和应用包差异回放](../../tests/validation/macos-release.test.mjs)。离线读取本批证据，不重新打开应用或影响用户配置。

[正式 CLI 实测](../validation/t131/README.md) · [WKWebView 双页、Tauri、NW.js、按产品去重与回收回放](../../tests/validation/macos-cli.test.mjs)。回放读取脱敏记录，未提供新的产品后端或启动路径。

[外部 SDK 与正式 CLI 分列](../validation/t130/README.md) · [外部交付、初态和恢复核验](../../tests/validation/macos-external.test.mjs) · [Sigil 按钮与脚本状态](../../tests/validation/sigil-events.test.mjs)。仅读取脱敏的本机观察。原有 Web 程序生成仍在下方 `crates/web` 入口，没有增加自动化后端。

[Mac 多引擎实测与回收](../validation/t129/plan.md) · [首批安装归属和回收](../../tests/validation/macos-recovery.test.mjs) · [实机回执、文档内对照和子帧边界](../../tests/validation/macos-engines.test.mjs)。两套检查仅回放脱敏证据，不执行卸载或启动应用。

[macOS 分层实测](../validation/t128/README.md) · [候选与首轮校验](../../tests/validation/macos-pool.test.mjs) · [实测回执与覆盖复算](../../tests/validation/macos-coverage.test.mjs) · [采样质量](../../tests/validation/observation-quality.mjs) · [历史回查](../../tests/validation/history-quality.test.mjs)。当前选页使用下方 `reviewReadiness`，旧版间隔重置仅在 `reviewLegacyReadiness` 重放。

[验证方法](../validation/t121/README.md) · [离线页面身份、持续就绪与重启绑定判定](../../tests/validation/readiness.mjs) · [边界测试](../../tests/validation/readiness.test.mjs) · [实测重放](../../tests/validation/replay.test.mjs)。仅消费脱敏观察，不参与产品运行或 CLI 分派。

[交互桌面检查](../validation/t122/README.md) · [原生窗口证据重放](../../tests/validation/desktop.test.mjs)使用[脱敏时序](../validation/t122/observations.json)检查窗口归属、可见性和身份变化，不产生页面写入许可。

[业务页面观察](../validation/t122/roles/README.md) · [角色与信号连续性判定](../../tests/validation/role-evidence.mjs) · [时序重放](../../tests/validation/role-evidence.test.mjs)。仅处理脱敏观察，原生信号稳定不代表页面可执行。

[原生页面身份复核](../validation/t122/five/README.md) · [按区域核对可见信号和连续区间](../../tests/validation/page-identity.mjs) · [换序、跨区域误配及工具中断重放](../../tests/validation/page-identity.test.mjs)。只用于离线核对，不参与运行时选择。

[欢迎窗口与多页面对照](../validation/t122/vscode/README.md) · [欢迎标签、文档层级与可见窗口中断](../../tests/validation/welcome-window.test.mjs) · [自有 Electron 主页面与子页面写入回执](../../tests/validation/nested-control.test.mjs)。两类记录独立重放。

[双端真实应用原配置复验](../validation/t123/README.md) · [逐项处置、连续区间、CLI 回执与页面读回](../../tests/validation/live-batch.test.mjs) · [Xmind 三页焦点、Readest 空书架及重启身份](../../tests/validation/live-roles.test.mjs)。仅离线重放，不改变产品选页或执行逻辑。

[十项复验](../validation/t124/README.md) · [原生停点、复显和空列表反例](../../tests/validation/ten-applications.test.mjs) · [空白欢迎工作台、非模态遮挡与两种渲染结果](../../tests/validation/welcome-results.test.mjs)。只消费脱敏证据。

[Logseq 资源与重启绑定](../validation/t122/logseq/README.md) · [证据重放与反例](../../tests/validation/logseq-restart.test.mjs)复用连续就绪判据，校验前序退出、同一资源、新实例和页面生命周期，不改产品分派。

| 能力 | 源码入口与职责 | 上下游边界 | 测试与专题 |
| --- | --- | --- | --- |
| 核心契约 | [core](../../crates/core/src/lib.rs)：BackendId/TargetRef/Capability/Error | 无执行域/JSON依赖；能力检查、确定性标识与错误原因链 | 身份/错误测试；[架构](boundaries.md) |
| 平台公共支撑 | [platform-common](../../crates/platform-common/src/lib.rs)：路径规范化/根包含检查、SHA-256/二进制魔数探测、命令行切分与辅助进程判定 | 跨平台复用基础层，只依赖 `core` | 内联单测；[架构](boundaries.md) |
| 纯 Rust ASAR | [asar](../../crates/asar/src/lib.rs)：ASAR 读写、条目提取、流式重建与增量 `append_rewrite`、`4 MiB` 块完整性 | 统一供 `hosts` 与 `preparation` 使用，依赖 `core`/`platform-common` | 内联单测；[依赖减重](dependency-reduction.md) |
| 回环 WS-RPC 传输 | [ws-rpc](../../crates/ws-rpc/src/lib.rs)：本地回环 WebSocket JSON-RPC 客户端与超时控制 | 统一供 `cdp` 与 `gecko-bidi` 复用，只依赖 `core` | 内联单测；[架构](boundaries.md) |
| Web载荷加载 | [bundle.rs](../../crates/web/src/bundle.rs)、[dom.rs](../../crates/web/src/dom.rs)、[selector.rs](../../crates/web/src/selector.rs)：版本/路径/资源限制、`CssMode`/`MountMode`、`validate_id`、纯Rust安全DOM编译（拒绝`<script>`、`on*`与`iframe[srcdoc]`）与声明式`TargetSelector` | 本地manifest → Bundle/DOM树；URL/Title/排除模式/嵌套帧/`ignore_case`/`PageContext`选择器（0命中含`observed`/`rejected_by`/`samples`诊断的`TargetNotFound`、`ExactOne`多命中`AmbiguousTarget`） | 内联单测、[临时夹具](../../tests/support/bundle.rs)；[使用](../dev.md) |
| 程序生成与 RPC 适配 | [web](../../crates/web/src/lib.rs)、[rpc.rs](../../crates/web/src/rpc.rs)：共享runtime嵌入、`Bundle::load_with_assets`/`compile_apply`/`page_state`、`PageRpc`（含`validates_target_on_eval`去冗余附着）/`RpcWebBackend` 公共适配 | Bundle/表达式/页面状态 → JS程序；为 Frida 路由后端提供统一适配器 | Electron端到端与Trusted Types/CSP实测 |
| 共享注入执行 | [runtime.js](../../web/runtime.js)：拥有节点、清理、静默 CSP `style-src` 拦截检测（`!style.sheet` → `PolicyBlocked`）、显式 opt-in `adoptedStyleSheets` 与 open `ShadowRoot`、XHTML/XML 命名空间与属性安全挂载、声明式安全DOM挂载、`waitMs`有界等待`DOMContentLoaded`、list注册表查询、重复/并发注入 | 单次注入、只读查询及既有辅助行为；无平台判断、无宿主 nonce 窃取或自动导航恢复 | [runtime.test.mjs](../../tests/runtime.test.mjs) |
| CDP发现与连接 | [discovery.rs](../../crates/cdp/src/discovery.rs)、[session.rs](../../crates/cdp/src/session.rs)（含 `session/{frame,preload}.rs`）、[WebBackend](../../crates/cdp/src/lib.rs) | 顶层页、`/devtools/iframe/`、子帧树、OOPIF（声明 `WEB_TARGETS_FRAMES` + `WEB_TARGETS_GUEST_VIEW`）、`undefined -> null` 归一、`Page.addScriptToEvaluateOnNewDocument` 与 `Target.setAutoAttach` 生命周期事件 → WebSession / PreloadSession | [传输合同测试](../../crates/cdp/src/session/tests.rs)；Electron/Windows 实测 |
| Gecko BiDi 正式后端 | [gecko-bidi](../../crates/gecko-bidi/src/lib.rs)（含 `identity.rs`/`session.rs`） | 单次运行内内部连接槽复用（遇错即 poison、`PreloadSession` 隔离、析构 `session.end`）、声明 `WEB_TARGETS_FRAMES`、预过滤/跳特权页/紧超时/上限 8/fail-open 懒加载真实 `document.title`、递归 `SubFrame`、跨进程 `gecko-tab:` ID 与 `script.addPreloadScript` → WebSession / PreloadSession | [合同单测](../../crates/gecko-bidi/src/tests.rs)；Firefox/LibreWolf/Zen 实测；[Gecko说明](../gecko-validation.md) |
| WebView2 COM 正式后端 | [webview2](../../crates/webview2/src/lib.rs)、[webview2_route.py](../../crates/webview2/helper/webview2_route.py)、[webview2_agent.js](../../crates/webview2/helper/webview2_agent.js)（含 `win32_ui.js`/`com_discovery.js`/`com_exec.js`） | Windows x64 免重启/免调试口 `ICoreWebView2` 动态定位（冻结 IID + PE `.pdata` 边界、分组前缀堆扫描、多接口 COM 聚类过滤孤立单虚表指针）、非侵入式 `WH_CALLWNDPROC` + `WM_NULL` 同步屏障按 STA UI 线程编组、显式 `script.unload()` + `frida-agent` 卸载等待、真实 `get_DocumentTitle` 标题与 COM 引用计数，仅声明 `PAGE_EVALUATE` → WebSession | [webview2_route 单测](../../tests/frida/test_webview2_route.py)；Windows Win32/WinForms/WPF 自有宿主与 `pot`/`hoppscotch` 实测；[D-019](../DECISIONS.md#d-019) · [D-030](../DECISIONS.md#d-030) |
| macOS平台 | [platform-macos](../../crates/platform-macos/src/lib.rs)（含 `bundle.rs`/`macho.rs`/`codesign.rs`/`process.rs`）：纯Rust XML plist、.app元数据与子可执行上溯、嵌套 `Contents/Helpers/*.app`/`Applications/*.app` 发现、`alternate_executables` 过滤 `.dylib` 与 Mach-O 共享库、嵌套框架扫描、otool/codesign 与只读进程/映射/回环端口枚举 | 路径/PID → ApplicationInfo / ProcessSummary；无宿主决策或自动杀进程 | 只读诊断与Electron/包装壳.app规划实测 |
| Windows平台 | [platform-windows](../../crates/platform-windows/src/lib.rs)、[pe.rs](../../crates/platform-windows/src/pe.rs)（含 `pe/{rsrc,exports,imports}.rs`）：目录/`bin/`兄弟运行时（`jbr`/`jre`/`runtime`）与深层子目录布局、PE架构、`INTEGRITY`/`ELECTRONASAR`、`.edata` MSVC V8 导出、Import/Delay-Import 表扫描与只读进程/模块/回环端口枚举 | 路径/PID → WindowsAppLayout / PeSummary / ProcessSummary；无unsafe、无宿主决策 | PE32/64 `.edata`/Import 与版本化/JBR 目录单测；[多架构机制](host-mechanisms.md) |
| Web执行契约 | [contracts](../../crates/web/src/contracts.rs)：WebBackend/WebSession/`PreloadSession`/`PAGE_PRELOAD`/`PreloadRegistration`/`LifecycleEvent`/`PageContext` 与`preload_apply` | 声明顶层页、子帧与文档初始化预载ISP扩展契约，区别于通用JS环境 | [应用合同测试](../../crates/application/tests/web_contract.rs) |
| 应用用例 | [application](../../crates/application/src/lib.rs)、[preload.rs](../../crates/application/src/preload.rs)、[recipe.rs](../../crates/application/src/recipe.rs)：`targets`/`select_targets_wait`/`targets_with_frames`/apply/remove/list/eval/`page_state`/`preload_watch`/`preflight_bindings`/`execute_bindings`/`execute_binding` | 注入后端与`PayloadBinding` v1（含`remove`/`list`/`eval`/`state`与`bind_as`/`target_alias`实时复验）；身份、能力、选择器与策略错误检查，不自动重放`Unknown` | [应用合同测试](../../crates/application/tests/web_contract.rs) · [配方进度](../../crates/application/tests/recipe_progress.rs) |
| 原生域 | [target](../../crates/native/src/target.rs)、[memory](../../crates/native/src/memory.rs)：原生目标、地址、独立读写端口 | 无Web、无真实后端 | [受控缓冲区测试](../../crates/native/src/memory/tests.rs)、[契约](boundaries.md) |
| 宿主诊断、发现与规划 | [hosts/inspect](../../crates/hosts/src/inspect.rs)（`inspect/{binary_scan,evidence,routes,launch_plan,detectors}.rs`，含 `QtWebEngine`/JCEF/Fuse v1）、[fingerprint](../../crates/hosts/src/fingerprint.rs)、[结构输入](../../crates/hosts/src/companions.rs)、[acquire](../../crates/hosts/src/acquire.rs)、[临时子进程归属](../../crates/hosts/src/ownership.rs)、[recipe](../../crates/hosts/src/recipe.rs)、[discover](../../crates/hosts/src/discover.rs)（`discover/{process,probe,v8_target,wait,loopback}.rs`，含进程回环端口与 BiDi 探活） | 只读识别（输出`host_fingerprint`/`exe_digest`）、L1/L2双层指纹校验、`DataDirPolicy`隔离/用户配置与运行中实例复用、`HostRecipe` v1（含`extra_env`/`executable_override`）与受控启动 | [指纹与续期](../../crates/hosts/tests/recipe_fingerprint.rs)、ASAR/配方/等待/QtWebEngine/BiDi单测、Electron/Firefox/Windows实测 |
| CLI装配 | [main.rs](../../crates/cli/src/main.rs)、[args.rs](../../crates/cli/src/args.rs)、[output.rs](../../crates/cli/src/output.rs)、[endpoint.rs](../../crates/cli/src/endpoint.rs)、[backend.rs](../../crates/cli/src/backend.rs)、[bootstrap_session.rs](../../crates/cli/src/bootstrap_session.rs)、[commands](../../crates/cli/src/commands/mod.rs)、[recipe.rs](../../crates/cli/src/recipe.rs) | 参数 → 端点/工厂（含无状态 `--backend bootstrap` 与 `ManagedBootstrapBackend`）→ 诊断/`session wait`/`targets`完整过滤/`recipe compile --env`/`--executable-override`|`verify`|`run --host|--artifact`/适配/载荷 → 默认JSON或`--machine`信封 | [公共CLI执行器](../../scripts/lib/cli-smoke.mjs)、[Electron smoke](../../scripts/electron-smoke.mjs)、[Recipe smoke](../../scripts/recipe-smoke.mjs) |
| 离线归档测试支撑 | [archive-helpers.mjs](../../tests/validation/archive-helpers.mjs)、[asar.mjs](../../tests/support/asar.mjs) | 统一离线验证归档 JSON/CSV/快照读取与测试专用 ASAR 打包/增量夹具 | `make test-validation-archives` / `make test-windows-format` |
| 测试输入（非插件） | [临时夹具](../../tests/support/bundle.rs)、[Electron smoke](../../scripts/electron-smoke.mjs) | 仅在临时目录生成最小输入，结束后清理Rust夹具；不依赖插件库 | make check / make test-electron |
| 工程入口 | [Makefile](../../Makefile)、[cargo.sh](../../scripts/cargo.sh)、[测试环境](../../scripts/test-env.mjs) | 外部缓存，不污染同步工作区 | make check；[开发](../dev.md) |
| Windows CI 与本机对照 | [工作流](../../.github/workflows/ci.yml)、[工具版本](../../scripts/ci-versions.py)、[隔离检查](../../scripts/check-workspace.mjs)、[依赖准备](../../scripts/setup-tests.mjs) | 从 `mise.toml` 读取 Rust 和 Node 版本，分开安装 Web 与 Windows 锁定依赖 | `make check-workspace` · [运行范围](../dev.md#workspace-contracts) |
| 软件参考源码（非产品模块） | [references](../../references/README.md)：apps按软件/路线归档，shared保留Electron/V8桥接及Web程序生成器 | 不加入根workspace；不参与默认构建/测试/发布；不复制Web runtime | make -C references check/stats；[抖音证据](../compatibility/douyin-gadget.md) |
| 测试工具 | [setup-tests](../../scripts/setup-tests.mjs)、[锁文件](../../tests/package-lock.json)、[fixture](../../tests/electron/main.cjs) | 自有测试进程与profile | make test-electron；[验证](../validation.md) |
| 真实应用验证 | [verify-live](../../scripts/verify-live.mjs) 在精确目标上断言 CLI 面板行为，[面板读取](../../scripts/live-panel.mjs) 按 HTML 命名空间和 localName 兼容 HTML 与 XHTML | 仅接入显式端口和页面，不管理用户进程 | make verify-live · [HTML/XHTML 测试](../../tests/runtime.test.mjs) · [Sigil 的读回和交互差异](../validation/t129/sigil.md) · [豆包实测](../compatibility/doubao.md) |
| 架构依赖门 | [check-architecture](../../scripts/check-architecture.mjs)、[适配策略清单](../../scripts/adaptation-strategies.mjs) | Cargo 依赖方向、插件归属与 D-010 独立策略登记反查 | `make architecture-check` · [反例](../../tests/architecture/strategies.test.mjs) · [契约](boundaries.md) |
| 助手进程与请求目录 | [控制端](../../crates/frida/src/controller.rs)、[请求启动器](../../crates/frida/helper/request_runner.py)、[目录治理](../../crates/frida/src/requests.rs) | 标准流隔离、等待退出、已完成诊断留存与并发保护 | [管道](../../tests/frida/test_request_runner.py) · [超时](../../crates/frida/src/controller/tests.rs) · [修剪](../../crates/frida/src/requests/tests.rs) · [目录边界](../frida-backends.md#request-lifecycle) |
| 文档检查 | [check-docs](../../scripts/check-docs.mjs) | 相对链接/显式锚点/可达性，覆盖README与仓库文档 | make doc-check，不证明业务正确性 |

新增并列后端与会话收敛（`19 crate` 架构，含 `platform-common`/`asar`/`ws-rpc` 支撑层）：共享[Frida通信与会话管理](../../crates/frida/src/lib.rs)（[session_ops.py](../../crates/frida/helper/session_ops.py) 门面及 `session_register.py`/`session_launch.py`/`session_verify.py`/`rpc_io.py`）、[Electron Gadget](../../crates/electron-gadget/src/lib.rs)（含 [electron_pages.js](../../crates/electron-gadget/helper/electron_pages.js)）、[WebView2后端](../../crates/webview2/src/lib.rs)、[CLI装配](../../crates/cli/src/backend.rs)；[使用/边界](../frida-backends.md)。

[WKWebView后端](../../crates/webkit/src/lib.rs)复用Frida通信；原生主线程API、异步completion与范围见[WebKit说明](../webkit-backend.md)。

Frida内部边界：[控制端执行](../../crates/frida/src/controller.rs)、[会话模型](../../crates/frida/helper/session_model.py)、[目标接口](../../crates/frida/helper/contracts.py)、[Mac本机核验](../../crates/frida/helper/target_macos.py)、[连接器](../../crates/frida/helper/transport.py)；详见[设备边界](device-boundaries.md)。

WK宿主边界：[Mac AppKit发现/调度](../../crates/webkit/helper/macos_appkit.js)与[WK执行/回调](../../crates/webkit/helper/webkit_agent.js)由[入口](../../crates/webkit/helper/agent.js)装配；[宿主合同](../../tests/webkit/host-contract.test.mjs)不代表手机实现。

Gecko正式CLI后端与专项验证：正式BiDi后端位于[gecko-bidi](../../crates/gecko-bidi/src/lib.rs)（`--backend gecko-bidi`）；[官方下载校验](../../scripts/setup-gecko-tests.py)与[Firefox实机测试](../../scripts/gecko-smoke.mjs)按[验证边界](../gecko-validation.md)在macOS Firefox 160.0复核，[测试用BiDi连接](../../tests/gecko/bidi-client.mjs)仍只作测试夹具。

Thunderbird验证：[宿主与内容页测试](../../scripts/thunderbird-smoke.mjs)、[Marionette测试连接](../../tests/gecko/marionette-client.mjs)、[共用runtime断言](../../tests/gecko/runtime-checks.mjs)；[说明](../thunderbird-validation.md)，不作为公开产品后端。

Thunderbird宿主差异：[tabmail目标发现/世代核验](../../tests/gecko/thunderbird-host.mjs)、[原Window调试执行](../../tests/gecko/page-world.mjs)；仅测试用，标准BiDi发现限制及特权HTML过滤见上述验收。

Thunderbird HTML补充验证：[测试用装配器](../../tests/gecko/parsed-html.mjs)、[装配与套件隔离单测](../../tests/gecko/parsed-html.test.mjs)；[V2路线验收与原合同边界](../validation/thunderbird-html.md)。不注册正式CLI、不修改共享runtime。

原生函数Hook可行性验证：原 `scripts/frida-hook-smoke.py` 与 `tests/frida/native-hook.js` 已随 T-139 退役，保留[抖音失败与控制正例边界](../compatibility/douyin-native-hook.md)，不属于已交付页面后端或插件。

Objective-C分派Hook专项：[受控启动测试](../../scripts/objc-hook-smoke.py)、[自有对象IMP替换agent](../../tests/frida/objc-dispatch-hook.js)、[判定/所有权测试](../../tests/frida/test_objc_hook.py)；[抖音实机证据与限制](../compatibility/douyin-objc-hook.md)。不注册正式后端，不修改Web runtime。

真实宿主Hook：[受控入口](../../scripts/host-hook-smoke.py)、[宿主事件agent](../../tests/frida/host-dispatch-hook.js)、[判定测试](../../tests/frida/test_host_hook.py)；与自有对象实验共享[启动/身份/释放夹具](../../tests/frida/gadget_probe.py)，[抖音实测](../compatibility/douyin-host-hook.md)，仅测试、不注册产品后端。

启动诊断：[观察入口](../../scripts/observe-macos-startup.py)、[进程/HTTP证据模块](../../tests/support/startup_observation.py)、[边界测试](../../tests/frida/test_startup_observation.py)、[真实交接夹具](../../tests/frida/test_startup_observation_process.py)；[工具合同](../validation/startup-observer.md)与[阿里实验](../compatibility/adrive-startup.md)。只观察、无载荷，不自动终止目标子树。

历史资源补丁专项（已退役）：原 `scripts/adrive-resource-smoke.mjs`、`scripts/resource-patch-smoke.mjs`、`scripts/qq-theme-preview.mjs` 及 `tests/resource-patch/*` 已随 T-139 清理（正式跨平台准备器由 [crates/preparation](../../crates/preparation/src/lib.rs) 与 [crates/asar](../../crates/asar/src/lib.rs) 承接）；历史实测结论保留在[阿里实机证据](../compatibility/adrive-resource-patch.md)、[三款顺序实测](../compatibility/three-app-resource-patch.md)与[QQ粉紫预览边界](../compatibility/qq-pastel-preview.md)。

## T-040 CLI收敛

工作台、Studio与完整workspace已移除；旧代码由Git与仓库外恢复快照保留。

| 能力 | 当前入口 |
| --- | --- |
| 页面增量版本与执行 | [application dev](../../crates/application/src/dev/mod.rs)，复用Web契约与共享runtime |
| 入口布局/委托 | [入口策略](../../crates/preparation/helper/entry.mjs)，CJS明文插入（`cjs-insert`）、原加载器委托（`main-delegate`）与ESM委托（`esm-delegate`）；[QQ复验](../validation/qq-cli-dev.md) |
| 通用准备 | [preparation](../../crates/preparation/src/lib.rs)（`pipeline`/`workspace`/`artifact`/`attach`/`launch`/`rpc`/`packaging/{macos,windows}`/`strategies/electron/{mod,integrity_macos}`）、[asar](../../crates/asar/src/lib.rs)、[node_ops.mjs](../../crates/preparation/helper/node_ops.mjs)、[copy_tree.mjs](../../crates/preparation/helper/copy_tree.mjs)、[pe_integrity.mjs](../../crates/preparation/helper/pe_integrity.mjs)、[platform.py](../../crates/preparation/helper/platform.py)（宿主无关），纯Rust编排macOS/Windows probe/plan/prepare、Fuse v2摘要与数据驱动派生实例启动；[多架构机制](host-mechanisms.md) · [依赖减重](dependency-reduction.md) · [验收](../validation/cli-dev.md) |
| CLI dev装配 | [dev](../../crates/cli/src/dev.rs)、[跨引擎传输](../../crates/cli/src/dev/transport.rs)（`BootstrapDevTransport` / `RuntimeDevTransport`）、[最小未决记录](../../crates/cli/src/dev/journal.rs)；[macOS夹具](../../scripts/preparation-smoke.mjs) · [Windows验收脚本](../../scripts/windows-formal-smoke.mjs) · [M-011双端报告](../validation/m11-pre-runtime/README.md) |
| Windows V8附加 | [v8_attach.py](../../crates/frida/helper/v8_attach.py)（[单测](../../tests/frida/test_v8_attach.py)）、[v8_windows.js](../../crates/frida/helper/v8_windows.js)、[target_windows.py](../../crates/frida/helper/target_windows.py)与`session attach-v8` |
| App引导与认证通信 | [Bootstrap](../../crates/bootstrap/src/lib.rs)（含 [host.rs](../../crates/bootstrap/src/host.rs)、[routes.rs](../../crates/bootstrap/src/routes.rs) `Origin`+回环`Host`守卫、`broker/{auth_store,session_store,dispatcher,event_log}.rs` 与确定性 `public_id`），没有浏览器工作台API |

当前范围见[dev模式](dev-mode.md)，旧方案见[历史入口](../implementation/platform-v1.md)。

Windows复验：[逐应用证据](../validation/windows-apps.md)、[交互启动/原生CLI编排](../../scripts/windows-cdp-smoke.py)、[共享ASAR格式](../../crates/preparation/helper/archive.mjs)。Windows Gecko/Hook/资源副本目前是测试工具，不额外宣称正式产品后端支持。

Windows 验证工具的[运行条件和检查](../validation.md#windows-tools)分三处。SSH 编排与[离线汇总](../../scripts/summarize-windows-tests.py)共用[目标与通过判据](../../scripts/windows_validation.py)，[收尾](../../scripts/windows_cleanup.py)核对进程、监听、任务和隧道。固定测试套件由[交互桌面入口](../../scripts/windows-desktop.ps1)和[执行器](../../scripts/windows-worker.mjs)运行。Gecko 的[分发与配置](../../scripts/gecko-host-env.mjs)和[进程归属](../../scripts/windows-process.mjs)只服务测试。

Windows九项复验：[实机与剩余入口](../validation/windows-retries.md)。[MSVC V8](../../crates/frida/helper/v8_windows.js)（正式附加见 [v8_attach.py](../../crates/frida/helper/v8_attach.py)）、[CEF初始化](../../tests/windows/cef-init.js)、[包内链接复制](../../crates/preparation/helper/copy_tree.mjs)分别独立；其中 CEF 初始化探针不进入公共core或正式适配方案注册。
