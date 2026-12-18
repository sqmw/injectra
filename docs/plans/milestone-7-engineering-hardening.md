# 第七个里程碑规划：核心工程加固、全工作区 CI 门禁与模块解耦（M-007）

权威状态与验收见 [M-007](../TODO.md#m-007)，长期边界决策见 [D-021](../DECISIONS.md#d-021)、[D-020](../DECISIONS.md#d-020) 与 [D-010](../DECISIONS.md#d-010)。本文件承接 2026-12-18 全仓综合架构审查中识别出的 P2/P3 工程治理项，规划在不扩张产品业务边界、不改变 `16 crate` 顶层拓扑的前提下完成文档对齐、Windows CI 门禁补盲、策略阈值机检、Frida/WebView2 生命周期减重与大模块内聚拆分。

## 背景与治理原则

1. **只做底座工程健康度加固，不混入上层业务功能**：`M-006` 收口后，核心注入协议、多引擎后端与无状态配方重放原语已经齐备；`M-007` 专注于消除演进过程中积累的公开文档滞后、跨平台 CI 编译盲区、重复附着开销与单文件体量膨胀。
2. **严守 `16 crate` 架构契约与对外兼容性**：所有内部文件拆分、缓存清理和附着合并均保持 CLI 参数、`--machine` JSON 信封、`manifest v1`、`HostRecipe` v1 / `PayloadBinding` v1 以及 `scripts/check-architecture.mjs` 的 crate 依赖方向 100% 向后兼容。
3. **以自动化门禁替代散文约定**：能由脚本在 `make check` 或 CI 中确定性拦截的约束（Windows 专有 crate 编译与 lint、`D-010` 32 方案计数上限），不再仅靠人工记忆或散文描述维护。

## 三阶段演进路线

| 顺序 | 任务 | 核心产出 | 阶段验收边界 |
| --- | --- | --- | --- |
| 阶段 1 | [T-106](../TODO.md#t-106) | 公开入口文档对齐、Windows 全工作区 CI 门禁与 `D-010` 策略清单机检 | 中英文 `README` 与 `docs/README.md` 完整对齐 `M-005`/`M-006` 正式能力与边界；`.github/workflows/ci.yml` Windows 作业覆盖全 16 crate 编译/Clippy/单测与 `tests/windows/*.test.mjs`；`check-architecture.mjs` 落地 `D-010` 独立适配策略登记表与 `<= 32` 断言。 |
| 阶段 2 | [T-107](../TODO.md#t-107) | `crates/webview2` 单次会话附着合并与 Frida 请求缓存有界治理 | 消除 `Webview2Backend::connect` 冗余全堆重扫，将单次 `apply` 的 Frida 附着次数从 3 次收敛至最多 2 次（`recipe run` 同会话多 Binding 复用目标快照）；`frida/requests` 成功目录即时回收、失败诊断目录有界修剪。 |
| 阶段 3 | [T-108](../TODO.md#t-108) | 核心高体量模块（`hosts` / `gecko-bidi`）按单一职责内聚拆分 | `crates/hosts/src/{inspect.rs,discover.rs}` 与 `crates/gecko-bidi/src/lib.rs` 拆分为职责单一的内部子模块（单文件体量显著下降且逻辑边界清晰），对外公开 API、16 crate 依赖图与双端全量测试零退化。 |

---

## 各阶段详细实施方案与验收句柄

### 阶段 1（T-106）：公开文档同步、Windows CI 全量覆盖与 `D-010` 机检

1. **顶层公开文档同步**：
   - **目标文件**：`README.md`、`README.zh-CN.md`、`docs/README.md`。
   - **具体修改**：
     - 在架构图、能力矩阵与快速开始中补入 Windows 免重启 `--backend webview2 (--app|--pid)`、运行态阶段等待 `session wait`、显式会话级跨导航预载 `preload`（并精确区分“用户显式持有的有界会话级 `preload`”与“不在产品范围内的常驻后台守护自动重注入”），以及 `M-006` 的声明式过滤与无状态配方重放 `recipe compile|verify|run`；
     - 保持客观可核验口径，不合并不同历史批次计数，不添加成熟度自评或状态徽章。
2. **GitHub Actions Windows 门禁补盲与工具链对齐**：
   - **目标文件**：`.github/workflows/ci.yml`、`mise.toml`（按需核对）。
   - **具体修改**：
     - 将 `windows-contracts` 从仅跑 5 个可移植 crate 升级为：安装 `rustfmt` + `clippy` 与 Node `24.6.0`，在 Windows runner 上执行 `cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`node scripts/check-architecture.mjs`、`node --test tests/runtime.test.mjs tests/webkit/host-contract.test.mjs tests/gecko/parsed-html.test.mjs tests/windows/*.test.mjs` 以及 `python -B -m unittest tests.frida.test_webview2_route`；
     - 核对声明工具链版本与实机 MSVC `rustc` lint 规则，消除跨版本 `clippy -D warnings` 漂移。
3. **`D-010` 适配策略清单机检化**：
   - **目标文件**：`scripts/check-architecture.mjs`、`docs/architecture/boundaries.md`。
   - **具体修改**：按 [D-010](../DECISIONS.md#d-010) 方案计数口径（按具有独立代码路径的接入/执行机制与宿主 ABI 变体计数，而非按软件名或文件数），在 `scripts/check-architecture.mjs` 中显式维护结构化 `adaptationStrategies` 清单（关联对应实现模块路径并校验证明文件存在），强制断言总数 `<= 32` 且输出当前计数（如 `Strategies OK: 10/32 registered under D-010 threshold`）。
- **成对验收句柄**：
  - **做对了**：`make check` 同时输出 `16 crate roles` 与 `D-010` 策略计数断言；`ci.yml` 语法与本地全工作区命令一致；中英文 `README` 所有链接通过 `make doc-check`。
  - **典型失败**：在 `README` 中把历史 Windows 普查与新增 `M-005` 普查拼成单一百分比，或把同一个协议后端按目标软件名称重复拆算进 `D-010` 计数。

### 阶段 2（T-107）：`crates/webview2` 附着收敛与 Frida 临时请求目录治理

1. **`Webview2Backend` 减少冗余 Frida 附着与全堆扫描**：
   - **目标文件**：`crates/webview2/src/lib.rs`、`crates/webview2/helper/webview2_route.py`、`tests/frida/test_webview2_route.py`。
   - **具体修改**：
     - 在 `Webview2Backend` 内部用 `RefCell<Option<Vec<WebTarget>>>`（或轻量已发现缓存）承接同实例刚执行过的 `targets()` 结果：`connect(target)` 若已在当次 `Webview2Backend` 实例缓存中命中 `target` 则直接构造 `Webview2Session`（避免 `recipe run` / `apply` 在 `targets()` 后立刻在 `connect()` 触发第二次无意义的全堆扫描）；若未缓存（如单步 CLI `injectra apply --backend webview2 --target <ID>` 未先调 `targets()`），则延迟至 `evaluate_page` 的单次 `webview2_route.py` 调用中一次性完成“进程世代核验 + `core_ptr`/URL 匹配（不匹配仍返回 `TargetNotFound` / `NotExecuted`）+ UI 线程 `ExecuteScript`”；
     - 确保错误语义不变：目标不存在仍在执行前以 `TargetNotFound` + `Certainty::NotExecuted`（退出码 `3`）精确返回。
2. **Frida 请求工作目录有界清理**：
   - **目标文件**：`crates/frida/src/controller.rs`。
   - **具体修改**：
     - 当 `invoke_with` 正常收到并成功解码辅助进程 JSON 响应（包括业务层结构化错误信封已提取完毕且非超时未决状态）时，自动删除当次 `frida/requests/<pid>-<nanos>/` 临时目录；
     - 当发生 `Timeout`（原生回调可能仍在运行，如注释所述不得强杀且需留存 `diagnostic.log` 排障）或 `Protocol`/`Io` 解码崩溃时，保留该目录并在创建新请求时顺带按最近数量上限（如保留最新 32 个失败现场或超 24 小时过期目录）做惰性清理。
- **成对验收句柄**：
  - **做对了**：单步 `injectra apply --backend webview2` 仅启动 1 次 Python/Frida 会话即可完成目标核验与执行（失配目标仍返回 `TargetNotFound`/`NotExecuted`），`recipe run --route webview2` 挂载 $N$ 个 Binding 仅做 $1 + N$ 次附着而非 $1 + 2N$ 次；连续运行 `make test-frida` 与常规调用后 `frida/requests/` 零成功垃圾残留。
  - **典型失败**：删除仍在超时运行中的请求目录导致辅助进程写文件报二次 I/O 错误，或跳过 `evaluate` 前的目标 ID 校验导致在错误视图上执行脚本并返回 `Executed`。

### 阶段 3（T-108）：高体量核心模块按单一职责拆分

1. **`crates/hosts`（`3,728` 行）内部子模块解耦**：
   - **目标文件**：`crates/hosts/src/inspect.rs`（`1,322` 行）与 `crates/hosts/src/discover.rs`（`1,167` 行）。
   - **拆分结构**：
     - `inspect/`：`markers.rs`（BMH 流式字节特征扫描）、`routes.rs`（各宿主 `RouteAssessment` 与 `LaunchPlan` 构造）、`macos.rs`（`.app` Bundle 分类）、`windows.rs`（目录与 PE 宿主分类）、`mod.rs`（对外 `InspectionReport` 与 `inspect_app` 入口）；
     - `discover/`：`process.rs`（跨平台进程枚举、主/辅进程判定与模块加载态探测）、`loopback.rs`（回环端口分配、日志端口解析、进程拉起与缓存会话获取）、`v8.rs`（Windows V8 目标解析）、`mod.rs`（对外公开符号重导出）。
2. **`crates/gecko-bidi`（`1,259` 行）内部子模块解耦**：
   - **目标文件**：`crates/gecko-bidi/src/lib.rs`。
   - **拆分结构**：
     - `connection.rs`（WebSocket 握手、JSON-RPC 请求关联、`open_with_timeout` 与 `Drop` `session.end` 兜底）；
     - `frames.rs`（`browsingContext.getTree` 递归解析、`gecko-tab:` 稳定映射与 `SubFrame` 上下文构造）；
     - `preload.rs`（`script.addPreloadScript`、事件订阅与 `PolicyBlocked` 系统页访问错误映射）；
     - `lib.rs`（`GeckoBidiBackend` / `GeckoBidiSession` 顶层契约装配与单测入口）。
3. **文档地图同步**：同步更新 [代码地图](../architecture/code-map.md) 指向拆分后的子模块路径。
- **成对验收句柄**：
  - **做对了**：`crates/hosts` 与 `crates/gecko-bidi` 的所有原有公开导出符号、CLI 行为、`16 crate` 依赖边及全部单测/实机 smoke 100% 保持不变，且拆分后各子模块职责单一、均控制在易读体量（单文件建议 `< 600` 行）。
  - **典型失败**：为拆分文件而新建多余 workspace crate 破坏 `16 crate` 边界，或在移动代码时顺手更改公开错误分类/JSON 字段名。

## 明确非目标（Out of Scope）

- 不将 `docs/TODO.md` 中的 `tracking-task` 块移出主文件（全局 `tracking_check.py` 要求所有 Task 权威状态块驻留于 `docs/TODO.md`，执行过程长文已按规范归档于 `docs/archive/`）。
- 不在本里程碑内提前实现第 33 个方案之后的动态外部插件适配器协议（仅在 `T-106` 落地 `<= 32` 自动计数门禁）。
- 不引入云端配方仓库、用户插件启停数据库或后台常驻自启守护进程。
