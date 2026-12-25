# M-010 · 核心通用能力硬化、传输减重与双端自有夹具实测闭环

目标：承接 [M-009](../archive/T-144.md#m-009) 与 [D-030](../DECISIONS.md#d-030)（基于 5 项核心决策 × 双 `Gemini Neon (XHigh)` 独立审查收敛），聚焦真正影响通用注入核心确定性与效率的结构性短板，在不破坏既有 `19 crate` 依赖边界、`injectra-core` 零依赖、[D-010](../DECISIONS.md#d-010) `10/32` 与 `T-107` 零管道悬挂契约的前提下，依次完成跨引擎能力与语义对齐、单次运行内零回归传输减重、`web/runtime.js` 抗策略与 XHTML/Shadow 加固，以及 macOS Apple Silicon + 联想 Windows x64（含 WebView2 33% 附着降幅与自有 WPF/WinUI 3 验真）双端实机闭环。

## 架构边界与不变量

- 维持 `19 crate` 分层拓扑、`injectra-core` 零依赖、`injectra-native`（[D-004](../DECISIONS.md#d-004)）纯契约冻结、`references/`（[D-006](../DECISIONS.md#d-006)）独立、[D-010](../DECISIONS.md#d-010) `10/32` 策略计数不变与核心零应用品牌分支。
- **严格隔离未授权商业应用与条件门控能力**：本里程碑代码与实机闭环仅使用自有夹具、可控 Firefox `160.0` 及官方受控工具，不擅自启动用户商业软件；`PayloadBinding.ready_when`（封闭 W3C 就绪门禁）与 WebView2 隔离探针 `P-002`（`ICoreWebView2::CallDevToolsProtocolMethod`）保持显式条件门控，待后续获准商业遥测批次触发后再立项。
- **零 T-107 / D-022 回归**：拒绝常驻 stdio 管道型 Frida Worker，拒绝将 `prepare`/`attach-v8` 混入无状态 `HostRecipe`，拒绝在 `web/runtime.js` 偷取宿主 CSP `[nonce]` 或内置 `MutationObserver` 守护。

## 四阶段拆解

| 阶段 | 任务 | 核心交付 | 独立验收口径 |
| --- | --- | --- | --- |
| Stage 1 | [T-146](../TODO.md#t-146) | `WebBackend::discovery_capabilities()`（`WEB_TARGETS_FRAMES`/`WEB_TARGETS_GUEST_VIEW` 快速 `Unsupported`）、CDP/BiDi/WebView2 求值 `undefined -> null` 归一、Gecko BiDi 懒加载/预过滤/紧超时/上限 8/fail-open 真实 `document.title`、固化 macOS Hardened Runtime `WKWebView`/`Tauri` OS 安全墙边界 | 新增跨引擎能力与 BiDi 懒标题单测全绿 + `make check` / `clippy --lib -W unreachable_pub` 0 告警 |
| Stage 2 | [T-147](../TODO.md#t-147) | `GeckoBidiBackend` 内部 `Mutex<Option<BidiConnection>>` 单次运行连接复用（遇错即 poison/drop，绝不回收 `PreloadSession`）；`PageRpc::validates_target_on_eval()` 消除 `RpcWebBackend::connect()` 冗余 Frida 附着（直降 33%）；核对 `cli/recipe.rs` 无 `clap` 接缝 | BiDi 连接复用（1 次 `session.new`/`session.end`）与 `RpcWebBackend` 零冗余 `fetch_targets` 单测全绿 + `make check` / `make test-frida` 全绿 |
| Stage 3 | [T-148](../TODO.md#t-148) | `web/runtime.js` 静默 CSP `style-src` 检测（`!style.sheet` → `PolicyBlocked`）、显式 opt-in `css_mode`（`adoptedStyleSheets`）、显式 opt-in `mount_mode: "shadow"`、XHTML/XML 命名空间与属性安全挂载、`crates/web/src/dom.rs` 拒绝 `iframe[srcdoc]` TrustedHTML 沉槽 | `tests/runtime.test.mjs`、`crates/web` 单测与真实 Electron 严格 `style-src 'none'` / Shadow / XHTML 实机验证全绿 |
| Stage 4 | [T-149](../TODO.md#t-149) | 双端多引擎全量实机闭环（macOS：全量门禁、Electron 45.2.1、Firefox 160.0 真实标题 + 单连接 BiDi 复用；联想 Windows x64：全工作区合同、Electron、Win32+WinForms WebView2 33% 附着降幅对照及自有 WPF/WinUI 3 验真）与文档同步收口 | 双端归档 SHA-256 一致、全量检查与实机回归全绿、`make doc-check` 与 `tracking_check.py --root .` 零告警 |

<a id="m10-close"></a>
## 里程碑关闭条件

1. `T-146` 至 `T-149` 均验收关闭，双端实测结果与延后/门控边界如实分列。
2. `make check`、`clippy --workspace --lib --offline -- -D warnings -W unreachable_pub`、`make check-workspace`、`make test-electron`、`make test-recipe`、`make test-preparation`、`make test-gecko`、`make test-frida` 及联想 Windows x64 隔离验证全绿。
3. 架构文档、代码地图、双语 README 与 [D-030](../DECISIONS.md#d-030) 同步完成，保持 `19 crate`、`injectra-core` 零依赖与 D-010 `10/32`。

相关：[任务入口](../TODO.md#m-010) · [D-030](../DECISIONS.md#d-030) · [多架构宿主机制](../architecture/host-mechanisms.md) · [架构边界](../architecture/boundaries.md)。
