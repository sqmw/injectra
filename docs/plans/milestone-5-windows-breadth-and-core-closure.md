# 第五个里程碑规划：Windows 大规模实测普查与通用核心补全收口（M-005）

权威状态与验收见[M-005](../TODO.md#m-005)，长期边界决策见[D-018](../DECISIONS.md#d-018)、[D-017](../DECISIONS.md#d-017)与[D-010](../DECISIONS.md#d-010)。本文件记录核心优先校准、三阶段演进目标与实证边界，不重复维护第二份任务状态。

## 优先级校准：以大规模真实软件实测驱动通用核心完善

- **承接基线**：[M-004](../TODO.md#m-004)（`milestone/agent-discovery-frames-and-gecko-bidi`）已在 macOS 与 Lenovo Windows 夹具/代表样本上闭环验证 Agent 零胶水发现、嵌套帧树、通用二进制识别与 `gecko-bidi` 正式后端。
- **2026-12-14 用户校准原则**：
  1. **暂缓非核心业务与生态包装层**：独立 `Agent Skill / MCP` 封装、UI 扩展层与论文修订等外围事务全部后置，本里程碑集中把底座的**通用、一般化注入能力**开发扎实并验证彻底。
  2. **Windows 全量实测优先**：先在联想 Windows 端针对**全部存量已安装应用**＋**新装多引擎代表桌面应用**（Electron、Tauri/WebView2、CEF、Gecko 等），严格使用正式 CLI（`inspect-app`、`session discover`、`session launch`/`attach-v8`、`targets --include-frames`、`apply html_mode="dom"`、`list`/`eval`/`remove`）开展大规模真实实测，明确区分“免登录直通”、“需用户辅助登录再测”与“真实底层引擎缺口”。
  3. **实测反馈直接驱动核心升级**：只为从真实普查中暴露出的 `O(1)` 跨宿主通用机制缺陷追加核心能力，严守不写单应用品牌硬编码与 [D-010](../DECISIONS.md#d-010) 策略计数约束。

## 三阶段演进路线

| 顺序 | 任务 | 核心产出 | 阶段验收边界 |
| --- | --- | --- | --- |
| 阶段 1 | [T-098](../TODO.md#t-098) | Windows 大规模 Web 桌面应用正式 CLI 实测普查（Wave 1 存量 + Wave 2 新装多引擎扩展） | 完成联想 Windows 全量存量应用只读盘点与非运行态隔离实测，识别需登录/退出保留项；经用户确认后安装并实测新增 Electron/Tauri-WebView2/CEF/Gecko/原生对照应用，产出真实通过率、失败分类与核心缺口清单。 |
| 阶段 2 | [T-099](../TODO.md#t-099) | 运行期动态生命周期与文档预载护航原语 | 面向 `native_pre_webview → web_ready` 延迟创建视图与跨导航重建失注场景，落地协议层有界等待与声明式文档初始化预载（CDP `Page.addScriptToEvaluateOnNewDocument` + `Target.setAutoAttach`、BiDi `script.addPreloadScript`），保持 `Unknown` 确定性边界不自动盲目重放。 |
| 阶段 3 | [T-100](../TODO.md#t-100) | Windows 免重启组件层通用桥接与 M-005 失败项复测闭环 | 先以探针验证 Windows 已运行进程宿主 WebView 组件层 ABI（`ICoreWebView2` / `libcef` 等）的 `O(1)` 复用可行性；按探针结论沉淀通用支持或明确切层边界，并在用户辅助登录与核心增强完成后对 M-005 首轮未通过/未测项完成复测与全量回归。 |
