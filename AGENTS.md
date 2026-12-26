# Injectra · Agent 入口

全局协作规范继续生效；本文件只补充项目边界。

## 首读与导航

1. [项目说明](README.md)：用途、当前交付边界与检查命令。
2. [文档入口](docs/README.md) → [任务索引](docs/tasks.md)：绑定 Task/Execution，恢复当前重点。
3. 按任务读取一至两个专题；从[代码地图](docs/architecture/code-map.md)定位模块，之后定向检索。

## 项目约束

- 当前定位为通用代码注入工具／核心：runtime保留CDP/Gadget/WKWebView；pre-runtime提供CLI prepare/dev的小型入口、外置页面增量更新、真实App查看效果，支持条件与实测边界见验收文档。使用现有编辑器，不建设工作台、内置编辑器或完整工作区系统。使用者负责载荷及界面适配；管理平台、Agent、自动恢复和任意JS撤销不在当前范围。边界见[需求](docs/requirements.md)与[dev模式](docs/architecture/dev-mode.md)。
- MVP 首个支持组合是 macOS + Electron 宿主；不据此推定 Injectra 自身使用 Electron 构建。
- 所有实际插件、示例插件及可复用插件Bundle归独立web-ui-plugins库；本仓库不得存放插件或其副本。仅保留注入runtime、接入实现和最小测试夹具，测试不得依赖插件库，详见[产品边界](docs/requirements.md)。
- 共享 Web 注入代码保留单一来源；平台、宿主体系、目标应用差异分别隔离，禁止复制成各平台版本。
- 当前采用Rust CLI，默认CDP，并提供可选Electron Gadget/WKWebView页面后端；需求和边界见docs/requirements.md。不得把接口设计或测试替身当成真实应用兼容性证明。
- 长期扩展边界现在建立：通用core不包含页面、JS、JSON或原生操作假设；Web/native分域，平台与宿主规则隔离，详见[执行域契约](docs/architecture/boundaries.md)。原生测试替身不能作为真实后端支持。
- 入口只负责装配；核心流程依赖契约，具体适配实现不得反向进入核心。
- 新适配必须说明支持能力、限制、失败行为与验证范围；不以空实现伪装跨平台支持。
- 常规编辑与验证在本机仓库完成。缓存、日志、备份及运行数据的位置在落地时独立确定，默认放仓库外。
- **核心范围冻结与拉动式维护（Post-`v0.2.0`，见 [D-034](docs/DECISIONS.md#d-034)）**：在当前基线（19 crate、`injectra-core` 零依赖、`D-004`/`D-006`、`D-010` 10/32、`preparation/tools <= 3`、`HostRecipe` v1 无状态、6 套 CLI 后端与 `D-030` `HOLD`）上冻结主动范围扩张，不开设 `M-013+` 或未经批准新增后端/平台 crate/子命令/Schema 字段；**无需解冻允许**：(1) 用户明确指令或新授权；(2) 下游（`web-ui-plugins`、`ui-annotation-lab` 等）或上游 OS/引擎 ABI 变化拉动的 `v0.2.x` 缺陷/回归与依赖安全修复；(3) 不改契约的文档、索引与自有夹具 CI 维护。宽泛指令（如“继续/优化”）不构成范围解冻授权；架构候选与已确定边界见[架构边界](docs/architecture/boundaries.md)。
- **商业软件实机验证止损门（Post-M-012，见 [D-033](docs/DECISIONS.md#d-033)）**：默认禁止主动发起商业软件实测矩阵、顺手多应用回归、主动扫盘采 D-030 遥测或下载第三方便携包（`D-032` 便携暂存授权随 M-012 终止）；常规开发与修复一律以单测、自有夹具（`make check` / `test-electron` / `test-preparation` / `test-gecko` / `test-gadget` / `check-workspace`）与只读 `inspect-app` 验收。仅在满足封闭白名单之一时允许启动第三方商业进程：(1) 用户本轮明确点名目标应用或明确授权实机复现；(2) 自有夹具无法复现的 P0/P1 故障或上游引擎 ABI 破坏（须先书面说明不可复现依据并获用户确认）。触发后仅限验证对应目标（单次 ≤3 款），严禁借机扩样或以“补齐 6/6 后端对称性（如为 M-012 补测 `electron-gadget`）”为由重启商业扫盘。
- 仓库中的说明性文字只写可核验的功能、适用条件、实测结果和具体限制；禁止添加项目成熟度、投稿资格或泛化免责声明式自评旁白，也不据仓库可见性添加README状态标签。

## 检查入口

`make build`构建；`make setup-tests`准备仓库外测试依赖；`make check`运行格式、lint、Rust/Web测试与文档检查；`make test-electron`运行独立真实Electron验证；`make setup-preparation`安装可选准备工具，`make test-preparation`验收CLI dev。工具版本见mise.toml；禁止将测试通过外推为全部应用兼容。
