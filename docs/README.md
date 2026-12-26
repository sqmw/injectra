# 文档导航

默认读取链：[项目AGENTS](../AGENTS.md) → [任务索引](tasks.md) → 当前需要的一至两个专题 → [代码地图](architecture/code-map.md)。

| 关键词 | 权威文档 |
| --- | --- |
| 快速上手、30 秒路由决策表、JSON Schema、`--machine` 退出码、避坑与 AI Agent 提示词 | [使用指南与 AI Agent 调用手册](usage-and-agent-guide.md) |
| 产品定位、runtime/pre-runtime、责任边界、需求来源、非目标 | [需求](requirements.md) |
| 核心范围冻结、消费拉动维护态与商业验证止损门（v0.2.0 / D-034 / D-033 / T-161） | [v0.2.0 交付](releases.md#v0.2.0) · [T-162 归档](archive/T-162.md#t-162) · [D-034](DECISIONS.md#d-034) · [D-033](DECISIONS.md#d-033) · [T-161 归档](archive/T-161.md#t-161) |
| 双端全量商业应用 7 引擎 × 5/6 实测后端矩阵、Wave B 通用修复与止损门（M-012 / D-033） | [M-012 规划](plans/milestone-12-commercial-matrix-validation.md) · [M-012 状态](TODO.md#m-012) · [M-012 双端矩阵报告](validation/m12-commercial-matrix/README.md) · [勘误](validation/m12-commercial-matrix/README.md#errata) · [逐项 CSV](validation/m12-commercial-matrix/results.csv) · [收口归档](archive/T-159.md#m-012) · [D-032](DECISIONS.md#d-032) · [D-033](DECISIONS.md#d-033) |
| pre-runtime 通用化分层、Bootstrap 传输硬化与跨引擎零改包 DevTransport（M-011） | [M-011 规划](plans/milestone-11-pre-runtime-generalization.md) · [M-011 状态](TODO.md#m-011) · [M-011 双端验证报告](validation/m11-pre-runtime/README.md) · [收口归档](archive/T-156.md#m-011) · [D-031](DECISIONS.md#d-031) |
| 核心通用能力硬化、传输减重与 M-010 规划 | [M-010 规划](plans/milestone-10-core-hardening-and-calibration.md) · [M-010 状态](TODO.md#m-010) · [M-010 商业多引擎双端回测](validation/m10-commercial/README.md) · [D-030](DECISIONS.md#d-030) |
| 通用多引擎演进、零句柄配方与 M-009 规划 | [M-009 规划](plans/milestone-9-general-multi-engine.md) · [M-009 状态](TODO.md#m-009) · [收口归档](archive/T-144.md#m-009) · [D-029](DECISIONS.md#d-029) |
| M-008 双端兼容性基线、豆包、样本与复验、版本回归 | [基线与指标](validation/m8-baseline/README.md) · [配对表](validation/m8-baseline/pairs.csv) · [回归规则](validation/m8-baseline/regression.md) · [规划](plans/milestone-8-cross-app-validation.md) · [收口归档](archive/T-118.md#m-008) · [历史核对](validation/cross-app-recheck.md) |
| M-007 工程加固、工作区检查与按需拆分 | [规划](plans/milestone-7-engineering-hardening.md) · [收口](archive/T-107.md#m-007) · [按需拆分](plans/milestone-7-engineering-hardening.md#t-108) · [D-022](DECISIONS.md#d-022) · [评审依据](archive/T-109.md#t-109) |
| M-006 配方重放与双端验证 | [规划](plans/milestone-6-deterministic-recipe-replay.md) · [收口](archive/T-105.md#m-006) · [无 CDP 配方实测](validation/m6-recipe.md#webview2-independent) · [D-023](DECISIONS.md#d-023) |
| 既往里程碑与演进路线 | [M-005规划](plans/milestone-5-windows-breadth-and-core-closure.md) · [M-005状态](TODO.md#m-005) · [M-004规划](plans/milestone-4-general-agent-engine.md) · [M-004状态](TODO.md#m-004) · [M-003规划](plans/milestone-3-empirical-closure.md) · [M-003状态](TODO.md#m-003) · [M-002规划](plans/milestone-2-core-engine.md) · [M-002状态](TODO.md#m-002) |
| 当前通用化方向、免重打包、外置增量、真实App反馈 | [dev模式边界](architecture/dev-mode.md) |
| 架构分层、执行域契约、目标身份、能力与错误 | [架构](architecture/boundaries.md) · [多架构宿主机制](architecture/host-mechanisms.md) · [依赖减重评估](architecture/dependency-reduction.md) |
| 模块、测试、符号检索 | [代码地图](architecture/code-map.md) |
| `session wait`、`targets` 过滤、顶层 `preload`、Windows x64 `--backend webview2` 的条件 | [运行期接入](dev.md#runtime-access) · [实测矩阵](compatibility/current-matrix.md) |
| `recipe compile` / `verify` / `run`、HostRecipe、PayloadBinding、失败与续期 | [配方指纹](dev.md#recipe-compatibility) · [执行确定性](dev.md#machine-output) · [双端验收及 WinForms 限制](validation/m6-recipe.md) |
| WebView2 输出延迟、管道结束、助手目录留存、超时保护 | [T-107 双端计时与验证](validation/m7-webview2-latency.md) · [目录规则](frida-backends.md#request-lifecycle) · [M-007 收口](archive/T-107.md#m-007) |
| Windows 全工作区检查、两套测试依赖、D-010 策略清单 | [隔离检查](dev.md#workspace-contracts) · [适配边界](architecture/boundaries.md#d010-register) · [CI 触发方式](github.md) · [T-106 双端验收](archive/T-106.md#t-106) |
| 构建、使用、Bundle、运行数据、恢复 | [开发说明](dev.md) |
| 应用、平台、版本、宿主/内核、CDP/非CDP、当前兼容性 | [兼容性总表（统一入口）](compatibility/current-matrix.md) |
| 验收入口、review与历史证据 | [验证证据](validation.md) |
| 按软件浏览参考源码、启动样例、共享桥接及代码统计 | [参考实现目录](../references/README.md) |
| 插件归属、集中迁移、测试解耦 | [迁移与边界](migrations/plugin-boundary.md) |
| GitHub双语介绍、协作模板、CI、软件引用 | [仓库与协作入口](github.md) |
| 任务与执行 | [任务索引](tasks.md)、[STEPS](STEPS.md) |
| 长期约束与取舍 | [决策](DECISIONS.md) · [D-034](DECISIONS.md#d-034) |
| 里程碑验收、版本与源码映射 | [v0.2.0 交付](releases.md#v0.2.0) · [交付记录](releases.md) · [T-161 交付](releases.md#t-161) · [M-012 映射](releases.md#m-012) · [M-009 映射](releases.md#m-009) · [M-008 映射](releases.md#m-008) · [M-006 / M-007 同步记录](TODO.md#t-111) |

`make doc-check`检查本地链接、显式锚点和文档可达性；任务结构通过全局project-tracking-check单独校验。历史从任务关闭索引进入，不默认加载。

当前以[T-040@v3](TODO.md#t-040)为范围真相；工作台/内置编辑器退出范围。v1局部实现见[旧方案入口](implementation/platform-v1.md)，不作为继续开发指令。

当前Mac实施：[macOS多引擎交付](macos-delivery.md)。

可选正式接入：[Frida后端](frida-backends.md)。

宿主验证：[CEF/NW.js](host-validation.md)。

WebKit：[WKWebView正式后端与验收边界](webkit-backend.md)。

设备扩展边界：[控制端与目标设备](architecture/device-boundaries.md)。

Gecko：[macOS Firefox实机接入验证](gecko-validation.md)。

Gecko桌面宿主：[Thunderbird安装与实机验证](thunderbird-validation.md)。

<a id="historical-validation-batches"></a>
## 历史验证批次索引（T-120..T-138，只读参考）

| 关键词 | 历史批次文档 |
| --- | --- |
| 35 款历史通过路径与正式 CLI 复用率 | [审计结论](validation/t138/README.md) · [可筛选报告](validation/t138/report.html) · [逐项分工与成本](validation/t138/audit.csv) |
| 普通版 WebKit 现成外部接口 | [公开声明与实测](validation/t137/README.md) · [交互矩阵](validation/t137/report.html) · [107 款 CSV](validation/t137/matrix.csv) |
| 普通版 WebKit 与 Tauri 会话限制 | [归因与方案](validation/t136/README.md) · [交互矩阵](validation/t136/report.html) · [106 款 CSV](validation/t136/matrix.csv) |
| Mac 非浏览器主界面与 WebKit 准入 | [T-135 实测](validation/t135/README.md) · [交互矩阵](validation/t135/report.html) · [106 款 CSV](validation/t135/matrix.csv) |
| Mac 主流宿主定向补验 | [T-134 结果](validation/t134/README.md) · [交互矩阵](validation/t134/report.html) · [原 69 款取舍及累计 CSV](validation/t134/matrix.csv) |
| Mac 主流应用兼容性收口与历史证据 | [T-133 报告](validation/t133/README.md) · [交互矩阵](validation/t133/report.html) · [产品 CSV](validation/t133/matrix.csv) · [归因与触发条件](validation/t133/review.md) |
| 普通发行版、独立重启、四个异常、包完整性 | [T-132 实测报告](validation/t132/README.md) · [逐项与复查条件](validation/t132/results.csv) · [诊断](validation/t132/review.md) · [回收](validation/t132/recovery.md) |
| 正式 CLI、WebKit 双页、Tauri 应用、NW.js 发现 | [T-131 实测与计数](validation/t131/README.md) · [两份 WebKit 读回](validation/t131/webkit.md) · [NW.js 实机与五个发行包](validation/t131/nwjs.md) · [逐项表](validation/t131/results.csv) |
| Mac 外部投送、WebKit、Tauri、NW.js 与 Sigil 事件 | [T-130 报告](validation/t130/README.md) · [分层结果](validation/t130/results.csv) · [cmux](validation/t130/cmux.md) · [bd board](validation/t130/bd-board.md) · [Sigil 原因](validation/t130/sigil.md) |
| Mac 非 Electron 多引擎、CEF 文档子帧、XHTML、QA 安装回收 | [T-129 多引擎实测](validation/t129/README.md) · [覆盖和处置](validation/t129/results.csv) · [ONLYOFFICE 子帧](validation/t129/frame.json) · [Sigil](validation/t129/sigil.md) · [卸载对账](validation/t129/recovery.md) |
| macOS 主流软件、引擎覆盖、采样间隔与实际行为 | [T-128 实机报告](validation/t128/README.md) · [逐产品结果](validation/t128/results.csv) · [新旧口径复核](validation/t128/sampling.md) · [D-027](DECISIONS.md#d-027) |
| 原配置真实页面注入、Folo 重启 | [T-127 结果](archive/T-127.md#t-127) · [Mac 实测](validation/t127/mac.json) · [联想 Folo](archive/T-126.md#t-126) |
| 剩余十项、VS Code 空白工作台模式对照 | [T-124 实机复验](validation/t124/README.md) · [十项结论与复查条件](validation/t124/results.csv) · [默认及声明式读回](validation/t124/facts.csv) |
| 双端真实应用、原配置、Xmind 画布、Readest 空书架 | [T-123 报告](validation/t123/README.md) · [51 项处置](validation/t123/results.csv) · [实际运行](validation/t123/runs.csv) · [页面读回](validation/t123/facts.csv) |
| 联想 Windows 交互桌面、窗口归属与六款应用复核 | [VS Code 欢迎窗口与多页面对照](validation/t122/vscode/README.md) · [剩余五项](validation/t122/five/README.md) · [Logseq 重启复验](validation/t122/logseq/README.md) · [窗口观测](validation/t122/README.md) · [业务角色与持续就绪](validation/t122/roles/README.md) · [前轮结论](validation/t122/roles/results.csv) · [运行索引](validation/t122/roles/runs.csv) |
| 原配置复验、页面身份、连续就绪、重启绑定 | [T-121 报告](validation/t121/README.md) · [13 项复核](validation/t121/results.csv) · [D-026](DECISIONS.md#d-026) · [离线重放](../tests/validation/replay.test.mjs) |
| 主流软件实机复验、空图谱、同名双页和弹层校验 | [T-120 结果](validation/t120/README.md) · [19 项对照](validation/t120/results.csv) · [判据核对](validation/t120/checks.csv) |
