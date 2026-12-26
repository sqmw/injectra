# 应用平台与内核兼容性总表

更新时间：2026-12-26。历史应用矩阵来自[T-014](../TODO.md#t-014)（ee5640c）；后续 T-017、T-021、T-022、T-032、T-043/T-044、`M-002`、`T-088`、`M-004`、`M-005`（`T-098`）、`M-006`（`T-105`）、`M-008`、`M-010`、`M-011` 与 `M-012` 证据分别列在独立分节，不重算或回填历史普查。**以后查看兼容性以本表为入口；旧普查和单项报告仅承担证据职责，不再各自表示全项目最新状态。**

## M-012 · 双端全量商业应用 7 引擎 × 5/6 实测后端与 Wave B 通用修复（2026-12-26）

[M-012 双端矩阵报告](../validation/m12-commercial-matrix/README.md) · [勘误](../validation/m12-commercial-matrix/README.md#errata) · [逐项 CSV](../validation/m12-commercial-matrix/results.csv) · [摘要 JSON](../validation/m12-commercial-matrix/matrix.json) · [使用指南与 AI Agent 调用手册](../usage-and-agent-guide.md) · [M-012 收口归档](../archive/T-159.md#m-012) · [D-032](../DECISIONS.md#d-032) · [D-033](../DECISIONS.md#d-033)。

- **覆盖广度**：在 macOS Apple Silicon（`arm64`）与联想 Windows x64（交互式 `Session 1`）上覆盖全部 7 大主流桌面 Web-UI 引擎家族（`Electron`、`CustomChromium`、`CEF`/`JCEF`、`QtWebEngine`、`NW.js`、`WebView2`/`WKWebView`、`Gecko`）与 **5/6 套实测 CLI 后端**（`cdp`、`gecko-bidi`、`webview2`、`webkit`、`bootstrap`；`electron-gadget` 本批未实测，既有证据见 `T-017`/`make test-gadget`），Wave A 冻结基线（`cb1bd37`，45 行）与 Wave B 5 笔 `O(1)` 通用修复配对复验（`f174d24`，14 行）严格分列。
- **关键实证亮点**：
  - **Windows WebView2 跨 3 框架 5/5 免 CDP 全通**：`Pot`、`Hoppscotch`、`Readest`（Tauri）、`Tiny RDM`（Go/Wails）与 `DevToys 2.0`（`.NET 8` Blazor Hybrid/WPF）全部零 CDP 通过 `--backend webview2`，经 `frida_shim.exe` 实证 6s 空闲 `idle_delta=0`、`edit_delta=1`、`--context sub-frame` 0 附着快速拒绝，且全部 `dom_iframe_count=0` / `visible_cross_origin_gt100=0`（[D-030](../DECISIONS.md#d-030) 两项门控继续维持 `HOLD`）。
  - **macOS WKWebView 边界双面实证**：非加固 ad-hoc 签名宿主（`Tiny RDM` Go/Wails）经 Wave B 修复无 `<?xml?>` `Info.plist` 后通过完整 `--backend webkit` 实时注入与 6s 空闲 0 附着验证；5 款公证发行版（`pot`、`Hoppscotch`、`Readest`、`Easydict`、`TickTick`）全部命中 `hardened_runtime_blocks_dyld` OS 安全墙。
  - **Electron `pre-runtime` 4-Control 与 Trusted Types 实证**：Windows `Claude`（Wave A）与 macOS `抖音`（Wave B）证实 `c2_cdp_blocked=true` 下 `prepare` 独占解锁；Windows `Devin` 与 `VS Code` 证实 `inner-html` 返回 `PolicyBlocked(4)` 零残留对比 `dom`+`shadow`+`adopted-stylesheet` 全通；Windows `QQ` 通过 `windows-v8` 4 目标确定性排序与全套 `--backend bootstrap` / `dev`。
  - **真边界如实留存**：`Figma.app`（Mac）经 Wave B 通过 `prepare`（4,797 ms）后命中厂商专有重签自检墙；`Brackets.app` 命中 2020 CEF Chromium<55 `async function` 语法边界；`Anki.app` 命中首启原生弹窗；`Youku`（`pe-x86`）预检超时；`CocosCreator` `.jsc` 返回退出码 `3` 且 0 残留。临时便携样本测后按 `Post − Pre` 100% 卸载回收。

## T-138 · 35 款已通过产品接入能力审计与独立复验

[审计结论与能力缺口](../validation/t138/README.md) · [交互报告](../validation/t138/report.html) · [分工与成本 CSV](../validation/t138/audit.csv) · [统计](../validation/t138/metrics.json)。从下方 T-137 抽出原有完整通过的 35 款，不改写 107 款总表。63 条历史路径中按产品有 33 款依赖关键外围逻辑、2 款待核，已证实 A/B 0/35。独立轮 31 启动、23 提交、21 完整（12 A、9 B），占固定分母 60.0%。普通版 20/34，专用构建 1/1。所有完整项均由调用者续用唯一正式句柄，零人工续传的完整证据为 0/35。未提交 12 款和已提交未完整 2 款均单列。本次未增加产品。

## T-137 · 普通版 WebKit 外部接入可行性验证

[验证边界](../validation/t137/README.md) · [交互矩阵](../validation/t137/report.html) · [CSV](../validation/t137/matrix.csv)。保留原 106 款。新增 DEVONthink 4.5 普通版字典对照，按用户要求保留试用期，未安装或启动。Typora 能读回自有文字，未证明可执行页面脚本。107 款累计 59 启动、41 正式提交、35 完整、4 部分、2 明确失败、66 未验证。

## T-136 · WebKit 与 Tauri 普通发行版接入归因

[实机观察与归因](../validation/t136/README.md) · [交互矩阵](../validation/t136/report.html) · [CSV](../validation/t136/matrix.csv)。Typora、Readest、Hoppscotch 三款普通版各有正常启动记录，未建立正式 CLI 会话，未提交页面操作。累计 106 款，59 款启动、41 款正式提交、35 完整、4 部分、2 明确失败、65 未验证。Tauri 专用构建与普通发行版分开计数。

## T-135 · 主流非浏览器宿主实机补验

[报告与边界](../validation/t135/README.md) · [交互矩阵](../validation/t135/report.html) · [CSV](../validation/t135/matrix.csv) · [五项增量](../validation/t135/results.json)。106 款中 56 款启动过、41 款提交正式 CLI，35 完整、4 部分、2 明确失败、65 未验证。网易云音乐 CEF 主界面和 Anki QtWebEngine 牌组页通过并独立重启复验，CEF 完整增至 2 款，QtWebEngine 增至 3 款。Typora、Readest、Hoppscotch 仅完成静态准入检查，未提交。普通版 WebKit 完整仍为 0，专用构建 1。

## T-134 · macOS 主流宿主定向补验

[分层结果](../validation/t134/README.md) · [交互矩阵](../validation/t134/report.html) · [CSV](../validation/t134/matrix.csv) · [首轮与重启](../validation/t134/browsers.json)。106 款中 55 款有启动记录，39 款完成正式 CLI 提交，33 完整、4 部分、2 明确失败、67 未验证。相比 T-133 新增 Chrome 同名页及 Edge 同源子帧的无头自有文档完整通过，均有重启证据。CEF 和 QtWebEngine 仍为 1 和 2 款完整，普通版 WebKit 未补齐。

## T-133 · macOS 主流应用兼容性有限补测与收口

[收口报告](../validation/t133/README.md) · [交互矩阵](../validation/t133/report.html) · [CSV](../validation/t133/matrix.csv) · [触发条件](../validation/t133/review.md)。六款候选没有新准入条件，本轮新增面板投送 0。累计 106 款中 37 款有正式 CLI 行为，31 款完整通过，4 款部分通过，2 款明确失败。完整通过包含 1 款上游测试构建。69 款未验证中 23 款有可关联的早期正向记录，不能借此升级本系列的结论。按当前约束停止扩样。

## T-132 · macOS 普通发行版宿主覆盖与重启复验

[本轮实测](../validation/t132/README.md) · [逐项结果](../validation/t132/results.csv) · [诊断](../validation/t132/review.md) · [安装与回收](../validation/t132/recovery.md)。累计 106 款，正式提交 37 款，完整通过 31 款、部分通过 4 款、明确失败 2 款、未验证 69 款。新通过的 OpenBoard 内置浏览器独立重启复验通过，运行后包内配置变化导致签名复核失败，保留安装。PageEdit 点击未生效，Brackets 在 Chromium 51 工作台解析失败。Firefox PDF 阅读器样式部分通过，保留原自有网页通过。普通版 WebKit、NW.js 及非浏览器 Gecko 仍无完整行为回执。

## T-131 · macOS 多宿主正式 CLI 外部注入复验

[正式 CLI 报告](../validation/t131/README.md) · [逐项证据](../validation/t131/results.csv)。WebKit 后端在自有双页程序及 bd board 0.2.0 上游 Tauri 测试构建通过。两者只计一款产品，普通发行版未验证。NW.js 在 Pinegrow 10.2 发现同一目标 6 次，未提交面板。另 5 款通过静态识别，均未通过系统执行评估。四批 102 款候选中，34 款有正式 CLI 面板实测，30 款至少一条正式路径完整通过。历史 SDK 结果单列。

## T-130 · macOS 外部注入覆盖与 Sigil 交互复核

[实机报告与产品计数](../validation/t130/README.md) · [逐项限制](../validation/t130/results.csv)。cmux 发行版的 WebKit 自有网页与 bd board 的 Tauri 原生测试构建首页通过了独立控制端交付 Injectra Web SDK 的对照。两者的传输由应用支持的自动化接口提供。三批去重 97 款候选，33 款提交过正式 CLI 面板，其中 29 款完整通过，另 2 款为外部 SDK 对照。Pinegrow 的 NW.js 发行版可发现本机页面，未取得可操作的独立区域。Sigil 预览脚本状态及同版本默认值与点击回调未执行相符，保留部分通过。

## T-129 · macOS 多引擎应用实测与测试安装回收

[多引擎实机报告](../validation/t129/README.md) · [逐应用结论](../validation/t129/results.csv) · [首轮和补测](../validation/t129/plan.md)。本轮 8 款中 4 款实际提交正式 CLI 面板，完整通过 3、部分通过 1、明确失败 0、未验证 4。ONLYOFFICE 的正文子帧与父页面分开验证，Sigil 的自有 EPUB 挂载及更新成立，点击未生效。Gecko 自有网页和 WebKit 页面内对照分列。两批去重后 91 款中 33 款实际提交正式 CLI 面板，完整通过 29、部分通过 3、明确失败 1、未验证 58。应用卸载不改写已取得的实测结果。

## T-128 · macOS 主流 Web UI 应用分层兼容性复验

[实机报告](../validation/t128/README.md) · [85 款逐项结论](../validation/t128/results.csv) · [观测质量与行为复核](../validation/t128/sampling.md)。85 款在盘，42 款有启动记录，29 款提交过自有面板。26 款完整通过，包括 Chromium 23 款和 Gecko 自有网页 3 款。Standard Notes 与 Mattermost 样式部分通过，VS Code 默认挂载明确失败，56 款未验证。VSCodium 只在独立模式完整通过。WebKit 本批没有取得动态行为结果。外壳和自有页均单列，不外推至业务功能。按 v2 仅 ZCode 因移除 1500 ms 间隔门槛改判。

## T-127 · 原配置页面注入能力

[实测记录](../archive/T-127.md#t-127)。Mac Folo 1.19.0 文章页两轮、Anytype 0.55.4 标签栏和主内容页、墨刀 1.3.6 本机标签栏、ZCode 3.1.0 工作台均通过。墨刀设计画布未测。联想机 Folo 1.17.0 的两轮结果见 T-126。下方旧批次的空白业务场景继续单列。

## T-126 · Folo 真实文章页

[联想 Windows Folo 1.17.0](../archive/T-126.md#t-126) 在原配置、有引导订阅的访客文章页完成两轮正式 CLI 注入、点击、更新与移除。Mac 1.19.0 未执行。下方 T-125 只记录空订阅场景。

## T-125 · Folo 空订阅复查

[双端记录](../archive/T-125.md#t-125)。Mac 1.19.0 订阅管理页显示 4 项，Windows 1.17.0 有引导订阅。两端均未执行写入，P16 保持未验证。

## T-124 · 剩余十项原配置复验

2026-12-20，[Mac 四项、联想 Windows 六项](../validation/t124/results.csv)均有实机观察。联想机 Visual Studio Code 1.149.1 的单个无项目欢迎工作台，默认模式 2 次返回 `PolicyBlocked / Executed / 4`，原清单记执行失败。独立声明式 DOM 对照使用相同测试内容，首次和重启后均通过挂载、点击、更新、移除与恢复核对。见[模式及作用范围](../validation/t124/README.md)、[逐次读回](../validation/t124/facts.csv)。

其余 9 项未验证，未提交测试内容。包括双端 Anytype、墨刀、ZCode、Follow / Folo 及 Windows Xmind。T-123 的 Mac Xmind 画布证据不适用于 Windows 版。

## T-123 · 双端真实应用原配置复验

2026-12-20 归档。[按原清单核对 51 项](../validation/t123/results.csv)，实际启动 13 项。7 个应用与平台组合各有两轮完整行为，6 项停在原生观察，38 项按条件跳过。下表只列[取得页面读回](../validation/t123/facts.csv)的版本，不重算既往批次。

| 应用与主页面 | macOS | 联想 Windows |
| --- | --- | --- |
| draw.io 空图表编辑区 | 32.8.8 新版补测，原版 32.8.0 启动后发生变化 | 32.6.10.0 |
| Super Productivity 今日空任务 | 16.5.3 | 19.3.1.0 |
| Xmind 单主题空图画布 | 24.01.13311，[焦点补测](../validation/t123/README.md#xmind) | 未验证 |
| Logseq 专用空图谱 | 未启动 | 2.0.2.0 |
| Readest 空书架 | 原清单无此项 | 0.12.26，[WebView2 经 CDP](../validation/t123/README.md#readest) |

完整记录和未验证原因见[实机报告](../validation/t123/README.md)。双端使用原有配置，新版及补测与首轮分列。两端豆包本批均未启动，历史结果见 [T-120](../validation/t120/README.md)。

## T-122 · 联想 Windows 六款应用交互桌面复核

**T-122 批内结论**。[联想 Windows Logseq 2.0.2.0](../validation/t122/logseq/README.md) 在原配置下连续两次重启后完成真实空图谱的正式 CLI 注入、交互、同 ID 更新、移除与退出核对。两轮均自动恢复同一图谱。当时另五项未验证，初始六项分母及判定保留。后续 VS Code 结果见 [T-124](../validation/t124/README.md)。

[VS Code 1.149.1 专项](../validation/t122/vscode/README.md)在两次独立启动中核实选中欢迎标签、空目录及无最近文件夹提示，连续区间分别为 12877、9056 ms。第 2 个区间在瞬时第二个顶层区域消失后重新计时。未确认仅限本次测试的执行范围，未提交载荷。自有 Electron 宿主两次多页面写入对照通过，单列在六项分母外。

[其余五款独立复核](../validation/t122/five/README.md)中，Anytype、墨刀、ZCode、Folo 仍未确认完整空白测试场景。[五项均未提交载荷](../validation/t122/five/results.csv)，不据此判定产品不兼容。

[六款原配置应用](../validation/t122/results.csv)在同一账号的交互桌面均取得可见主窗口，前次 SSH 非交互会话为 0/6。[两轮观察](../validation/t122/README.md)均未独立确认所要求的空白测试主场景。该阶段写入 0 次，六项当时均未验证。原批次结论不变。

[后续 16 次业务页面复核](../validation/t122/roles/README.md)能重复识别 Logseq 图谱区、Folo 订阅区和 VS Code 欢迎区线索。该阶段六款均缺少足以确认独立空白目标的证据，均未执行写入。详见[逐项停止原因](../validation/t122/roles/results.csv)。

## T-121 · 原配置复核

[上轮 13 项复核](../validation/t121/README.md)中，Mac Super Productivity 16.5.3 在独立确认空任务区持续就绪后补测完整通过，首次受阻保留。其余 12 项仍缺完整证据。Windows SSH 非交互会话中有 6 项仅取得进程级证据。详见[逐项边界](../validation/t121/results.csv)和[运行条件变更](../DECISIONS.md#d-026)。

## T-120 · 主流桌面应用独立复验

[预登记子集](../validation/t120/plan.md) · [完整报告](../validation/t120/README.md) · [逐项对照](../validation/t120/results.csv) · [运行证据](../validation/t120/runs.csv)

Mac 3/9、联想 Windows 3/10 首轮完整通过。豆包和 draw.io 双端首轮通过，另有 Mac Logseq、Windows Super Productivity 首轮通过。与原同一子集相比，两条部分通过转为完整通过，13 个原未验证项仍未取得有效首轮测量。Windows Logseq 同会话补充通过，重启后仍未确认图谱。浏览器自有双页单独计数。下方 M-008 保留原始结论。

## M-008 · macOS 与联想 Windows 真实应用基线

[基线与分母](../validation/m8-baseline/README.md) · [指标表](../validation/m8-baseline/metrics.csv) · [20 对同款](../validation/m8-baseline/pairs.csv) · [下版回归规则](../validation/m8-baseline/regression.md) · [收口归档](../archive/T-118.md#m-008)

| m8-v1 首轮 | 完整通过 | 部分通过 | 未验证 |
| --- | --- | --- | ---: |
| macOS（20） | 豆包、draw.io | Logseq | 17 |
| 联想 Windows（31） | draw.io、Super Productivity | 豆包 | 28 |

双端同款首轮完整通过 1/20 对（draw.io）。[豆包](doubao.md)两端独立复验均完整通过，Windows 首轮隔离观察不完整。Logseq 双端独立空图谱补测通过。复验与补测均未回填首轮。

[锁定清单](../validation/m8-v1/README.md) · [双端实测](../validation/m8-stage2/README.md) · [逐项结果](../validation/m8-stage2/results.csv) · [差异归因](../validation/m8-stage3/README.md) · [逐项缺口](../validation/m8-stage3/attribution.csv) · [交付映射](../releases.md#m-008)。下方保留其他批次的原始口径。

## 阅读口径

- 当前 macOS 硬件范围仅 Apple Silicon；2026-11-11 用户明确排除 Intel Mac，不再把 Intel 硬件列作后续验证缺口，见[D-011](../DECISIONS.md#d-011)。历史记录不改写。
- 每行是“应用＋平台＋应用版本＋运行时/内核＋接入路线”的独立组合，同软件不同版本或路线分别列出。新增正式 CLI 实测列在上方独立分节，历史失败不覆盖新成功，也不改写旧批次原记录。
- 正式 CLI 现已在 macOS（Apple Silicon `arm64`）与 Windows（`x64` 主机，PE 解析识别 `pe-x64` / `pe-x86`）完成夹具与代表商业宿主实测；Linux 及移动端仍无实测，不套用桌面结果。下方“历史应用矩阵”仍保持 `T-014` 时的 macOS 历史口径。
- “通过”只覆盖该行版本/页面/受控载荷；“部分通过”不等于完整基线；“仅入口”不等于执行通过；“未验证/未取得页面”不等于不支持。
- Chromium 内核列沿用协议报告或明确运行时读回；未连接的应用只列已识别引擎族，不从宿主版本推算内核版本。
- 正式 CLI 已收口默认 CDP、可选 Electron Gadget / WKWebView、跨平台 `prepare`/`dev`（含 Electron ESM 与 Windows PE `INTEGRITY`）、Windows `session attach-v8`、`inspect-app`/`launch-plan`、`--machine`（`0/2/3/4/5` 确定性退出码）、`list`/`eval` 及 `html_mode="dom"` / `PolicyBlocked` 分离（`M-002` 标签 `milestone/core-engine-cli-foundation`，见[交付记录](../releases.md)）；早期探针、参考实现与实验脚本证据仍单独保留为历史记录。

## T-112 跨应用证据与受控页面复验（2026-12-19）

[逐项核对与实测](../validation/cross-app-recheck.md)列出历史批次、安装样本和验收边界。`7329cfd` 在 macOS arm64 上使用正式 CLI、独立配置和自有回环页面。Chrome 159.0.8154.110 与 Edge 159.0.4402.55 使用 CDP，Firefox 160.0 使用 Gecko BiDi。三者按 URL 选页、页内核对标题后，样式、点击、更新和移除两轮均通过。Firefox 列表的 `title` 字段使用 URL，按真实文档标题匹配的尝试未通过。独立 Electron、CEF、NW.js 结果另列，未重测豆包当前版本或其他商业软件页面。

## M-007 Windows WebView2 复测（2026-12-19）

联想 Windows x64 自有 Win32 宿主，WebView2 Runtime 159.0.4402.55，独立 `webview2` 后端。`4e280bb` 两轮均通过页面观察、移除、空列表与存活检查。退出到流关闭的额外等待由约 30 秒降为 0–1 ms，失效目标被拒绝，受控目录无成功请求残留。详见[计时及范围](../validation/m7-webview2-latency.md)。本轮未复测 WinForms，未合并历史样本。

## M-006 配方重放（2026-12-19）

| 平台与受控宿主 | 路线 | 结果与边界 |
| --- | --- | --- |
| macOS arm64 / 联想 Windows x64，Electron 45.2.1 隔离副本 | CDP | 顺序重放、进程归属、部分失败、指纹与旧版续期通过。Windows 使用文件捕获输出，默认管道超时见[双端记录](../validation/m6-recipe.md) |
| 联想 Windows x64，自有 WinForms 宿主，WebView2 Runtime 159.0.4402.55 | CDP | 交互桌面上重放、宿主观察、移除及存活验证通过。只覆盖公开调试入口 |
| 联想 Windows x64，自有 Win32 宿主，WebView2 Runtime 159.0.4402.55 | 独立 `webview2`，无 CDP | 同一配方跨两次实例启动通过，挂载、页面观察、移除、空列表和存活均已验证，见[独立路线实测](../validation/m6-recipe.md#webview2-independent) |
| 联想 Windows x64，自有 WinForms 宿主，WebView2 Runtime 159.0.4402.55 | 独立 `webview2`，无 CDP | 未通过。目标预检和另一轮直接重放均在连接阶段返回 `NotExecuted`，保留原始记录 |

## M-002 / M-003 正式 CLI 路线总览与商业宿主实证（2026-11-27）

权威机制边界见[多架构宿主机制](../architecture/host-mechanisms.md)与[依赖减重评估](../architecture/dependency-reduction.md)；代表商业宿主正式 CLI 回测详见[M-003 商业宿主实证报告](../validation/m3-commercial-cli.md)（[T-088](../archive/T-088.md#t-088)）。

### 正式 CLI 能力与平台实测矩阵

| 正式 CLI 路线 | 实测平台 | 已验证夹具与代表商业宿主 | 明确限制与未覆盖范围 |
| --- | --- | --- | --- |
| 运行期 CDP（`targets`/`apply`/`remove`/`list`/`eval`，支持 `--include-frames`、含 `html_mode="dom"` 与 `PolicyBlocked`） | macOS `arm64`、Windows `x64` | Electron `45.2.1` 严格 Trusted Types 与同源 `iframe`/跨源 `OOPIF` 夹具（macOS `electron-BmaqPv`、Windows `win-m4-PnqaXO`）；`T-088` 商业宿主 macOS `Devin.app`（Electron `42.2.0`）、Windows `Devin`、Windows `Quark`；`T-017` 官方 CEF `156` / NW.js `0.119.2`；既有 macOS/Windows CDP 商业软件证据 | 默认 `targets` 保持仅顶层 `MainFrame` 输出以兼容旧调用方，显式 `--include-frames` 发现 `SubFrame`/`GuestView`；宿主须开放获授权回环调试端口 |
| 非 CDP Electron Gadget（`session launch/register/verify` + `--backend electron-gadget`） | macOS `arm64` | 独立 Electron `36.4.0` 夹具、抖音 `8.7.0` 隔离实例 | 需可选 Python/Frida 与 `FridaGadget.dylib`；受 Hardened Runtime 无调试权限或缺少 V8 `HandleScope` 导出符号限制时由 `inspect-app` 报阻塞 |
| 非 CDP WKWebView（`session launch/register/verify` + `--backend webkit`） | macOS `arm64` | 独立 Swift WKWebView 宿主、Codex Switcher `0.2.11`（Tauri）空目录实例 | 需可选 Python/Frida 与授权会话；不覆盖 iOS 或受系统签名保护拒载的原包 |
| Pre-runtime 准备与外置热更新（`prepare` → `dev`） | macOS `arm64`、Windows `x64` | macOS Electron `45.2.1` 五布局（`directory`/`asar`/`nested_asar`/`esm`/`esm_asar`）、Claude `4.23118.1`、QQ `6.9.86`；Windows 四布局（含 Junction 与 PE `INTEGRITY`）及 `T-088` 真实商业宿主 Windows `Folo`（`app-1.17.0`，`esm-delegate` + PE `INTEGRITY` + UTF-8 BOM manifest `v1→v2` 热更新） | V8 字节码（`.jsc`）、自定义加密加壳及原生编译内嵌资源（如 Tauri 生产包）明确报 `Unsupported`；`T-090` 已将 ASAR 改写统一切换至纯 Rust `asar.rs` 并移除 `@electron/asar` 与 `chromium-pickle-js` |
| Windows V8 运行期桥接（`session attach-v8 --bootstrap-output` → `dev`） | Windows `x64`（ABI 支持 `x64`/`ia32`） | 自有 Windows `node.exe` 夹具；`T-088` 真实商业宿主 Windows `QQ`（`QQ.exe` + `versions\9.9.37-54395\QQNT.dll`，`windows-v8-attach` 承接 `dev` 完成 `v1→v2` 热更新） | 需可选 Windows Python/Frida 与导出 MSVC V8 符号；`--module` 强制完整模块绝对路径匹配以防同名 DLL 欺骗 |
| 只读宿主诊断与启动规划（`inspect-app` / `launch-plan`，含 `--machine`） | macOS `arm64`、Windows `x64` | 跨宿主识别 Electron（CJS/ESM/字节码/嵌套 ASAR/PE `INTEGRITY`）、NW.js、CEF、WKWebView、WebView2；`T-088` 核验 Windows `Quark`（最新 `7.5.4.1068\quark.exe`）、`Douyin`（`pe-x86`）、`Folo`、`QQ` 及 `notepad.exe`/macOS `Quark.app` `Unsupported`（退出码 `3`） | 非标准自定义框架（如 macOS `Quark.app` 的 `Quark Framework.framework`）与无 Web UI 原生程序明确报 `Unsupported`，不做应用品牌特判 |
| Gecko（Firefox BiDi / Thunderbird Marionette） | macOS `arm64`（正式 CLI）、Windows `x64`（正式 CLI 与测试客户端） | `T-096` 正式 CLI `--backend gecko-bidi` 已在 macOS Firefox `160.0`（`firefox-bidi-llLCAR`）与 Lenovo Windows Firefox `160.0.1`（`win-m4-PnqaXO`，无桌面 SSH `--headless` 实测，含 `SubFrame` 与 `html_mode="dom"`）通过；Thunderbird `159.0` 仍保持测试客户端证据（见下方 `T-022`/`T-024`） | Thunderbird Marionette 暂未纳入正式 CLI |

### T-088 商业宿主正式 CLI 回测摘要（2026-11-27，零实验脚本）

| 商业宿主与平台 | 正式 CLI 路线 | 实测结果与范围 | 证据入口 |
| --- | --- | --- | --- |
| `Devin.app`（macOS `arm64`，Electron `42.2.0`） | `injectra --machine` CDP（`inner-html` 对照 + `html_mode="dom"`） | `inner-html` 精确报 `PolicyBlocked`（退出码 `4`，零残留）；`html_mode="dom"` 完成 `apply` v1/v2、`list`、`eval`（CSS、按钮 `0→1`、SVG）与 `remove`（`nodes=0, cleanups=2`） | [M-003 实证报告](../validation/m3-commercial-cli.md) |
| `Devin`（Windows `x64`） | `injectra.exe --machine` CDP（`inner-html` 对照 + `html_mode="dom"`） | 同上全链路通过，解除 `T-043` 原 HTML 字符串受限口径（原 `T-043` 记录保留） | [M-003 实证报告](../validation/m3-commercial-cli.md) |
| `Quark`（Windows `x64`，`7.5.4.1068`） | `injectra.exe --machine` CDP（`inner-html` 对照 + `html_mode="dom"`） | `chrome://new-tab-page/` 同上全链路通过，解除 `T-043` 原 HTML 字符串受限口径；`inspect-app` 准确选定最新 `7.5.4.1068\quark.exe` | [M-003 实证报告](../validation/m3-commercial-cli.md) |
| `Folo`（Windows `x64`，`app-1.17.0`，ESM + PE `INTEGRITY`） | `injectra.exe --machine prepare` → `dev` | `esm-delegate` 派生副本完成 UTF-8 BOM manifest + `html_mode="dom"` 的 `v1→v2` 热更新，原 `Folo.exe` 与 `app.asar` SHA-256 零变动 | [M-003 实证报告](../validation/m3-commercial-cli.md) |
| `QQ`（Windows `x64`，`9.9.37-54395`，`QQNT.dll`） | `injectra.exe --machine session attach-v8 --bootstrap-output` → `dev` | `windows-v8-attach`（`hooks=3`）直接承接 `dev` 完成 `v1→v2` 热更新，替代原 `T-044` 实验脚本与跨机控制端 | [M-003 实证报告](../validation/m3-commercial-cli.md) |
| `Douyin`（Windows `ia32` / `pe-x86`） | `injectra.exe --machine inspect-app` / `launch-plan` | 准确选定根 `douyin.exe` 并识别 `pe-x86` 与 `app.asar`（只读诊断核对） | [M-003 实证报告](../validation/m3-commercial-cli.md) |
| `notepad.exe`（Windows）/ `Quark.app`（macOS） | `injectra --machine inspect-app` | 确定性返回 `Unsupported`（退出码 `3`，`NotExecuted`），不做品牌特判 | [M-003 实证报告](../validation/m3-commercial-cli.md) |

## M-005 Windows 大规模正式 CLI 普查摘要（2026-12-14，T-098）

针对 Lenovo Windows（`DESKTOP-F4B6E6C`，`x64`，`e65b0d7` / 含 `3697fd8` 三项通用修复）全程使用 `injectra.exe --machine` 在交互桌面隔离会话完成两波 **65** 项桌面应用实测盘点（不干扰既有用户运行进程与系统驻留服务），详表见 [M-005 Windows 普查报告](../validation/m5-windows-census.md)（[T-098](../TODO.md#t-098)）：

| 普查波次与范围 | 正式 CLI 完整通过 | 部分/其余可测阶段 | 保留或未安装（不外推失败） | 重点新增验证范围与缺口 |
| --- | --- | --- | --- | --- |
| Wave 1 存量普查（`45` 项；含 `3697fd8` 后复测） | **19 / 29** 非保留可测项 | `Figma` V8 零胶水附着通过；`4` 项 `cdp-no-page`；`2` 项 `native-pre-webview`；`2` 项 `exited-before-cdp`；`1` 项 `inspect-unsupported` | `16` 项只读保留（`6` 项保护服务/系统件 + `10` 项用户活跃应用） | `DOMContentLoaded` 等待与静态 WebView2 UTF-16LE 标记解锁 `Quark`、`TraeSoloCN`、`Xmind`、`CockpitTools`、`CodexSwitcher` |
| Wave 2 `winget` 多引擎扩展（`20` 项候选） | **8 / 12** 已装项 | `1` 项 `partial-formal-cli`（`Hoppscotch` 首屏跳转）；`1` 项 `apply-failed`（`LibreWolf` `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1`）；`1` 项 `native-pre-webview`（`Telegram`）；`1` 项 `inspect-unsupported`（`Zed`） | `8` 项安装阶段失败（`7` 项 GitHub/CDN 大包 300s 超时，`Spotify` 管理员上下文拒绝） | 首次实证 `ZenBrowser`（Windows `gecko-bidi`）与 `Yaak`/`Pot`/`Readest`/`CCSwitch`/`VSCode`/`CherryStudio`/`Notesnook`；明确 [T-099](../TODO.md#t-099) 跨导航预载需求 |

## M-004 面向 Agent 自动发现、嵌套帧树与 `gecko-bidi` 实证闭环（2026-12-14）

本节记录 M-004（[收口归档](../archive/T-096.md#m-004)）在 macOS `arm64` 与 Lenovo Windows `x64` 上的双端实测证据，不与 `T-088` 或历史批次混合计数：

| 验证方向与对象 | 平台 / 路线 | 已实测结果（macOS & Windows） | 边界与补充说明 |
| --- | --- | --- | --- |
| `T-094` Agent 进程发现、零胶水 `attach-v8` 与受控启动 | macOS `arm64`（`t094-macos-0L3T3F`）；Windows `x64`（`win-m4-PnqaXO`、`win-formal-qlBAW9`） | macOS Electron `45.2.1` 验证 `session discover`（`not_running` → `web_ready_cdp`，`auxiliary_count: 3`）与 `session launch --route cdp` / 冲突拒绝；Windows `x64` 验证 `D:\exe\QQ` 自动发现 `QQNT.dll`、零 PID/EXE/模块名 `attach-v8 --app`、多主实例拒绝（`InvalidInput`/`NotExecuted` 退出码 `3` 列出候选 PID）、`--pid` 精准附着与 Electron `launch`/`discover`（`auxiliary_count: 3`） | 多主实例默认拒收不猜选；仅终止脚本自有测试 PID，不干扰用户既有进程 |
| `T-095` 嵌套帧树隔离执行 | macOS `arm64`（`electron-BmaqPv`、`preparation-fixtures-EMwrDn` 5/5、`make test-frida` 39/39）；Windows `x64`（`win-m4-PnqaXO`、`win-formal-qlBAW9`） | 双端 Electron 同源 `iframe` 与跨源 `OOPIF` 完成隔离 `apply`/`list`/`eval`/`remove`，父帧 `0` 残留，缺失子帧报 `TargetNotFound`/`NotExecuted`；Windows `prepare`/`dev` 四布局及 Bootstrap 子帧契约全绿 | 仅在显式 `--include-frames` 暴露子帧，默认 `targets` 与单窗 `dev` 保持兼容 |
| `T-096` 通用二进制覆盖与 `gecko-bidi` | macOS `arm64`（`Quark.app`、`Firefox 160.0` `firefox-bidi-llLCAR`）；Windows `x64`（`Quark`、`Firefox 160.0.1` `win-m4-PnqaXO`） | 双端 `inspect-app` 识别 `Quark`/`Firefox` 及 `.jsc`/`WebView2` `reason_codes`/`suggested_routes`；正式 CLI `--backend gecko-bidi` 在 macOS Firefox `160.0` 与 Windows Firefox `160.0.1`（SSH 无桌面会话 `--headless`）均通过 `--include-frames` 子帧 `html_mode="dom"` 全链路及 `Drop` 自动 `session.end` | Windows 非交互 SSH 会话无 D3D11 桌面合成器时须传 `--headless`，完整桌面渲染另见交互会话验证 |

## Windows复验（历史批次：T-043 / T-044）

[首轮清单](../validation/windows-apps.md) · [九项复验](../validation/windows-retries.md)。该历史批次（2026-11-12/13）累计 35/38 取得页面证据，尚余 3 款（优酷、百度网盘、企业微信）；该批次包含 Windows 原生 CLI/CDP、Gecko 测试客户端和早期实验 Bootstrap/V8 等不同口径，原始计数与行记录保持不变。后续已由正式 CLI 替代并实测的代表样本（如 `Devin`/`Quark` 的 `html_mode="dom"`、`Folo` 的正式 `prepare`/`dev` 与 `QQ` 的正式 `session attach-v8` → `dev`）见上方 `2026-11-27` 独立分节。Windows 目标与控制端平台分开记录。

[Windows豆包双插件应用](doubao.md#windows-plugins)：本机CLI分别应用快捷窗口主题与论文插件；主题色值已核对，论文等待PDF，不外推PDF布局适配。

## CLI pre-runtime dev（2026-11-12）

[完整条件与证据](../validation/cli-dev.md)。同一通用准备器支持Electron明文CommonJS目录/ASAR，CLI监听页面增量，不按品牌分支。

| 对象 | 路线 | 结果 |
| --- | --- | --- |
| 自有Electron目录/ASAR | prepare→Bootstrap→共享runtime | 两类通过；包含多窗口隔离与免重打包检查 |
| Claude4.23118.1 | 同上，isolated派生副本 | 真实本地壳页面两版HTML/CSS/JS及清理通过；不包含远端聊天，console事件未取得 |
| QQ6.9.86 | 同上，shared配置 | T-042已通过真实主页面两版JS/HTML/CSS和清理；修复嵌套ASAR/框架元数据覆盖，原归档不改；[新证据](../validation/qq-cli-dev.md)。T-040当次拒绝保留为历史 |

## T-017新增宿主证据（已合入本地main，2026-11-10）

权威实现与阶段状态见[Mac交付](../macos-delivery.md)。以下为独立官方测试宿主，不冒充此前企业微信、微信开发者工具等真实应用的成功。

| 引擎/宿主 | 平台/版本 | 路线 | 本轮结果 |
|---|---|---|---|
| CEF官方cefclient | macOS arm64 / CEF156.0.26 / Chromium156.0.8078.88 | CDP | 主页面共享合同通过，run cef-qdvrcqtq |
| NW.js官方SDK宿主 | macOS arm64 / 0.119.2 | CDP | 主页面共享合同通过，run nwjs-ypuq07xm |
| Electron独立fixture | macOS arm64 / 36.4.0 | Gadget | 正式CLI及控制端退出清理通过，run gadget-electron-c5qkiq_k |
| 抖音现有隔离实例 | macOS arm64 / 8.7.0 | Gadget | 正式后端及CLI通过；不改写旧探针run |
| WKWebView独立Swift宿主 | macOS arm64 / 系统WebKit | Gadget→原生页面API | 双页合同、CLI和控制端退出清理通过，run webkit-lg0f0zoc |
| Codex Switcher真实Tauri应用 | macOS arm64 / 0.2.11 | Gadget→WKWebView | 明确授权的空目录实例主页面合同与CLI通过，托盘未污染；测试实例已退出 |

## T-021 Gecko专项证据（已合入本地main，验收于2026-11-10）

| 引擎/宿主 | 平台/版本 | 路线 | 结果与范围 |
|---|---|---|---|
| Gecko / 官方Firefox | macOS26.5.1、arm64主机 / Firefox160.0 | WebDriver BiDi测试客户端 + 唯一Web runtime | 15项真实页面检查通过，run firefox-bidi-Js5cnC；正式CLI尚无BiDi后端，CDP发现返回404；[详情与失败记录](../gecko-validation.md) |

这条证据按引擎/路线新增，不回填原普查计数，也不外推Thunderbird或其他平台；当前集成状态以[T-023](../TODO.md#t-023)为准。

## T-022 Thunderbird专项证据（已合入本地main，验收于2026-11-10）

| 引擎/宿主 | 平台/版本 | 路线 | 结果与限制 |
|---|---|---|---|
| Gecko / Thunderbird | macOS26.5.1、arm64主机 / 159.0 | Marionette + Thunderbird宿主枚举 + Gecko调试执行接口 | 已安装；内容页JS/CSS/HTML通过；主界面JS/CSS及DOM控件通过；主界面HTML按钮字符串未通过，整组partial；BiDi会话可建但不枚举其标签页。正式CLI尚未适配。[实测](../thunderbird-validation.md) |

## T-024 Thunderbird HTML补充验证（2026-11-11）

| 平台/版本 | 新路线与结果 | 仍保留的限制 |
|---|---|---|
| macOS arm64 / Thunderbird159.0 | 测试用DOMParser→importNode装配主界面HTML；37项实机检查通过（最终run thunderbird-gecko-DxFYST）；[验收](../validation/thunderbird-html.md) | 原runtime.html仍partial（默认合同复测fjBUxN），BiDi仍不枚举标签页；不是正式CLI能力，也不代表任意HTML/插件兼容 |

## T-025 抖音原生Interceptor验证（2026-11-11）

| 平台/版本 | 新路线 | 结果 |
|---|---|---|
| macOS / 抖音8.7.0原包 / Frida17.25.2 | 外部attach→Interceptor；Gadget optional→Interceptor | 未通过：前者PermissionDenied；后者在监听建立前被CODESIGNING/Invalid Page终止。Hook未进入；自有调试进程对照通过不计作抖音支持。[证据](douyin-native-hook.md) |

## T-026 抖音Objective-C分派Hook验证（2026-11-11）

| 平台/版本 | 新路线 | 结果与边界 |
|---|---|---|
| macOS arm64 / 抖音8.7.0原包 / Frida17.25.2 | Gadget required → Objective-C方法IMP替换 | 自有测试对象的两次回调、原结果保持、恢复及卸载通过；原包签名有效。未验证抖音业务方法、任意C/C++函数；不是正式CLI能力，不覆盖T-025的Interceptor限制。[证据](douyin-objc-hook.md) |

## T-027 抖音Interceptor授权重试（2026-11-11）

| 平台/版本 | 复测结果 | 证据边界 |
|---|---|---|
| macOS / 抖音8.7.0原包 / Frida17.25.2 | 外部attach两次仍PermissionDenied，首次用户确认无授权窗口；Gadget optional再次CODESIGNING/Invalid Page | 新的自有可调试进程外部attach→Interceptor通过，补齐旧对照缺口；不证明抖音原包支持，未改系统保护或应用签名。[复测](douyin-hook-auth-retry.md) |

## T-028 抖音真实宿主方法Hook（2026-11-11）

| 平台/版本 | 路线与实测 | 边界 |
|---|---|---|
| macOS arm64 / 抖音8.7.0原包 / Frida17.25.2 | Gadget required → AtomApplication.sendEvent:方法分派Hook；30秒无窗口操作复测360/360、最终默认命令147/147原调用完成，恢复/卸载通过 | 真实Electron宿主方法，未创建测试对象；不证明业务逻辑、任意原生函数或Interceptor支持。[证据](douyin-host-hook.md) |

## T-032 十款应用顺序验证（2026-11-11）

本批应用逐一尝试的最新结果见[详细证据](../validation/macos-ten-apps.md)，整体尝试已完成，五款已测页面通过、五款接入未完成，见[T-032](../TODO.md#t-032)。旧普查行保持历史口径。

| 应用/版本 | 结果 | 实测范围或接入缺口 |
|---|---|---|
| 阿里云盘6.8.0 | 未取得页面 | 两次CDP启动进程提前退出，无调试对照保持运行；不以此推断所有版本 |
| 阿里云盘6.9.3 | 未取得页面 | 获退出授权后补测：Node入口未出现且开关关闭，CDP监听后进程退出0；未执行载荷，普通窗口已恢复 |
| 百度网盘8.2.7 | 通过已测页面 | core.asar/index.html，CSS/HTML/JS、点击、更新与清理 |
| 企业微信5.0.9 | 未取得页面 | CEF renderer已启动；指定及其他实际监听端口未返回CDP页面 |
| 千问5.1.7.296 | 通过已测页面 | chrome://newtab完整合同；新增包内日志已备份移出，签名复核恢复 |
| Anytype0.55.4 | 通过已测页面 | dist/tabs.html宿主标签页合同；未外推全部内容页 |
| Claude4.23118.1 | 接入被应用拒绝 | 明确拒绝调试参数启动；原用户实例保留 |
| Xmind24.01.13311 | 通过已测页面 | 新profile欢迎页合同，原用户文档实例保留 |
| 腾讯视频2.164.0 | 未取得页面 | Web视图已运行；指定及其他实际监听端口未返回CDP页面 |
| 网易云音乐3.1.5 | 通过已测页面 | orpheus://orpheus/app.html合同；不外推登录或播放业务 |
| QQ6.9.86 | 未取得页面 | 原实例端口非CDP、attach拒绝；获准退出后CDP/Node启动均未取得目标，已重新打开普通QQ窗口 |

## T-033 阿里云盘Frida验证（2026-11-11）

| 应用/版本 | 路线 | 实测结果与范围 |
|---|---|---|
| 阿里云盘6.9.3 / macOS arm64 | Gadget required启动；直接Frida attach | Gadget监听及身份回执未建立；直接附加PermissionDenied；未进入Hook或页面代码。原包库验证开启等条件已读回，未改保护；测试实例结束，普通窗口恢复。[证据](adrive-frida.md) |

## 历史应用矩阵

pre-runtime后续探索：[T-034阿里云盘入口核查](adrive-preruntime.md)。初次静态核查阶段只有内部preload/组件清单等静态证据，尚无可确认的外部早期加载入口，该阶段不计作新注入成功或新实机run。

T-034继续的[启动条件复核](adrive-startup.md)累计4次无载荷观察：隔离HOME下监听持续但HTTP超时，后续采样见钥匙串授权等待；正常HOME下CDP得到空列表后退出，普通启动持续运行。用户解锁后新CDP测试约0.7秒退出，未取得页面；实际菜单/偏好设置未见调试入口，普通首页已恢复。钥匙串提示状态及退出根因仍未确认，不计注入成功。

T-035新增[独立测试副本资源补丁](adrive-resource-patch.md)：阿里6.9.3真实本地登录壳页面通过共享runtime的JS/CSS/HTML标记与按钮回执。条件为资源重打包、更新ASAR完整性、本地ad-hoc签名允许库加载、测试钥匙串和独立目录；不等于原包CDP/Hook支持，未登录或验证账号业务。原普通首页已恢复。

T-038按[QQ → 腾讯视频 → Claude资源补丁](three-app-resource-patch.md)尝试：QQ取得页面执行/交互证据，但旧条件共享账号，新身份隔离启动失败；腾讯视频当前本地动画候选0回执；Claude本地窗口壳页面通过（更新Framework摘要、测试签名等条件），远端登录内容未注入。原会话保留，不更改上方原包runtime失败记录。

用户随后确认QQ共享数据可接受，[T-039粉/紫主题](qq-pastel-preview.md)已通过真实主窗口切换、原样恢复与色值核对，窗口保留；实际主题和选择器归独立插件库，不作为Injectra新后端或账号隔离能力。

| 应用 | 平台 | 应用版本 | 宿主／运行时 | 内核／协议实测值 | 接入路线与条件 | 当前验证状态与范围 | 证据／代码入口 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 豆包 | macOS | 2.33.5 | 定制 Chromium（非标准Electron） | Chrome/147.0.7727.149 | CDP；完全退出后携带回环参数启动 | 通过（产品CLI，历史实测）；真实chat页CSS/HTML/JS、点击、更新、remove通过；独立论文/主题插件另有应用成果，不并入普查次数 | [豆包实测](doubao.md) |
| 豆包 | macOS | 2.34.6 | 定制 Chromium | Chrome/147.0.7727.149 | 现有CDP入口 | 仅入口可达；此版本未复验注入；普查仅查入口；不能据此否认同软件2.33.5已通过；见该版本独立记录 | [普查](macos-cdp-survey.md) |
| 抖音 | macOS | 8.7.0 | Electron 36.4.0-rs.33.release.pgo.0 / V8 13.6.233.8-electron.0 | Chromium 136.0.7103.59 | Gadget 17.25.2（QJS）→libuv/V8→原Node→页面 | 通过（独立探针，非CDP）；真实精选页可见、点击读回0→1及13项受控检查通过；参考源码已归档，Rust CLI未装配Frida后端；后续计数不满足的复验另存 | [实测/限制](douyin-gadget.md) · [代码](../../references/apps/douyin/gadget-v8/README.md) |
| 抖音 | macOS | 7.9.0 | Electron / Chromium | 版本未实测 | CDP尝试 | 历史：此路线未取得CDP页面；7.9.0普通CDP/Node调试参数未达；不替代8.7.0 Gadget新路线成功 | [CDP排查](macos-cdp-followup.md) |
| 抖音 | macOS | 7.9.0 | Electron / V8（完整版本未记录） | Chromium版本未实测 | 外部Frida直接attach | 历史：附加被权限拒绝；主进程和一个renderer PermissionDenied；不能外推Gadget不可用 | [版本及路线记录](douyin-gadget.md) |
| Figma | macOS | 126.5.6 | Electron 41.7.0 / Chromium | Chrome/146.0.7680.216 | CDP；独立配置＋FIGMA_TEST=1 | 部分通过（产品CLI）；外壳shell.html注入和首次点击通过；登录后编辑器及完整更新/remove未验；网络需单独核对 | [实测](figma.md) · [参考代码](../../references/apps/figma/cdp/README.md) |
| WorkBuddy | macOS | 5.9.3 | Electron / Chromium | Chrome/138.0.7204.251 | CDP；宿主配置/用户目录覆盖 | 通过（产品CLI）；独立宿主目录核对后，基线载荷整组通过；旧隔离未确认已由新尝试补齐 | [后续实测](macos-cdp-followup.md) · [参考代码](../../references/apps/workbuddy/cdp/README.md) |
| 优酷 | macOS | 9.2.73 | Electron / Chromium | Chrome/93.0.4577.82 | CDP；自身沙箱容器内新profile | 通过（产品CLI）；容器内profile下基线整组通过；不代表全部宿主状态隔离 | [后续实测](macos-cdp-followup.md) · [参考代码](../../references/apps/youku/cdp/README.md) |
| 阿里云盘 | macOS | 6.8.0 | Electron / Chromium | 版本未实测 | 未验证 | 未验证；同步/网盘客户端；未确认独立账号及数据目录，不启动后台同步 | [普查](macos-cdp-survey.md) |
| 百度网盘 | macOS | 8.2.7 | Electron / Chromium | 版本未实测 | 未验证 | 未验证；同步/下载客户端；未确认独立账号及数据目录，不启动后台同步 | [普查](macos-cdp-survey.md) |
| 哔哩哔哩 | macOS | 1.14.2 | Electron / Chromium | Chrome/108.0.5359.215 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| 企业微信 | macOS | 5.0.9 | CEF组件 / Chromium（主界面性质另核） | 版本未实测 | 未验证 | 未验证；带CEF；未确认独立用户数据与调试入口，不接入现有账号 | [普查](macos-cdp-survey.md) |
| 千问 | macOS | 5.1.5.293 | 定制 Chromium | 版本未实测 | 未验证 | 未验证；定制Chromium应用正在运行；不重启或改写现有配置 | [普查](macos-cdp-survey.md) |
| 腾讯视频 | macOS | 2.164.0 | CEF组件 / Chromium（主界面性质另核） | 版本未实测 | 未验证 | 未验证；带CEF；缺少已确认的隔离启动及CDP入口配置，未启动 | [普查](macos-cdp-survey.md) |
| 网易云音乐 | macOS | 3.1.5 | CEF组件 / Chromium（主界面性质另核） | 版本未实测 | 未验证 | 未验证；带CEF；缺少已确认的隔离启动及CDP入口配置，未启动 | [普查](macos-cdp-survey.md) |
| 微信开发者工具 | macOS | 1.06.2412050 | NW.js / Chromium | 版本未实测 | CDP尝试 | 未取得页面；按用户要求跳过；原主进程约1秒正常退出；不据此判NW.js不支持CDP | [勘误](macos-cdp-followup.md) |
| Antigravity | macOS | 2.24.0 | Electron / Chromium | Chrome/152.0.7977.78 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Anytype | macOS | 0.55.4 | Electron / Chromium | 版本未实测 | 未验证 | 未验证；已运行；本轮不重启，尚未确认可并行隔离的接入方式 | [普查](macos-cdp-survey.md) |
| Clash Verge Rev | macOS | 未记录 | Tauri / WKWebView | WebKit（版本未测） | 尚未验证WebKit接入 | 未验证；非CDP样本；仅运行时路线分类，不计作Chromium/CDP失败；未核对其他平台版本 | [分类依据](macos-cdp-survey.md) |
| Claude | macOS | 4.4212.0 | Electron / Chromium | 版本未实测 | 未验证 | 未验证；已运行；本轮不重启，未新增调试入口 | [普查](macos-cdp-survey.md) |
| CocosCreator | macOS | 3.8.8 | Electron / Chromium | 版本未实测 | CDP尝试 | 已有调试服务日志，未取得可用page；旧日志有DevTools listening；窗口/目标更替原因未确认，不再写“未开放CDP” | [勘误](macos-cdp-followup.md) |
| CocosDashboard | macOS | 2.2.1 | Electron / Chromium | Chrome/126.0.6478.185 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Cursor | macOS | 3.7.36 | Electron / Chromium | Chrome/142.0.7444.265 | CDP | 通过（产品CLI）；JS构造DOM整组通过；HTML字符串受Trusted Types限制 | [普查](macos-cdp-survey.md) |
| Deskreen | macOS | 2.0.4 | Electron / Chromium | 版本未实测 | 未验证 | 未验证；屏幕共享服务启动副作用不纳入仅UI注入测试 | [普查](macos-cdp-survey.md) |
| Devin | macOS | 3.10.35 | Electron / Chromium | Chrome/148.0.7778.97 | CDP | 通过（产品CLI）；JS构造DOM整组通过；HTML字符串受Trusted Types限制 | [普查](macos-cdp-survey.md) |
| draw.io | macOS | 30.3.14 | Electron / Chromium | Chrome/148.0.7778.280 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| EasyConnect | macOS | 7.6.7 | Electron / Chromium | 版本未实测 | 未验证 | 未验证；VPN/网络服务启动副作用不纳入仅UI注入测试 | [普查](macos-cdp-survey.md) |
| FlowUs | macOS | 1.2.1 | Electron / Chromium | Chrome/108.0.5359.179 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Follow | macOS | 0.3.3-beta.0 | Electron / Chromium | Chrome/130.0.6723.118 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Google Chrome | macOS | 156.0.8078.80 | Chromium 浏览器 | Chrome/156.0.8078.80 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Logseq | macOS | 0.10.15 | Electron / Chromium | Chrome/140.0.7339.240 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Manus | macOS | 1.7.7 | Electron / Chromium | Chrome/148.0.7778.280 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Microsoft Edge | macOS | 156.0.4314.58 | Chromium 浏览器 | Edg/156.0.4314.58（协议值；Chromium具体号未另测） | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Mockitt | macOS | 1.3.6 | Electron / Chromium | Chrome/108.0.5359.215 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Notion | macOS | 7.35.0 | Electron / Chromium | Chrome/150.0.7871.250 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| OBS Studio | macOS | 32.2.2 | CEF组件 / Chromium（主界面性质另核） | 版本未实测 | 未验证 | 未验证；CEF是嵌入浏览器组件，主UI并非纯Web；未新增宿主调试设置 | [普查](macos-cdp-survey.md) |
| QQ | macOS | 6.9.86 | QQNT / Electron 37.1.0 / Chromium | 版本未实测 | 未验证 | 未验证；QQNT框架确认Electron37.1.0；现有候选端口未发现CDP列表，不重启 | [普查](macos-cdp-survey.md) |
| Quark | macOS | 7.1.2.956 | 定制 Chromium | Chrome/144.0.7559.86 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Super Productivity | macOS | 16.5.3 | Electron / Chromium | Chrome/138.0.7204.251 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Trae | macOS | 3.5.73 | Electron / Chromium | Chrome/142.0.7444.235 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Trae CN | macOS | 3.4.11 | Electron / Chromium | Chrome/142.0.7444.235 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| TRAE SOLO CN | macOS | 0.1.19 | Electron / Chromium | Chrome/142.0.7444.235 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |
| Xmind | macOS | 24.01.13311 | Electron / Chromium | 版本未实测 | 未验证 | 未验证；已运行且有用户文档；保留现有实例 | [普查](macos-cdp-survey.md) |
| ZCode | macOS | 3.1.0 | Electron / Chromium | Chrome/146.0.7680.80 | CDP | 通过（产品CLI）；CSS/HTML/JS、点击、同ID更新及remove整组通过 | [普查](macos-cdp-survey.md) |

### 2026-12-14 运行期生命周期与文档预载补充验证（M-005 / T-099）

在统一补齐 `web/runtime.js` `waitMs`、`session wait`、`targets --wait-ms`、`preload`（CDP `Page.addScriptToEvaluateOnNewDocument` + `Target.setAutoAttach` / Gecko BiDi `script.addPreloadScript` + `session.subscribe`）、`MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1` 与 UTF-16LE `DevToolsActivePort` 扫描后（基线提交 `a22ad9c` / `c98d088`），完成 macOS 与联想 Windows 双端正式 CLI 实测；详细运行记录归档于 [T-099 归档](../archive/T-099.md#t-099)。

- **macOS 基线**：`make check`、`make test-frida`（39/39）、`make test-windows-format`（7/7）与 `make test-electron`（Electron 45.2.1，18/18）全部通过；实机 `verify_t099_macos.mjs` 在受控 Electron 45.2.1（`waitStage=web_ready_cdp`、`preload` 跨导航 2 次、移除预载后新页无残留）与 Firefox 160.0（`inspect-app` 输出 `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1`、`preload` 跨导航 1 次、退出移除后新页无残留）双通过。
- **Windows `inspect-app` 只读识别复核**：`Google Chrome`（`C:\Program Files\Google\Chrome`）与 `Doubao`（`AppData\Local\Doubao`）目录均可正确识别为 `engine: "chromium"`、`host_family: "custom-chromium"` 并检出 `chrome.dll` / `Doubao.dll` 与 `chromium-devtools-markers`（当前已知边界：`Doubao` 的目录启发式 `executable` 选中了 `User Data\update_data\update.exe`，需后续细化可执行文件选择优先级）。
- **Windows Tauri / WebView2 首屏切换与重加载预载（`Hoppscotch`）**：在 `about:blank` 闪屏窗口约 2 秒销毁瞬间可按契约返回 `Certainty::Unknown`（退出码 `5`、不自动重放）；针对正式主目标 `http://app.hoppscotch/` 执行 `preload` 通过重加载跨文档保活与双 Worker `Target.setAutoAttach`（`auto_attached=2`, `navigations=1`, `removed_preload=true`），后续 `list`/`eval`/`remove` 全通。
- **Windows Gecko BiDi 系统页与跨导航预载（`LibreWolf` 与 `Zen Browser`）**：`LibreWolf` 经 `launch-plan`（含 `MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1`）在特权页 `about:home` 完成 `apply`/`list`/`eval`/`remove` 全链路通过；由于 `LibreWolf` 策略阻断由 `about:home`/`about:blank` 经页面脚本外跳回环 HTTP，且冷启直带 HTTP URL 会令 `session.new` 超过 10 秒超时，跨导航 `preload`（`page1?auto=1` → `page2` → `page3`）在 Windows Gecko 对照载体 `Zen Browser`（`zen.exe`）完成实机全通（`navigations=1`, `removed_preload=true`，退出后 `page3` 零残留）。
- **Windows Chromium 阶段等待与跨导航预载（`Quark`）**：在 `Quark`（`D:\exe\Quark\7.6.0.1089\quark.exe`）通过 `session wait --stage web-ready-cdp` → `targets --wait-ms` → `preload` 从 `chrome://new-tab-page/` 跨导航至本地 `/page2` 并校验交互与移除全通过。

### 2026-12-14 Windows 免重启 WebView2 组件桥接与 M-005 闭环回归（T-100 / M-005）

依据隔离探针 `P-001`（`Injectra--probe--windows-component-bridge`）与 [D-019](../DECISIONS.md#d-019) 结论，完成 Stage 1 两项核心修复（`b411481`）及 `crates/webview2` 正式入核（`1e29bbe`），并通过 macOS 与联想 Windows（`DESKTOP-F4B6E6C`）双端验收；详细执行记录与未覆盖边界归档于 [T-100 归档](../archive/T-100.md#t-100)。

- **两项前置核心收口（`b411481`）**：`gecko-bidi` `BidiConnection::open_with_timeout` 在 `session.new` 超时路径按 `Drop` 尽量发送 `session.end`（4/4 单测通过）；`platform-windows::select_executable` 优先主运行时目录可执行文件，避让 `User Data` 子目录更新程序（7/7 单测通过，联想 Windows 只读 `inspect-app --app "%LOCALAPPDATA%\Doubao"` 选中 `Application\Doubao.exe`）。
- **Windows CEF 创建后免重启路线正式定界（`P-001` Track C）**：审计 6 份实装 `libcef.dll`（`LeAppStore`、`Ready For Assistant` x64 `211`；`PCManager`、`BaiduNetdisk` x86 `212`；`CloudMusic` x64 `200`；`WeCom` x86 `207`），全部依赖版本耦合 `cef_api_hash` / `cef_version_info` 且任意全局后枚举导出为 `false`，按 [D-019](../DECISIONS.md#d-019) 明确拒绝将其作为通用免重启后接入后端。
- **Windows WebView2 COM 免重启正式后端实测（`1e29bbe`，`--backend webview2 --app|--pid`）**：在不传递调试参数且未发现任何 CDP 端口（`discover_stage: "web_engine_loaded"`, `cdp_ports: []`）的运行中 `pot.exe`（2 个视图：`https://tauri.localhost/daemon.html`、`https://tauri.localhost/`）与 `hoppscotch-desktop.exe`（`http://app.hoppscotch/`）上，正式 CLI 全部通过 `targets` / `apply` / `list` / `eval` / 同 ID 更新 / 失配目标拒绝（`TargetNotFound`、`NotExecuted`、退出码 `3`）/ `remove` / 清空校验与宿主存活验证（`host_alive_after: true`），全程零遗留进程与任务。当前 `webview2` 仅声明 `PAGE_EVALUATE`（Windows x64）；另外 [T-098](../TODO.md#t-098) 中需人工交互登录的应用（如 `BaiduNetdisk`、`WeCom`、`Telegram`、`CocosCreator` 等）未纳入无人值守自动复测，后续按用户配合登录按需复核。

## 统计与更新

历史应用矩阵保留44个版本/路线组合、41个应用名（不含上述新增分节）：原40候选全部保留，补入豆包2.33.5、抖音7.9直接附加、抖音8.7 Gadget及一项WebKit路线分类。此计数是总表覆盖范围，不是新增实测次数或总体成功率。

原普查40候选、26款启动、31次尝试、20款完整通过仍只属于原run；后续WorkBuddy/优酷、Figma、抖音和豆包历史证据不回填该run。不同验证范围不合成一个“全平台通过率”。

新增结果只更新本表中对应组合，新增平台/版本/路线则新增行，记录日期、条件及证据链接。原始run、失败工件和逐次CSV保持原样；已完成报告只从本表证据列进入。

### 证据保留入口

[豆包](doubao.md) · [原普查及逐次清单](macos-cdp-survey.md) · [后续排查](macos-cdp-followup.md) · [Figma](figma.md) · [抖音Gadget](douyin-gadget.md)。

[产品边界](../requirements.md) · [参考源码与分组统计](../../references/README.md)。实际论文/主题Web插件属于独立插件项目，不与注入接入代码或兼容性尝试混算。
