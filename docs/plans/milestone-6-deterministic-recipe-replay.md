# 第六个里程碑规划：启动链解耦、双层宿主指纹与确定性配方重放（M-006）

权威状态与验收见 [M-006](../TODO.md#m-006)，长期边界决策见 [D-020](../DECISIONS.md#d-020)、[D-021](../DECISIONS.md#d-021)、[D-019](../DECISIONS.md#d-019) 与 [D-017](../DECISIONS.md#d-017)。本文件记录“冷发现 vs 暖重放”两层架构目标、双层宿主指纹、两段式配方拆分以及含综合审查 P1 收口补强在内的四阶段落地边界，不重复维护第二份任务状态。

## 演进目标：从“Agent 单步探索”到“零 LLM 确定性复跑”

- **承接基线**：[M-005](../TODO.md#m-005)（`milestone/windows-census-and-webview2-bridge`）已打通多引擎发现、`preload`、`--backend webview2` 与大规模 Windows 实测；但其底层仍面向“单次 Agent 探索”，存在三处阻碍配置化重放的耦合：
  1. 会话获取双轨分裂且 `launch_loopback_session` 硬绑定重扫 `inspect_app` 与单端口等待；
  2. 目标选择只认瞬态 `PID` / `port` / `target_id`，重启动即失效；
  3. 缺少轻量的双层宿主结构指纹区分“未变化直通”与“小版本无感续期 / 大改 Stale”。

## 核心与外围边界

- **下沉至 Injectra 核心（通用无状态执行原语）**：
  1. `core` 新增 `ErrorKind::RecipeStale` 与 `ErrorKind::AmbiguousTarget`（均 `Certainty::NotExecuted`，`--machine` 退出码 `3`）；
  2. `hosts` 拆分 `ExeDigest`（含附属包轻量哨兵 `CompanionSentinel`）+ `HostFingerprint` 双层校验、`DataDirPolicy`（`isolated-sandbox` / `user-profile`）与基于缓存宿主信息获取会话（L1 跳过大体积二进制全扫）；
  3. `web` / `application` 新增声明式 `TargetSelector`（按 URL / Title / `PageContext` 与基数 `ExactOne` / `AllMatching` 匹配），严格 fail-closed；
  4. `hosts` / `application` / `cli` 装配 `HostRecipe`（1 App 1 份）+ `PayloadBinding`（1 App N 份）两段式无状态协议与 `injectra recipe compile|verify|run`，并在复合命令中强制聚合确定性单调升级与首步失败临时沙盒进程回收。
- **留在核心仓库之外（上层业务与编排）**：
  `App -> HostRecipe` 的本地/云端共享注册表、用户已启用插件集合状态库、后台守护，以及收到 `RecipeStale` 后自动拉起 Agent 重探的自愈循环。
- **反瞬态与防破坏硬约束**：
  配方全部启用 `deny_unknown_fields`，禁止写入 `pid`、`port`、`target_id`；`UserProfile` 模式下绝不注入空 `--user-data-dir`，不自动终止或覆盖用户已登录运行实例。

## 四阶段演进路线

| 顺序 | 任务 | 核心产出 | 阶段验收边界 |
| --- | --- | --- | --- |
| 阶段 1 | [T-101](../TODO.md#t-101) | 启动链解耦与双层宿主结构指纹 | `ErrorKind::RecipeStale`/`AmbiguousTarget`、`ExeDigest` + `HostFingerprint`（L1 跳过 `inspect_app`、L2 小升级无感 `Renewed`、大改 `RecipeStale`）、`DataDirPolicy` 与 `acquire_loopback_from_cached_host` 单测与双端兼容回归通过。 |
| 阶段 2 | [T-102](../TODO.md#t-102) | 声明式目标选择器与歧义阻断 | `TargetSelector` 纯 Rust 线性 glob 与上下文匹配、`select_targets_wait` 契约、`targets` 兼容可选过滤参数与 `ExactOne` 多命中立即报 `AmbiguousTarget` 验收通过。 |
| 阶段 3 | [T-103](../TODO.md#t-103) | 两段式无状态配方协议与 macOS 端到端验证 | `HostRecipe` v1 + `PayloadBinding` v1 + `injectra recipe compile|verify|run`；macOS 真实 Electron `45.2.1` 完成 L1/L2/Stale、1 次启动并发 3 Binding、以及 `UserProfile` 复跑既有进程与歧义拒收验证。 |
| 阶段 4 | [T-105](../TODO.md#t-105) | L1 附属包联合哨兵、复合命令聚合确定性与 Windows 实机闭环 | 修复薄启动器热更附属包 L1 假命中、`recipe run` 多 Binding 部分失败聚合 `Certainty` 单调升级及首步未执行时受控沙盒进程自动回收；完成联想 Windows（`webview2` + `cdp`）`recipe` 实机端到端复核并正式收口 `M-006`。 |

## 阶段 4（T-105）审查补强详细设计方案

针对 2026-12-18 全仓综合审查暴露的两项 P1 机器契约缺口与 Windows 实机尾项，按以下精确规格在 `T-105` 落地：

### 1. L1 附属包联合哨兵（`CompanionSentinel`）防薄启动器假命中

- **问题根因**：Electron 与版本化子目录 Chromium（如 `Application/chrome.exe` 加载 `Application/<ver>/chrome.dll`）的外层主可执行文件常为静态薄启动器（Launcher Stub）。当应用热更新仅替换 `resources/app.asar`（例如入口由 `main.js` 切为 `.jsc` 字节码）或新增版本子目录 DLL 时，仅校验外层 EXE 的 `ExeDigest` 会误报 `FastHit` 并跳过 L2 结构检查。
- **目标模块**：`crates/hosts/src/fingerprint.rs`、`crates/hosts/src/inspect.rs`、`crates/hosts/src/recipe.rs`。
- **方案规格**：
  1. 在 `ExeDigest`（或同级可选字段 `companions: Vec<CompanionSentinel>`，向后兼容已有 JSON）记录不读取大文件正文的纯 `stat` 轻量哨兵（相对应用根路径 `rel_path`、实体类别 `file|dir`、`size_bytes`、`modified_unix_secs`）：
     - Electron 宿主：采集 `resources/app.asar`（若存在）及 `resources/app/package.json`（若存在）；
     - macOS `.app` 宿主：采集核心 Framework 主二进制（如 `Electron Framework` / `Chromium Embedded Framework` / `nwjs Framework` / `XUL`）的 `size_bytes + modified_unix_secs`；
     - Windows 目录宿主：采集 `inspect_layout` 选定的 `component_dir`（如版本子目录相对名）及关键引擎 DLL（`libcef.dll` / `nw.dll` / `xul.dll` / `WebView2Loader.dll` / 最大 `*.dll`）的 `size_bytes + modified_unix_secs`。
  2. **L1 判定规则**：仅当外层 EXE 的 `size_bytes + sha256` 一致 **且** 全部已记录 `CompanionSentinel` 的路径存在性、`size_bytes` 与 `modified_unix_secs` 均未变化（且未新出现原先不存在的 `app.asar`）时才返回 `FastHit`；任一哨兵不匹配立即无感转入 L2 `inspect_app`：
     - 若内部结构未变（如仅业务 JS 热更）：L2 返回 `Renewed` 并刷新哨兵快照；
     - 若内部结构跳变（如 `main.js` 变为 `main.jsc`）：L2 精准拦截并返回 `ErrorKind::RecipeStale`（`Certainty::NotExecuted`，退出码 `3`）。
- **成对验收句柄**：
  - **做对了**：保持 `Sample.exe` 字节完全不变、仅将 `resources/app/package.json` 入口改为 `main.jsc` 时，`verify_host_fingerprint` 不再返回 `FastHit`，而是进入 L2 并返回 `RecipeStale`；若仅修改 `main.js` 业务文本而保持 `commonjs` 入口，返回 `Renewed` 且耗时仍为单次常规诊断级别。
  - **典型失败**：在 L1 对百兆 `Electron Framework` 或 `app.asar` 全量计算 SHA-256 导致日常快路径退化为高 I/O 慢路径，或遗漏“原先为目录布局、热更后新增 `app.asar`”的哨兵存在性翻转。

### 2. `recipe run` 复合执行聚合确定性（Aggregate `Certainty`）与临时进程回收

- **问题根因**：`recipe run` 是“获取会话（可能新拉起宿主）+ 顺序投递 $N$ 份 `PayloadBinding`”的复合事务。当前实现若在第 1 份 Binding 已 `Executed` 后、第 2 份 Binding 因选页超时报 `TargetNotFound`（局部 `NotExecuted`），顶层 `--machine` 会原样返回 `NotExecuted`（退出码 `3`），误导自动化调用方按无副作用契约整条重放；若新拉起了隔离沙盒进程而在第 1 份 Binding 执行前即选页失败，还会遗留未回传 PID 的孤儿进程。
- **目标模块**：`crates/cli/src/recipe.rs`、`crates/hosts/src/discover.rs`、`scripts/recipe-smoke.mjs`。
- **方案规格**：
  1. **确定性单调格（Monotonic Lattice）**：定义复合水位 `NotExecuted < Executed < Unknown`。每完成一份 `PayloadBinding`，水位至少提升至 `Executed`；若当前失败 Binding 自身返回 `Executed` 或 `Unknown`，先与历史水位取上确界（$\max$）：
     - 若失败时历史水位已 $\ge \text{Executed}$，而当前失败步骤自身为 `NotExecuted`（如第 2 个 Binding `TargetNotFound` 或 `AmbiguousTarget`），顶层返回错误保持原 `ErrorKind`，但 `Certainty` 单调提升为历史水位（`Executed` 退出码 `4`，或 `Unknown` 退出码 `5`），并在错误消息与 `causes` 中显式写明 `completed_bindings=<K>/<N>` 及会话标识（`pid`/`port`），禁止伪装成零副作用 `NotExecuted`；
  2. **零副作用阶段受控沙盒自动回收**：当 `session_desc.spawned_new_process == true` 且失败发生时历史水位仍为 `NotExecuted`（即第 1 份 Binding 尚未向任何页面提交执行）时，执行器在返回 `NotExecuted`（退出码 `3`）前自动终止并回收本次新拉起的 `child_pid`（**仅限本次 `spawned_new_process == true` 的自有子进程；`UserProfile` 附着既有用户进程绝不触碰**）。
- **成对验收句柄**：
  - **做对了**：（a）新拉起隔离沙盒进程但首份 Binding 选择器超时，退出码为 `3`（`NotExecuted`）且被拉起的沙盒 PID 已干净退出无残留；（b）第 1 份 Binding `applied` 成功、第 2 份 Binding `TargetNotFound` 时，`--machine` 返回 `kind: "TargetNotFound"`, `certainty: "Executed"`, 退出码 `4`，且错误消息包含已完成 `1/2` 的上下文。
  - **典型失败**：在部分失败时试图逆向撤销第 1 份 Binding 已执行的任意页面 JS（违背核心不承诺任意脚本回滚边界），或误杀 `spawned_new_process == false` 的用户既有运行进程。

### 3. 联想 Windows（`DESKTOP-F4B6E6C`）双路线实机闭环与 `M-006` 收口

- 在不触碰联想 Windows 17 个基础设施与既有用户进程的前提下，执行受控 `verify_m6_win.mjs`：
  1. 针对无调试口运行态 WebView2 宿主（受控 `pot.exe` / `hoppscotch-desktop.exe`）：执行 `recipe compile --route webview2` → `recipe verify`（L1 `fast-hit`）→ `recipe run` 单次附着挂载 Binding → `list`/`remove` 清理与宿主存活确认；
  2. 针对 Windows Chromium/Electron 受控隔离沙盒：验证 `recipe compile --route cdp --data-mode isolated-sandbox`、L1 附属哨兵变更触发 L2、多 Binding 部分失败退出码 `4` 与首步失败零孤儿进程回收；
  3. 双端全量检查通过后，新建 `docs/archive/T-103.md` 与 `docs/archive/T-105.md`，将 `T-103`、`T-105` 与 `M-006` 更新为 `done`。
