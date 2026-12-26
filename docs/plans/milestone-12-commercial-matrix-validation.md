# M-012 · 双端全量商业应用 7 引擎 × 6 后端实测验证、Wave B 通用修复与使用手册收口

目标：承接 [M-011](../archive/T-156.md#m-011)（基线 `cb1bd37`）与 [D-032](../DECISIONS.md#d-032)（基于 `D1`–`D7` 共 7 轮 × 双 `Gemini Neon (XHigh)` 独立对抗评估收敛），在 macOS Apple Silicon（`arm64`）与联想 Windows x64（交互式 `Session 1`）上，针对全部 7 大主流桌面 Web-UI 引擎家族（`Electron`、`CustomChromium`、`CEF`/`JCEF`、`QtWebEngine`、`NW.js`、`WebView2`/`WKWebView`、`Gecko`）与全部 6 套 CLI 后端（`cdp`、`gecko-bidi`、`webview2`、`electron-gadget`、`webkit`、`bootstrap`）开展隔离全量实测（Wave A 冻结基线 + Wave B 有界 `O(1)` 通用修复与配对复验），彻底回收双端临时便携样本、交付面向人类与 AI Agent 的[使用指南与调用手册](../usage-and-agent-guide.md)，并产出瘦身可追溯的 M-012 验证归档。

## 方法论与不变量

- **空气隙分波口径**：Wave A 全程锁定在 `cb1bd37` 冻结二进制上执行并留存独立分母；Wave B（`30a59eb..f174d24`）仅接收通过 `Q1/Q2/Q3` 通用性试金石的 5 笔原子 `O(1)` 通用修复，严禁把 Wave B 转绿结果回填至 Wave A 分母，严禁改写历史验证批次（`m8-v1`、`m10-commercial`、`m11-pre-runtime`）。
- **便携暂存与零残留回收**：为避免本地存量限制验证广度，缺失引擎类别（`Tiny RDM`、`pot`、`GoldenDict-ng`、`TiddlyDesktop`、`DevToys 2.0`、`ONLYOFFICE`）统一通过免安装便携包暂存于外部缓存目录（不跑系统安装器），测后按 pre-flight 盘面与注册表/Preference 快照做 `Post − Pre` 精准卸载回收；绝不触碰或卸载用户既有应用与运行中基础设施。
- **架构与安全护栏**：维持 `19 crate` 拓扑、`injectra-core` 零依赖、`injectra-native`（[D-004](../DECISIONS.md#d-004)）纯契约冻结、`references/`（[D-006](../DECISIONS.md#d-006)）隔离、`crates/preparation/tools` `3/3`、`HostRecipe` v1 严格无状态、[D-010](../DECISIONS.md#d-010) `10/32` 与核心/测试零应用品牌硬编码。

## 三阶段任务拆解

| 阶段 | 任务 | 核心交付 | 独立验收口径 |
| --- | --- | --- | --- |
| Wave A | [T-157](../TODO.md#t-157) | 双端 pre-flight 快照 + 免安装便携样本补齐 + 冻结 `cb1bd37` 全量 7 引擎 × 6 后端商业应用实测（含 4-Control 独占解锁对照、Trusted Types/CSP 静默拦截对照、5/5 跨 3 框架 Windows WebView2 零 CDP + 空闲 0 附着 + D-030 遥测、macOS Hardened Runtime 5 组 OS 安全墙与负向对照） | 双端 Wave A JSONL 证据与二进制 SHA-256 完整落盘，完整识别并分型 6 项 `O(1)` 通用缺陷与真实宿主/OS 边界 |
| Wave B | [T-158](../TODO.md#t-158) | 经 `D7` 双 `Gemini Neon (XHigh)` 对抗评审后落地 5 笔原子 `O(1)` 通用修复（`30a59eb..f174d24`）：macOS Finder Alias 拒绝 + QtWebEngine 隔离环境变量、Windows 辅/安装包 exe 过滤 + Go/Wails UTF-8 静态 WebView2 检测、无 `<?xml?>` 声明 plist 容错、ASAR `append_rewrite` 结构校验与双端统一、Bootstrap `targets` 确定性排序 + `did-navigate` 存活修复 + `dev` 重绑 URL 守卫；随后执行双端全量 CI 合同与配对复验 | 双端 `clippy --lib -W unreachable_pub`（0 告警）、`make check` / `check-workspace.mjs`、`make test-frida`、`make test-preparation` / `windows-formal-smoke.mjs`（5/5）与零品牌字词门检全绿；双端 14 组配对复验逐项留证 |
| 收口 | [T-159](../TODO.md#t-159) | 双端临时便携样本精准卸载与 `Post − Pre` 零残留对账；交付[使用指南与 AI Agent 调用手册](../usage-and-agent-guide.md)并挂载到中英 README、`docs/README.md` 与 `docs/dev.md`；产出瘦身验证归档（`docs/validation/m12-commercial-matrix/`）、刷新[兼容性总表](../compatibility/current-matrix.md)顶部 M-012 独立分节并完成里程碑归档收口 | 双端 `Post − Pre` 确认 0 临时残留且既有应用/金丝雀文件 100% 未动；`make check`、`make doc-check` 与 `tracking_check.py --root .` 零告警全绿 |

<a id="m12-close"></a>
## 里程碑关闭条件

1. `T-157` 至 `T-159` 均验收关闭，Wave A 冻结分母与 Wave B 配对转绿严格分列，不篡改既有历史矩阵。
2. 全部 7 大主流桌面 Web-UI 引擎家族与 6 套 CLI 后端在双端均有可追溯的真实商业应用实测或显式 OS/宿主边界证明；[D-030](../DECISIONS.md#d-030) 两项门控遥测（`ready_when`、`P-002`）按实证保持 `HOLD`。
3. 双端临时便携样本、注册项、临时偏好与 Windows 定时任务 100% 清理并核对 `Post − Pre`；既有应用与用户登录凭据零损坏。
4. 使用指南与 AI Agent 提示词手册已合入主入口，代码与文档检查（`make check`、`tracking_check.py`）全绿，提交暂留本地 `main`。

相关：[任务入口](../TODO.md#m-012) · [D-032](../DECISIONS.md#d-032) · [M-012 双端矩阵报告](../validation/m12-commercial-matrix/README.md) · [勘误](../validation/m12-commercial-matrix/README.md#errata) · [使用指南与 AI Agent 调用手册](../usage-and-agent-guide.md) · [当前兼容性总表](../compatibility/current-matrix.md)。
