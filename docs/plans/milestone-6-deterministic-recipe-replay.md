# 第六个里程碑规划：启动链解耦、双层宿主指纹与确定性配方重放（M-006）

权威状态与验收见 [M-006](../TODO.md#m-006)，长期边界决策见 [D-020](../DECISIONS.md#d-020)、[D-019](../DECISIONS.md#d-019) 与 [D-017](../DECISIONS.md#d-017)。本文件记录“冷发现 vs 暖重放”两层架构目标、双层宿主指纹、两段式配方拆分与三阶段落地边界，不重复维护第二份任务状态。

## 演进目标：从“Agent 单步探索”到“零 LLM 确定性复跑”

- **承接基线**：[M-005](../TODO.md#m-005)（`milestone/windows-census-and-webview2-bridge`）已打通多引擎发现、`preload`、`--backend webview2` 与大规模 Windows 实测；但其底层仍面向“单次 Agent 探索”，存在三处阻碍配置化重放的耦合：
  1. 会话获取双轨分裂且 `launch_loopback_session` 硬绑定重扫 `inspect_app` 与单端口等待；
  2. 目标选择只认瞬态 `PID` / `port` / `target_id`，重启动即失效；
  3. 缺少轻量的双层宿主结构指纹区分“未变化直通”与“小版本无感续期 / 大改 Stale”。

## 核心与外围边界

- **下沉至 Injectra 核心（通用无状态执行原语）**：
  1. `core` 新增 `ErrorKind::RecipeStale` 与 `ErrorKind::AmbiguousTarget`（均 `Certainty::NotExecuted`，`--machine` 退出码 `3`）；
  2. `hosts` 拆分 `ExeDigest` + `HostFingerprint` 双层校验、`DataDirPolicy`（`isolated-sandbox` / `user-profile`）与基于缓存宿主信息获取会话（L1 跳过大体积二进制全扫）；
  3. `web` / `application` 新增声明式 `TargetSelector`（按 URL / Title / `PageContext` 与基数 `ExactOne` / `AllMatching` 匹配），严格 fail-closed；
  4. `hosts` / `application` / `cli` 装配 `HostRecipe`（1 App 1 份）+ `PayloadBinding`（1 App N 份）两段式无状态协议与 `injectra recipe compile|verify|run`。
- **留在核心仓库之外（上层业务与编排）**：
  `App -> HostRecipe` 的本地/云端共享注册表、用户已启用插件集合状态库、后台守护，以及收到 `RecipeStale` 后自动拉起 Agent 重探的自愈循环。
- **反瞬态与防破坏硬约束**：
  配方全部启用 `deny_unknown_fields`，禁止写入 `pid`、`port`、`target_id`；`UserProfile` 模式下绝不注入空 `--user-data-dir`，不自动终止或覆盖用户已登录运行实例。

## 三阶段演进路线

| 顺序 | 任务 | 核心产出 | 阶段验收边界 |
| --- | --- | --- | --- |
| 阶段 1 | [T-101](../TODO.md#t-101) | 启动链解耦与双层宿主结构指纹 | `ErrorKind::RecipeStale`/`AmbiguousTarget`、`ExeDigest` + `HostFingerprint`（L1 跳过 `inspect_app`、L2 小升级无感 `Renewed`、大改 `RecipeStale`）、`DataDirPolicy` 与 `acquire_loopback_from_cached_host` 单测与双端兼容回归通过。 |
| 阶段 2 | [T-102](../TODO.md#t-102) | 声明式目标选择器与歧义阻断 | `TargetSelector` 纯 Rust 线性 glob 与上下文匹配、`select_targets_wait` 契约、`targets` 兼容可选过滤参数与 `ExactOne` 多命中立即报 `AmbiguousTarget` 验收通过。 |
| 阶段 3 | [T-103](../TODO.md#t-103) | 两段式无状态配方协议与端到端验证 | `HostRecipe` v1 + `PayloadBinding` v1 + `injectra recipe compile|verify|run`；macOS 真实 Electron `45.2.1` 完成 L1/L2/Stale、1 次启动并发 3 Binding、以及 `UserProfile` 复跑既有进程与歧义拒收验证（Windows 实机复核单列为剩余范围）。 |
