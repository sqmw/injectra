# M-011 · pre-runtime 通用化分层、Bootstrap 传输硬化与跨引擎零改包 DevTransport

目标：承接 [M-010](../archive/T-149.md#m-010)、[T-152](../archive/T-152.md#t-152) 与 [D-031](../DECISIONS.md#d-031)（基于 5 项核心架构决策 × 双 `Gemini Neon (XHigh)` 独立对抗评估收敛），在不破坏 `19 crate` 依赖边界、`injectra-core` 零依赖、`injectra-preparation` 与 `injectra-hosts` 水平隔离、`crates/preparation/tools <= 3` 外部 npm 依赖及 [D-010](../DECISIONS.md#d-010) `10/32` 策略上限的前提下，完成 pre-runtime 基线安全/契约修补、纯 Rust 宿主无关打包与准备管线分层、无状态 `--backend bootstrap` 统一控制面与 `BootstrapHost` 传输硬化，以及零改包跨引擎 `DevTransport` 泛化与双端实机闭环。

## 架构边界与不变量

- 维持 `19 crate` 分层拓扑、`injectra-core` 零依赖、`injectra-native`（[D-004](../DECISIONS.md#d-004)）纯契约冻结、`references/`（[D-006](../DECISIONS.md#d-006)）独立、`injectra-preparation` 与 `injectra-hosts` 隔离、`crates/preparation/tools <= 3` 锁定 npm 包、`HostRecipe` v1 严格无状态、`"prepare-dev"` 路由名不变、[D-010](../DECISIONS.md#d-010) `10/32` 与核心零应用品牌分支。
- **显式拒绝与延后边界**：拒绝新增 NW.js 磁盘改包准备器、拒绝浏览器侧在线 `page-bootstrap.js` 反连方案、拒绝离线 `static-embed` 静态内嵌构建；[D-030](../DECISIONS.md#d-030) 两项运行态遥测门控（`PayloadBinding.ready_when` 与 WebView2 `P-002`）继续保持 `HOLD`。
- **安全门禁不可降级**：`crates/bootstrap/src/routes.rs` 保持浏览器 `Origin` 拦截并新增回环 `Host` 白名单（在 JSON 解析前经中间件返回 `403`）；`dev --reapply-on-reload` 默认关闭且严格限定同页同 URL 与干净 `Journal`。

## 四阶段拆解

| 阶段 | 任务 | 核心交付 | 独立验收口径 |
| --- | --- | --- | --- |
| Stage 0 | [T-153](../TODO.md#t-153) | Anchor 0 双端基线建档；修复 `application/dev` 哈希漏计 `css_mode`/`mount_mode`、`routes.rs` 回环 `Host` + `Origin` 解析前 `403` 守卫、4 项 `inspect-app` ↔ `prepare` 契约失配（Fuse v1 `only_load_asar`、外层嵌套包装壳 `prepare-dev`、非 UTF-8/NUL 入口及多版本选择）、NTFS `ReadOnly` 属性写入失败（Bug #8）、Windows `esm_asar` 5/5 补齐与 `preparation/tools <= 3` 机检 | 双端 `make check` / `check-workspace.mjs`、`make test-preparation`（macOS 5/5）、`windows-formal-smoke.mjs`（Windows 5/5）与商业 `D:\exe\drawio` 全部转绿 |
| Stage 1 | [T-154](../TODO.md#t-154) | 退役 642 行 `prepare.mjs` 与旧 `prepare.rs`，落地纯 Rust 4 阶段管线（`pipeline`/`workspace`/`packaging/{macos,windows}`/`strategies/electron/{mod,integrity_macos}`）；`platform.py` 去 Electron 化（5-6→2 次调用）；`node_ops.mjs` 惰性加载外部工具；`PreparedArtifact` v1 向后兼容增量字段与数据驱动 `launch.rs`；BMH Fuse v2 补丁与 `profile.dev.package.sha2` 优化 | `clippy --lib -W unreachable_pub` 0 告警、旧 v1 `PreparedArtifact` 单测兼容、macOS `draw.io.app` `prepare_ms` 较 Anchor 0 显著提速（`-50%+`） |
| Stage 2 | [T-155](../TODO.md#t-155) | 独立 OS 线程 `BootstrapHost`、`public_id` 确定性摘要（24 hex）、`401`/`503` + `Connection: close` 瞬时唤醒、`bootstrap.cjs` `agent: false` 与 `flush()` 重入修复、修复 `output::with_ctrl_c_flag` `SIGINT` 悬挂；统一 `--backend bootstrap --artifact`（`targets`/`apply`/`remove`/`list`/`eval`，`preload` 退出码 `3`）、`pending.json` 读写分离围栏、`recipe run --artifact` 与默认关闭的 `dev --reapply-on-reload` | 无状态连发 `targets` 命中同一 `public_id`、`pending.json` 放行观测/阻断写、`recipe run --artifact` 多绑定与 `dev --reapply-on-reload` 实机全绿 |
| Stage 3 | [T-156](../TODO.md#t-156) | `DevTransport`（`BootstrapDevTransport` / `RuntimeDevTransport`）解耦 `injectra dev`，支持零改包跨引擎 `dev`（`cdp` / `gecko-bidi` / `webview2` / `electron-gadget` / `webkit`）、外部缓存 `runtime-dev/<hash>/` 独占锁与 `Journal`、Frida 后端空闲零轮询；修复 Windows `nested_asar` `\\?\` 规范化对称性；完成双端全量与隔离商业实机验收并归档收口 | 双端归档 SHA-256 一致、macOS（Electron CDP + Firefox 160.0 `gecko-bidi` + 商业 `draw.io.app`）与联想 Windows x64（5/5 形式验收 + 商业 `drawio`/`Folo` + 运行态 CDP `dev`）零告警零残留，`make doc-check` 与 `tracking_check.py` 全绿 |

<a id="m11-close"></a>
## 里程碑关闭条件

1. `T-153` 至 `T-156` 均验收关闭，Anchor 0 与收口后双端实测指标及未涵盖/显式拒绝边界如实分列。
2. macOS Apple Silicon 与联想 Windows x64 双端通过全工作区合同、`clippy --workspace --lib -W unreachable_pub`（0 告警）、5/5 Electron 布局准备验收、无状态 `--backend bootstrap` / `recipe run --artifact`、跨引擎零改包 `dev` 与商业样本隔离复测（零残留）。
3. 架构文档、代码地图、`dev.md`、[D-031](../DECISIONS.md#d-031)、[验证报告](../validation/m11-pre-runtime/README.md) 与归档同步完成，保持 `19 crate`、`injectra-core` 零依赖、`crates/preparation/tools <= 3` 包与 [D-010](../DECISIONS.md#d-010) `10/32`。

相关：[任务入口](../TODO.md#m-011) · [D-031](../DECISIONS.md#d-031) · [双端验证报告](../validation/m11-pre-runtime/README.md) · [dev 模式边界](../architecture/dev-mode.md) · [架构边界](../architecture/boundaries.md)。
