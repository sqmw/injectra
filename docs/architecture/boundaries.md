# 可插拔架构

## 产品与长期边界

本页维护注入核心与执行域契约，产品责任见[需求](../requirements.md)。长期执行域边界已经按[D-004](../DECISIONS.md#d-004)建立，不把页面JS假设写入通用核心。产品native crate只有契约及测试内缓冲区；[references](../../references/README.md)中的真实应用参考脚本不构成产品后端。T-040已按用户批准计划升为v3，当前方向为[通用注入核心与dev模式](dev-mode.md)，使用现有编辑器、真实App反馈；当前验收范围见[CLI dev](../validation/cli-dev.md)。工作台、内置编辑器、完整工作区、管理平台、Agent和自动恢复不在范围内。

## 模块与依赖

```mermaid
flowchart TD
  CLI[CLI 装配] --> APP[application Web用例]
  CLI --> CDP[cdp 真实页面后端]
  CLI --> GB[gecko-bidi Firefox BiDi后端]
  CLI --> EG[electron-gadget 页面后端]
  CLI --> WK[webkit 页面后端]
  CLI --> WV2[webview2 组件后端]
  CLI --> BOOT[bootstrap 引导通道]
  CLI --> PREP[preparation 派生准备]
  CLI --> HOST[hosts 宿主诊断/发现与规划]
  CLI --> FRIDA[frida 可选通信]
  APP --> WEB[web 页面契约/载荷与web::rpc]
  CDP --> WEB
  CDP --> WSRPC[ws-rpc 回环WS/JSON-RPC传输]
  GB --> WEB
  GB --> WSRPC
  EG --> WEB
  WK --> WEB
  WV2 --> WEB
  BOOT --> WEB
  EG --> FRIDA
  WK --> FRIDA
  WV2 --> FRIDA
  PREP --> BOOT
  PREP --> ASAR[asar 纯Rust ASAR读写]
  PREP --> PCOM[platform-common 路径/摘要/命令行公共层]
  PREP --> MAC[platform-macos 元数据与进程枚举]
  PREP --> WIN[platform-windows 布局/PE与进程枚举]
  HOST --> ASAR
  HOST --> PCOM
  HOST --> MAC
  HOST --> WIN
  ASAR --> PCOM
  MAC --> PCOM
  WIN --> PCOM
  WSRPC --> CORE[core 通用基础]
  PCOM --> CORE
  WEB --> CORE
  APP --> CORE
  FRIDA --> CORE
  NATIVE[native 原生契约] --> CORE
  WEB --> JS[唯一 web/runtime.js]
```

| 模块 | 职责与边界 |
| --- | --- |
| core | BackendId、TargetRef、Capability、错误类别（含`PolicyBlocked`策略拦截、`AmbiguousTarget`多目标歧义与`RecipeStale`配方过期）/阶段/执行确定性；无项目crate依赖、无serde_json，无页面/进程操作方法 |
| platform-common | 跨平台共享基础支撑：路径规范化与根逃逸校验、文件 SHA-256 与魔数/子串二进制探测、进程命令行切分与回环端口/辅助进程判定；只依赖 `core` |
| asar | 纯 Rust ASAR 二进制格式与完整性校验：Chromium Pickle 读写、条目查询/提取、流式重建与增量 `append_rewrite`、`4 MiB` SHA-256 块完整性；依赖 `core`、`platform-common` |
| ws-rpc | 共享本地回环 JSON-over-WebSocket 传输层（`LoopbackWebSocket`、有界超时读写与请求 ID 关联）；供 `cdp` 与 `gecko-bidi` 复用，只依赖 `core` |
| web | WebTarget、PageContext、声明式`TargetSelector`（含`url_exclude_globs`/`frame_name`/`parent_url_glob`/`guest_type`/`ignore_case`与失败诊断）、`WebBackend`（含`discovery_capabilities()`快速能力声明与`resolve_target_titles()`按需标题解析）/`WebSession` 及 ISP 扩展端口 `PreloadSession`（`as_preload`）；共享 `web::rpc`（`PageRpc`含`validates_target_on_eval()`/`RpcWebBackend` 适配器）、manifest v1（含`html_mode: inner-html|dom`、`css_mode: style|adopted-stylesheet`、`mount_mode: light|shadow`）单次资产加载与纯Rust安全DOM编译（含`iframe[srcdoc]`拦截）、`POLICY_ERROR_PREFIX`、`validate_id`、`page_state` 与共享程序生成；JSON返回值只属于Web域 |
| application | targets/`select_targets_wait`（执行发现前显式校验`WEB_TARGETS_FRAMES`/`WEB_TARGETS_GUEST_VIEW`能力并按需触发懒标题解析）/apply/remove/list/eval/`page_state`/`preload_watch`/`preflight_bindings`/`execute_binding`（`PayloadBinding` v1 多操作 `apply`/`preload`/`remove`/`list`/`eval`/`state` 与单次执行内 `bind_as`/`target_alias` 身份复验）与 `dev` 增量编排库用例；后端参数注入，通过 `as_preload` 与 `source_location_with` 保持对具体传输/引导实现解耦 |
| cdp | 既有CDP Web后端（按 `discovery`、`session/{frame,preload}` 拆分）；基于 `ws-rpc` 实现回环端口、顶层页与同源iframe/OOPIF/webview主世界上下文（声明 `WEB_TARGETS_FRAMES` + `WEB_TARGETS_GUEST_VIEW`）、预载与CDP响应/异常映射（含顶层 `undefined -> null` 归一）；不包含应用名称、载荷加载或原生方法 |
| gecko-bidi | 正式Firefox WebDriver BiDi Web后端（按 `identity`/`session` 拆分）；基于 `ws-rpc` 实现单次运行内内部连接槽复用（遇错即 poison/drop、`PreloadSession` 严格隔离、析构强制 `session.end`）、声明 `WEB_TARGETS_FRAMES`、预过滤/跳特权页/紧超时/上限 8/fail-open 懒加载真实 `document.title`、递归`SubFrame`、预载与`gecko-tab:`跨会话映射；只依赖core/web/ws-rpc |
| frida | 可选助手通信、身份核对、截止、macOS `session_ops`（按 `session_register`/`session_launch`/`session_verify`/`bootstrap_macos.js` 拆分）、Windows `target_windows.py`（含 `CreateToolhelp32Snapshot` 等待 `frida-agent` 卸载完成防连续附着竞态）与 MSVC V8 `v8_attach`（支持唯一短模块名）及公共 `rpc_io.py`；只依赖core，无Web/Node/应用业务假设 |
| electron-gadget / webkit / webview2 | 复用 `web::rpc::RpcWebBackend` 并列实现WebBackend/WebSession（声明 `validates_target_on_eval() == true` 消除 `connect()` 阶段冗余 Frida 附着），各自持有宿主桥接（Electron Gadget拆出独立 `electron_pages.js`；`webview2` 拆分为 `win32_ui.js`/`com_discovery.js`/`com_exec.js`/`webview2_agent.js`，面向 Windows x64 免重启 `ICoreWebView2` 组件层注入，支持非侵入式 `WH_CALLWNDPROC` + 同步 `WM_NULL` 卸载屏障按 STA UI 线程编组、分组前缀堆扫描与多接口 COM 对象聚类过滤孤立单虚表指针、COM 引用计数与真实 `get_DocumentTitle` 标题，仅声明 `PAGE_EVALUATE`）；依赖core/web/frida |
| native | NativeTarget、目标架构/地址、NativeSession及独立MemoryRead/MemoryWrite；受控测试与生产契约分开，无真实后端或Web依赖 |
| platform-macos | inspect_app（纯 Rust XML plist 解析、子可执行 `.app` 上溯、嵌套 `Contents/Helpers/*.app` / `Contents/Applications/*.app` 发现、`alternate_executables` 过滤 `.dylib` 与 Mach-O 共享库 `MH_DYLIB`/`MH_BUNDLE`、有界嵌套框架扫描与按需签名/链接检查）与只读进程/动态库映射/回环监听端口枚举；依赖 `core`/`platform-common`，不识别宿主或自动结束进程 |
| platform-windows | inspect_layout（`bin/` 上溯含兄弟 `jbr`/`jre`/`runtime`、深度 ≤7 引擎扫描含 `jcef_helper.exe`、`alternate_executables`）、进程/模块/回环监听端口枚举与纯Rust只读PE解析（按 `pe/{rsrc,exports,imports}` 拆分）：PE架构（x86/x64/arm64）、`INTEGRITY`/`ELECTRONASAR`、`.edata` MSVC V8导出与 Import/Delay-Import 表检测；无unsafe、不识别浏览器策略 |
| hosts | 跨宿主只读识别（`inspect/{binary_scan,evidence,routes,launch_plan,detectors}`，含 `QtWebEngine`/JCEF/Electron Fuse v1 与 Chromium 136+ 说明、惰性缓存 `HostEvidence` 与 `HostDetector` 责任链）、L1/L2双层指纹校验（`verify_host_fingerprint`、`CompanionSentinel`）、去重扫描会话获取（`discover/{process,probe,v8_target,wait,loopback}`，含进程回环端口与 CDP/BiDi 探活、`web_ready_bidi`、`acquire_managed_loopback`/`DataDirPolicy` 及 `extra_env`/`executable_override`）与受控启动规划；依赖 `platform-common`/`asar`/`platform-macos`/`platform-windows`，不强制终止既有用户进程 |
| preparation | 派生副本准备与引导装配（纯 Rust `pipeline` 编排 + 封闭 `PreparerKind` 策略 + `workspace` 安全核 + `packaging/{macos,windows}` 宿主无关打包 + 数据驱动 `LaunchSpec`；JS 侧仅保留延迟按需加载的薄分发器 `node_ops.mjs`）；依赖 `core`/`bootstrap`/`platform-common`/`asar`/`platform-macos`/`platform-windows` |
| cli | 薄装配层（按 `args`/`output`/`endpoint`/`backend`/`commands/{page,session}`/`recipe`/`dev` 拆分），统一解析端点、构造后端、对齐 `targets` 过滤参数与 `recipe compile --env`/`--executable-override` 并输出兼容JSON或`--machine`信封；不承载注入用例流程 |

公共基础与原生契约可独立构建，不依赖浏览器库、Frida或原生FFI。当前采用静态crate装配；动态插件ABI和调度器不是此架构的必要前提。

<a id="d010-register"></a>
## 适配复用与插件化阈值

2026-11-11用户明确：按适配方案计数，阈值为32，见[D-010](../DECISIONS.md#d-010)。新增第33个正式适配方案前，必须完成适配方案插件化；32是演进触发阈值，不是应用数量或运行容量上限。达到阈值之前，也必须保持契约与具体实现隔离。

适配方案指需要独立维护的接入/执行实现或策略，包括具有独立代码路径的宿主ABI变体、应用专有接入特例；不按软件名称、文件/crate数、实例或纯配置记录计数。相同实现覆盖多个应用只算同一方案，改变路径/端口/目标ID不产生新方案。共用身份、传输、日志等辅助模块不各算一套完整方案；不能把不同适配代码塞进同一模块来少计。

[D-010 清单](../../scripts/adaptation-strategies.mjs)当前登记 **10/32**。七条接入与执行路线包括 CDP、Gecko WebDriver BiDi（`gecko-bidi`）、Electron Gadget、WKWebView（`webkit`）、[Windows WebView2](../DECISIONS.md#d-019)、Electron Bootstrap 和 Windows MSVC V8 附加（`windows-v8`）。三种准备入口为 `cjs-insert`、`main-delegate`、`esm-delegate`，见[宿主机制](host-mechanisms.md)。

`make architecture-check` 从 CLI 后端、会话与配方的路线枚举、实际后端分派、Bootstrap、V8 入口及准备器返回的策略标识反查登记。双向核对标识、实现文件和入口，缺项、重复、路径失效或超限均失败。[反例测试](../../tests/architecture/strategies.test.mjs)覆盖漏登和 32/33 边界。检查按当前声明形式读取源码，形式变化须同步更新提取规则。共用同一标识的内部实现差异仍由评审判定，新增独立 ABI 分支时同步登记和补充检查。

资源格式的读取/重建、包内链接隔离、平台签名/PE 摘要更新，以及纯 Rust PE `.edata` V8 导出扫描与自定义 Chromium/Gecko 通用二进制识别是这些路线的辅助能力，不按应用重复计数；[委托条件与验证](../validation/qq-cli-dev.md)。Hook 实验、Thunderbird Marionette 测试脚本与一次性演示脚本未成为正式适配方案；以后纳入产品时，需同时登记其真实独立策略及支持条件，不能用 CLI 后端枚举数量掩盖内部新增的适配变体。

| 实现层 | 实际复用粒度 | 当前限制 |
| --- | --- | --- |
| core / application / Web runtime | 通用身份/用例/载荷执行；不识别应用品牌 | 页面与native执行域分别定义能力 |
| CDP | 可接入且支持所需协议能力的页面 | 有调试入口和匹配上下文才可用 |
| Electron Gadget | macOS Electron/libuv/V8桥接及页面API | 依赖可用导出和匹配ABI；当前36通过、45缺符号，不能称所有Electron通用 |
| WKWebView | WebKit执行与macOS AppKit宿主发现 | 平台/宿主条件明确，不能外推其他系统 |
| sendEvent: Hook测试 | 动态发现真实NSApp类/方法的macOS Objective-C分派机制 | 不硬编码AtomApplication或其地址；目前仅有抖音实机证据，未实现为通用产品后端 |
| 主题/功能载荷 | 应用页面语义及DOM选择器 | 由独立web-ui-plugins或使用者持有，不进入注入核心 |

T-029的抖音路径、URL、插件路径及悬挂导航stop处置属于一次性预览协调，不能提升成通用接入规则。Hook只作为此次演示的触发条件；实际JS/CSS入页仍使用原有Gadget→V8/Node→页面桥接，Hook不是该页面注入能力的必要步骤。成功效果不能证明存在新的通用Hook页面后端。详见[原执行证据](../archive/T-029.md#t-029)。

扩展应优先复用协议/宿主方案，再把确需独立代码的版本或应用例外隔离为适配策略。新增一款具有相同接入条件的应用，期望只增加目标配置与兼容性证据；若必须新增代码，应指出具体宿主/API/ABI差异，不在核心加入应用名称分支。

阈值要求的插件化，最低验收是通过独立适配包的安装/注册扩展方案，无需修改core、application或CLI分发分支；按能力/适用条件选择，明确Unsupported和Unknown，不自动降级或重放。当前WebBackend/WebSession与crate隔离已提供接口基础，但CLI仍是静态枚举/工厂，尚未交付这种独立插件装配。具体使用进程协议或动态库需在实施时明确版本与依赖边界；本约束不预定Rust动态ABI，不涉及主题市场或管理平台。

## 公共基础

`core`不定义万能Session，也不决定源代码语言、传输协议、输出格式或操作寿命。BackendId由调用方创建后端实例时分配，在控制进程内唯一；克隆身份表示同一个实例。TargetRef中的key仅由其后端解释。跨实例传入同名key会被拒绝，跨控制进程持久句柄尚未定义。

Capability是执行域命名的操作标识，使用精确匹配，不提供隐式fallback。Error的Display保留CLI可读错误，source保存底层原因；代码应检查kind/phase/certainty，不解析Display字符串。

| 确定性 | 含义 | 调用者边界 |
| --- | --- | --- |
| NotExecuted | 本次目标操作未发送/被执行前检查拒绝 | 不代表历史操作没有副作用 |
| Executed | 目标已处理本次执行尝试，或已有传输进度证据 | 可以是解析/运行异常、部分写入或返回值编码失败；不保证载荷所有语句执行或可撤销 |
| Unknown | 请求可能已执行，结果无法确定 | 不自动重放；保留原始原因与已确认进度 |

复合操作通过 `Certainty::combine` 合并既有进度和当前失败，`Unknown` 优先于 `Executed`，只有完全没有执行证据且确定未执行时保留 `NotExecuted`。已注册预载后，即使撤销注册成功，也保留已处理的证据。

准备阶段的文件错误/输入错误不会升级成目标执行；后端I/O必须结合实际发送边界构造错误，不能从超时字面推定未执行。core的字符串/文件错误便捷转换只用于准备阶段。

core的Result为泛型；JSON、原生字节和写入进度不被强行统一成源码字符串。操作、会话寿命及资源由所属域定义；CLI的短会话不会成为原生域约束。

CDP发送或等待响应后失联、超时或无法解析响应保守记为Unknown；目标明确脚本异常为Executed；收到正常求值响应但无法解码返回值同为Executed。

## Web执行域

- WebTarget具有TargetRef、title/url和`PageContext`（`MainFrame`、`SubFrame`、`GuestView`）。默认`targets`仅返回兼容性顶层页字段（`id`/`title`/`url`），传入`--include-frames`时在`frames`语义下发现嵌套同源iframe、跨源OOPIF与Electron `<webview>`并保留`parent_target`/`frame_id`/`url`等元数据；不包含worker或原生插桩环境。
- WebBackend提供id/targets/`targets_with_frames`/connect；connect只能接受其本实例TargetRef，并返回绑定该目标的WebSession。
- WebSession提供target/capabilities/evaluate_page；页面求值等待Promise、以JSON值返回，脚本异常必须保留。文档初始化预载与生命周期监听拆分为独立ISP扩展端口 `PreloadSession: WebSession`（通过 `as_preload(&mut self) -> Option<&mut dyn PreloadSession>` 显式暴露），不支持预载的后端无需承载空实现。某个JS引擎可执行脚本并不足以声明`web.page.evaluate`。
- application公开targets/`targets_with_frames`/apply/remove/list/eval/execute；后端由调用者注入，不导入具体适配。apply保持manifest v1的目录/大小校验和原有共享程序生成；list读取共享runtime注册表；eval委托给web::evaluate_expression并走同一execute能力与目标门禁；execute核对后端身份、会话目标与页面能力。
- CLI在单次命令边界将显式端口和原target ID转换为内部TargetRef；输出投影回原id/title/url，不暴露实例ID。默认命令仍装配CDP，显式`gecko-bidi`/`electron-gadget`/`webkit`/`webview2`选择对应并列后端（其中`webview2`经`--app`或`--pid`定位Windows x64进程，且当前仅声明`PAGE_EVALUATE`）。全局`--machine`开关向`stdout`投影单行JSON信封（含`ErrorKind`/`Phase`/`Certainty`与`causes`）并按确定性返回退出码`0/2/3/4/5`，同时保留默认模式输出与退出码`0/1/2`。

当前正式支持`MainFrame`与可发现的`SubFrame`/`GuestView`页面上下文执行；不包含service/shared worker或原生插桩环境，且`js.evaluate`等通用脚本能力仍不能替代页面能力。

## 原生执行域

- NativeTarget持有TargetRef、pid及TargetArchitecture；PID是元数据，未来真实后端必须验证进程实例身份。架构包含名称、地址位宽和字节序，不从控制机推断。
- TargetAddress明确表示目标地址（u64），不是宿主指针；位宽合同目前为1..64位，区间检查使用更宽算术避免地址溢出。未来更宽地址需版本化扩展此域，不改变Web或core。
- NativeSession只表达目标和声明能力，由调用方拥有资源寿命。MemoryRead、MemoryWrite为独立端口，可以用trait对象传入受检用例，读后端无需提供假写入方法。
- `read_memory`/`write_memory`为受检入口：核对目标引用、能力及目标地址范围后，调用域端口一次；请求长度与返回长度不等时报告错误，不伪报完整成功。
- MemoryError携带core Error、已确认transferred和读取失败时的read_data。Unknown的transferred只证明该部分已确认，不能用它推断其余字节没有变化。
- 端口实现是受信任的适配代码；直接调用底层read/write不会经过用例校验。未来宿主权限和进程保护的核验仍属于真实后端，不由接口声明替代。

只有`#[cfg(test)]`下的BufferSession使用本地Vec缓冲区。当前native crate及默认CLI内不存在真实进程访问、地址解引用、Frida依赖、unsafe或可对外返回模拟成功的CLI命令。原生脚本、模块加载及持续事件接口以后在native域扩展，不强制转换为页面JS或JSON。

## 平台与宿主

platform-macos::inspect_app返回通用的macOS应用包元数据（支持子可执行上溯、多可执行清单与有界嵌套框架扫描）并支持只读进程/动态库映射/回环监听端口枚举；platform-windows::inspect_layout返回Windows目录/深层子目录布局、PE架构、只读`INTEGRITY`/`ELECTRONASAR`、`exports_msvc_v8`、Import/Delay-Import 表与进程/模块/回环监听端口枚举。hosts::inspect_app基于包结构、目录、PE导入表及通用BMH二进制标记只读识别Electron（含Fuse v1位）、QtWebEngine、NW.js、CEF/JCEF、CustomChromium、Gecko与SystemWebview，评估可用路线并输出结构化`reason_codes`/`suggested_routes`；hosts::discover_running分离主进程与`--type=*`/引擎辅助进程，枚举进程实际回环监听端口并探测活动CDP/BiDi（`web_ready_bidi`）/V8就绪态；hosts::launch_plan/launch_loopback_session分别负责只读规划与受控隔离启动，不自动终止既有用户进程。

## 验收句柄

- application合同：同一Bundle送到不同测试后端时生成程序相同；错误目标/缺页面能力不执行；Unknown与source不丢失且只调用一次。
- 原生合同：无URL目标、只读端口、32/64位地址边界、读写/部分进度及Unknown无重放；只证明架构。
- CDP传输合同：地址限制、响应关联、脚本失败/编码失败、协议错误与发送后失联的确定性。
- 真实Electron fixture：从CLI验证页面发现、实际CSS/HTML/JS效果、更新/清理和宿主规划；不是任意WebKit/原生支持证据。

## Web单次注入与兼容性

Web runtime仍只有[一份JS](../../web/runtime.js)，按bundle id记录拥有节点和清理回调。相同ID先清旧再创建/执行新内容；失败不自动恢复旧版；超时/断线不表示页面没有副作用。此既有辅助行为不扩张成任意JS撤销或应用生命周期管理。

页面刷新或重建后由使用者决定再次注入；应用选择器、重渲染覆盖和业务交互不进入core或后端。载荷是受信任代码，页面权限和样式也不是沙箱。

CLI命令、manifest v1、targets的id/title/url、apply/remove/list返回字段、launch-plan的executable/arguments/note及默认退出码（`0/1/2`）保留。`--machine`作为显式机器模式投影结构化错误与退出码`0/2/3/4/5`；内部实例身份不改变现有成功JSON。

## 演进与验证

2026-11-04已采纳[抖音非CDP阶段性实测](../compatibility/douyin-gadget.md)：独立探针在8.7.0通过Gadget→原V8/Node→Electron页面接口复用共享Web程序。这是实际接入路线证据，尚未成为workspace中的Rust后端；本页模块表的产品实现状态不变，见[D-005](../DECISIONS.md#d-005)。

- 新Web后端实现WebBackend/WebSession并声明页面能力，复用Web载荷与application用例；先证明目标/Promise/返回值/异常合同，再取得真实页面证据。
- 原生后端实现需要的独立端口；原生脚本/模块加载在native域内新增契约。需要进入WebView时新增原生到Web的桥接，实现页面契约，core和CDP无需增加原生方法。
- 新平台提供应用元数据/系统能力，宿主规则独立扩展；当前非macOS的宿主启动规划仍明确拒绝，不伪装支持。
- 测试替身只证明契约；真实支持范围以[验证记录](../validation.md)及[豆包历史证据](../compatibility/doubao.md)为准。

[代码地图](code-map.md)提供模块与测试导航。

T-017在现有WebBackend/WebSession契约下新增Frida通信及Electron Gadget适配；core/native/application职责不变。Frida通信只依赖core，不依赖Web或应用名；Electron Gadget依赖web/core/frida。详细边界见[Frida后端](../frida-backends.md)。

WKWebView适配器仅依赖core/web/frida，与Electron Gadget并列；不将Objective-C/Node假设加入通用core或native契约。[范围与证据](../webkit-backend.md)。

T-019在frida内部区分控制端运行环境、目标device/process身份与连接器；页面ID携带设备/进程作用域，目标路径与进程世代由provider解释。当前只实现Mac本机provider；未知或手机设备不回退本机核验。core/Web公开契约不变，见[控制端/设备边界](device-boundaries.md)。

## CLI与dev装配

Studio、前端和完整workspace已删除。CLI分别装配现有runtime与prepare/dev；application增量流程只依赖Web契约，Bootstrap和preparation是具体实现。异步限连接I/O，core/native不引入Web或准备工具依赖。[流程与迁移](dev-mode.md)。
