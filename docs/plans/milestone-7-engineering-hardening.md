# 第七个里程碑规划：核心工程加固、全工作区 CI 门禁与模块解耦（M-007）

[里程碑状态与验收](../TODO.md#m-007) · [前置里程碑 M-006](milestone-6-deterministic-recipe-replay.md) · [决策 D-022](../DECISIONS.md#d-022) · [评审 T-109](../archive/T-109.md#t-109)

## 范围与顺序

[收口归档](../archive/T-107.md#m-007)汇总两项必做任务的验收结果。保持 16 crate 的职责和依赖方向、公开 API、CLI 参数、`--machine` 信封及 M-006 交付的配方兼容边界。公开说明只引用已验证能力。云端配方库、插件状态库、后台守护和逐应用业务逻辑留在范围外。

| 优先级与归属 | 需要交付 | 可按条件取舍 |
| --- | --- | --- |
| 阶段 1 · [T-106@v2](../TODO.md#t-106) · P1 | 公开入口、干净 Windows 全工作区检查、D-010 正式策略核对 | 保持手动触发，不提前建设动态插件装配 |
| 阶段 2 · [T-107@v2](../TODO.md#t-107) · P2 | 请求目录治理、动态选页与身份回归、性能测量结论 | 仅在有重复开销证据且能保持目标正确性时优化 |
| 独立候选 · [T-108@v2](../TODO.md#t-108) · P3 | 不计入 M-007 成员或关闭条件 | `hosts` 和 `gecko-bidi` 分别按实际维护问题触发 |

### 覆盖取舍

新增应用先尝试复用已有机制与配置。跨应用重复出现的宿主、协议或生命周期问题优先进入通用层。仅涉及单款应用的业务页面或登录流程，记录限制并留在载荷或外围处理。

若要量化覆盖，先固定常用场景清单，按平台、宿主、路线、目标状态分别记录完整成功、正确拒绝、执行失败、结果未知与未验证，同时标明是否需要专用代码。历史批次分列，正确拒绝不计入完整成功，不设全应用覆盖门槛。

<a id="t-106"></a>
## T-106@v2 · 公开入口文档对齐、Windows 全工作区 CI 门禁与 D-010 策略清单机检

实跑结果见[阶段 1 双端验收](../archive/T-106.md#t-106)，检查入口见[开发说明](../dev.md#workspace-contracts)。

### 1. 公开入口对齐

[英文 README](../../README.md)、[中文 README](../../README.zh-CN.md) 与 [文档导航](../README.md) 对齐 Windows WebView2 的支持条件、`session wait`、显式会话级 `preload`、目标过滤及配方编译、校验和重放。标明平台与证据边界，区分显式预载与常驻自动重注入。验收时逐项核对 CLI 帮助、示例、支持条件及验证链接，运行 `make doc-check`。将规划写成已交付、合并历史普查比例或仅更新一种语言均不通过。

### 2. 干净 Windows 环境的全工作区检查

[Windows 作业](../../.github/workflows/ci.yml)沿用 [T-092](../TODO.md#t-092) 的 `workflow_dispatch`。以 [mise.toml](../../mise.toml) 为工具链版本来源，准备 Rust、rustfmt、Clippy、Node 和测试所需 Python。使用仓库外的独立构建与测试目录，从无预装项目依赖的 Windows 环境开始。

| 依赖 | 准备条件 | 缺失时的可观察结果 |
| --- | --- | --- |
| Web 测试工具 | [准备入口](../../scripts/setup-tests.mjs)按 [Web 锁文件](../../tests/package-lock.json) 在 `INJECTRA_CACHE_DIR` 下的 `test-tools` 安装。合同测试可跳过 Electron 二进制下载 | 缺 `jsdom` 时运行时和 Gecko HTML 两组测试无法加载 |
| Windows 测试工具 | 将 `crates/preparation/tools`（原 `tests/windows/tools` 已随 T-139 合并）的清单和[锁文件](../../crates/preparation/tools/package-lock.json)用于独立的 `npm ci`，`INJECTRA_WIN_TEST_TOOLS` 指向该工具目录 | 缺 `resedit` 时 [PE 测试](../../tests/windows/pe-integrity.test.mjs)无法加载。仅准备 Web 依赖不能覆盖此项 |

按同一提交记录工具版本、锁文件、实际测试集合和退出结果。Windows 检查至少覆盖以下内容。

- `cargo build --workspace --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings` 和 `cargo test --workspace --locked`，覆盖全部 16 个 crate。
- `node scripts/check-architecture.mjs`，核对依赖方向和策略登记。
- Node 测试覆盖 `tests/runtime.test.mjs`、`tests/webkit/host-contract.test.mjs`、`tests/gecko/parsed-html.test.mjs` 和 `tests/windows/*.test.mjs`。核对实际发现的文件，不能以空匹配或少跑文件通过。
- `python -B -m unittest tests.frida.test_webview2_route`，只跑受控合同，不依赖真实应用。

验收要求在干净 Windows 环境完整跑通上述集合，作业定义与实跑命令一致。用独立空目录模拟缺少任一组依赖时，相关测试应显式失败。云端作业与本地等价检查分列，未触发的工作流不能记为已通过。[本机 26 项 Node 结果](../archive/T-109.md#t-109)仅用于说明依赖缺口，不作为 Windows 实测或固定用例数。

### 3. 策略清单可发现漏登

沿用 [D-010](../DECISIONS.md#d-010) 的独立接入、执行机制和 ABI 变体口径。[当前登记](../architecture/boundaries.md#d010-register)包含原有九项与 [D-019](../DECISIONS.md#d-019) 的 WebView2。由[架构检查](../../scripts/check-architecture.mjs)验证唯一标识、实现路径、数量上限，并从正式接入路线和准备入口反查登记。独立 ABI 变体由变更评审补充核对。

| 正例 | 反例 |
| --- | --- |
| `make check` 输出 16 个 crate 角色和已登记策略数。相同机制新增应用、配置或实例，计数不变 | 漏登已知正式路线或准备入口，即使总数低于 32 也要失败。重复标识、路径失效或第 33 项直接进入现有静态装配均应失败 |

第 33 个正式独立方案引入前才触发既定插件化要求。清单与[架构边界](../architecture/boundaries.md)同步更新，避免从应用名、文件数或后端枚举数推断策略总量。

<a id="t-107"></a>
## T-107@v2 · Frida 请求目录有界治理与 WebView2 按需性能优化

阶段 2 的基线、标准流隔离对照、最终复测和未实施项见[计时与验证](../validation/m7-webview2-latency.md)。

### 1. 必做的请求目录治理

[请求控制器](../../crates/frida/src/controller.rs)按请求是否确已结束区分处置。保留原错误和执行确定性，单独报告清理故障。

| 请求状态 | 验收条件 |
| --- | --- |
| 已确认结束，响应已解码且诊断已提取 | 正常成功请求及已处理的结构化业务错误不留下无用临时目录 |
| 已确认结束，仍需保留失败现场 | 明确记录选定的数量或时间上限和清理时机。在隔离目录制造超限样本，检查应保留的诊断仍可读，过期或超额项按规则清理 |
| 超时仍在运行、并发使用或归属未明 | 保护工作目录和诊断，不按年龄或数量删除，不强制终止。即使越过留存上限也要保留，确认结束后才进入可清理集合 |

上限只约束已结束的失败现场。验收包括超时后仍有写入、活跃请求与过期现场并存、正常结束和清理失败，避免把未知状态误判为已结束。

### 2. 必做的目标正确性与有条件的性能优化

[目标选择](../../crates/application/src/lib.rs)和 [WebView2 后端](../../crates/webview2/src/lib.rs)按每份绑定当时的页面状态验收。保留执行前身份核验。后续绑定失败时，整条命令遵循 [M-006 聚合规则](milestone-6-deterministic-recipe-replay.md#m6-progress)。

| 场景 | 预期结果 |
| --- | --- |
| 指定目标已经失效，尚无提交 | `TargetNotFound / NotExecuted`，退出 3，无错误页面执行 |
| 两份绑定之间新增匹配页 | `ExactOne` 拒绝歧义，不沿用旧列表。前一份已执行时顶层为 `AmbiguousTarget / Executed`，退出 4 |
| 目标延迟出现、页面重建或 `AllMatching` 命中多页 | 保留有界等待和实时选择。逐目标核对进度，禁止为达到固定次数忽略新增、消失或多匹配的页面 |

### 3. 性能优化的触发条件

分别测量直接指定目标的单步操作与配方重放，记录实际调用次数和端到端耗时。仅在页面稳定、每份绑定恰好匹配一个目标、无需等待或重试的固定样本中，将 `1+N` 作为 N 份绑定的比较基准。它不约束动态场景，也不作为里程碑关闭条件。

仅在重复开销可复现且影响正常使用时实施优化。相同环境与负载下对照前后测量，确认实际收益并通过动态目标回归。证据不足时保留原路径并记录暂缓依据。验证采用 Rust 合同、[Python 测试](../../tests/frida/test_webview2_route.py)、`make test-frida` 及联想 Windows x64 受控 WebView2 实测，分开报告替身与实机结果。

<a id="m7-close"></a>
## M-007 关闭条件

T-106、T-107 分别验收并归档，汇总公开能力核对、Windows 干净环境结果、策略漏登反例、请求留存边界、动态目标与性能测量结论。macOS 和 Windows 适用的全量回归通过，未发生公开契约或依赖方向退化。性能优化未触发时记录依据，未实施的优化不记为已交付。T-108 不参与本里程碑验收。

<a id="t-108"></a>
## 独立候选 T-108@v2 · 核心高体量模块（hosts / gecko-bidi）按单一职责内聚拆分

- [hosts](../../crates/hosts/src/lib.rs) 优先观察宿主判定、指纹输入和会话归属。若多次修改需要同时牵动无关职责，或已出现边界耦合导致的回归，再拆对应私有模块。
- [gecko-bidi](../../crates/gecko-bidi/src/lib.rs) 在连接、帧树或预载有实际变更需求且存在耦合成本时单独评估。另一模块触发不会自动带动本模块拆分。
- 启动时记录实际问题、涉及模块和回归基线。验收只覆盖触发范围，保持公开导出、错误分类、机器输出和 16 crate 依赖方向，更新[代码地图](../architecture/code-map.md)，对照双端测试和相关实机用例。未触发部分注明原因。单文件行数仅供定位，不能单独触发或证明拆分完成。
