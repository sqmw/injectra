# 任务入口

当前权威来源为本地main。T-021/T-022原交付记录保留当时口径，后续接收状态以T-023为准；更早任务亦保留原验收事实。保留完整定义与证据，默认从[任务索引](tasks.md)按Task ID定向读取。

## 里程碑

<a id="m-012"></a>
### M-012 · 双端全量商业应用 7 引擎 × 6 后端实测验证、Wave B 通用修复与使用手册收口

```tracking-milestone
{
  "id": "M-012",
  "name": "双端全量商业应用 7 引擎 × 6 后端实测验证、Wave B 通用修复与使用手册收口",
  "status": "done",
  "goal": "按 D-032 在 macOS Apple Silicon 与联想 Windows x64（Session 1）上覆盖全部 7 大主流桌面 Web-UI 引擎家族与 6 套 CLI 后端开展隔离商业应用实测（Wave A 冻结 cb1bd37 + Wave B 5 笔原子 O(1) 通用修复与配对复验），彻底回收双端临时便携样本并交付面向人类与 AI Agent 的统一使用手册与瘦身矩阵归档。",
  "scope": "覆盖 T-157（Wave A 便携补齐与冻结 cb1bd37 全量 7 引擎商业实测及 D-030 遥测）、T-158（经 D7 双 Neon XHigh 评审的 5 笔原子 O(1) 通用修复 30a59eb..f174d24、双端 CI 合同与 14 组配对复验）、T-159（双端 Post-Pre 零残留回收、docs/usage-and-agent-guide.md 与瘦身归档收口）。保持 19 crate、injectra-core 零依赖、D-004/D-006 隔离、preparation/tools 3/3、D-010 10/32 与零应用品牌字词；D-030 门控保持 HOLD；Wave B 绝不回填 Wave A 分母。",
  "acceptance": "T-157 至 T-159 均验收关闭；7/7 主流引擎家族与 6/6 后端在双端留存可追溯实测或 OS/宿主真边界证据；双端 CI 合同与 clippy -W unreachable_pub 零告警；双端临时便携样本、偏好/注册表与定时任务按 Post-Pre 100% 回收且既有应用零损伤；使用手册已接入主文档路由且 make check 与 tracking_check.py 全绿。",
  "acceptance_evidence": [
    "T-157（Wave A 冻结 cb1bd37，Mac CLI c8fb5e8f... / Win CLI 92be995b...）：完成 7/7 引擎 × 6/6 后端全量实测，5/5 商业 Windows WebView2（Tauri/Wails/.NET Blazor）免 CDP + 6s 空闲 0 附着全通且 dom_iframe_count=0（D-030 续持 HOLD），Windows Claude 证实 4-Control 独占解锁，暴露 6 项通用缺陷。",
    "T-158（Wave B 30a59eb..f174d24，双端 archive SHA-256 bd195b71...，Mac CLI 3622cff9... / Win CLI b1ff87ac...）：5 笔原子 O(1) 通用修复零品牌字词，双端 clippy -W unreachable_pub 0 告警、make check / check-workspace.mjs（injectra-contracts-L8hJ0C）/ 5/5 准备验收全绿，14 组配对复验逐项留证（含 Mac Tiny RDM WKWebView 实时全通、抖音 4-Control 解锁、draw.io/Logseq 取消重载存活、Win Tiny RDM inspect+wv2 全通、Win QQ 确定性排序、GoldenDict/TiddlyDesktop/Chrome 零覆盖选主 exe）。",
    "T-159：macOS（/Applications 126/126、QA 42/42、3 金丝雀全存）与 Windows（8 定时任务清零、D:\\exe 50/50、profile 剩余差异 0）均通过 Post-Pre 零残留对账；交付 docs/usage-and-agent-guide.md 与 3 文件瘦身归档 docs/validation/m12-commercial-matrix/；make check 与 tracking_check.py 全绿。"
  ],
  "closure_ref": "archive/T-159.md#m-012"
}
```

[三阶段规划](plans/milestone-12-commercial-matrix-validation.md) · [关闭条件](plans/milestone-12-commercial-matrix-validation.md#m12-close) · [M-012 双端矩阵报告](validation/m12-commercial-matrix/README.md) · [勘误（T-160）](validation/m12-commercial-matrix/README.md#errata) · [使用指南与 AI Agent 调用手册](usage-and-agent-guide.md) · [收口归档](archive/T-159.md#m-012) · [D-032](DECISIONS.md#d-032) · [D-033](DECISIONS.md#d-033)。

> 勘误注记（2026-12-26，[T-160](archive/T-160.md#t-160)）：以上已提交终态 `M-012`/`T-157` JSON 块按不可变历史规则保留原文；实际活测为 5/6 后端（不含 `electron-gadget`）、Wave A 为 45 行，详见[勘误](validation/m12-commercial-matrix/README.md#errata)。

<a id="m-011"></a>
### M-011 · pre-runtime 通用化分层、Bootstrap 传输硬化与跨引擎零改包 DevTransport

```tracking-milestone
{
  "id": "M-011",
  "name": "pre-runtime 通用化分层、Bootstrap 传输硬化与跨引擎零改包 DevTransport",
  "status": "done",
  "goal": "按 D-031 分四阶段完成 pre-runtime 基线契约与安全修补、纯 Rust 宿主无关打包与准备管线分层、无状态 --backend bootstrap 统一控制面与 BootstrapHost 传输硬化，以及零改包跨引擎 DevTransport 泛化与双端实机闭环。",
  "scope": "覆盖 Stage 0（T-153）Anchor 0 建档与安全/契约基线修复、Stage 1（T-154）纯 Rust 4 阶段 preparation 管线与宿主无关 packaging/platform.py 重构、Stage 2（T-155）BootstrapHost 硬化/统一 --backend bootstrap/recipe run --artifact/opt-in dev --reapply-on-reload、Stage 3（T-156）跨引擎零改包 DevTransport 与双端终验归档。维持 19 crate、injectra-core 零依赖、injectra-preparation 与 injectra-hosts 隔离、preparation/tools <= 3、HostRecipe v1 无状态与 D-010 10/32；显式拒绝 NW.js 准备器、页面侧在线 page-bootstrap.js 与离线 static-embed；D-030 门控保持 HOLD。",
  "acceptance": "T-153 至 T-156 均验收关闭；macOS Apple Silicon 与联想 Windows x64 双端通过全工作区合同、clippy -W unreachable_pub、5/5 Electron 准备布局、无状态 --backend bootstrap、recipe run --artifact、跨引擎零改包 dev（Electron CDP 与 Firefox 160.0 gecko-bidi）及隔离商业样本配对实测（零残留），文档与追踪校验零告警。",
  "acceptance_evidence": [
    "Stage 0（T-153，9f730df）与 Stage 1（T-154，e610e21）完成 Anchor 0 建档、dev 哈希/Host+Origin 中间件/4 项契约对齐/NTFS ReadOnly Bug #8 修复/Windows 5/5 补齐/preparation/tools <= 3 机检，以及 642 行 prepare.mjs 退役与纯 Rust 4 阶段管线 + 宿主无关打包层重构。",
    "Stage 2（T-155，b6fa8b9）与 Stage 3（T-156，7c9aa8a + af68252）落地独立线程 BootstrapHost、确定性 public_id、401/503 快速唤醒、bootstrap.cjs 重入/断连修复、with_ctrl_c_flag 修复、统一 --backend bootstrap 与 pending.json 读写围栏、recipe run --artifact、opt-in --reapply-on-reload、DevTransport 跨引擎零改包 dev 与 Windows nested_asar 路径对称 canonicalize 修复。",
    "双端终验全绿零残留：macOS（af68252，make check / clippy -W unreachable_pub / test-electron 21/21 含运行态 CDP dev / test-recipe / test-preparation 5/5 + Stage 2 回归 / Firefox 160.0 gecko-bidi 运行态 dev / 商业 draw.io.app prepare 13762→5816 ms -57.7%）；联想 Windows x64（af68252 归档 SHA-256 40f099bf...，clippy 0 告警，check-workspace win32 x64，windows-formal-smoke 5/5，商业 drawio FAIL→4084 ms PASS，商业 Folo 12677→3650 ms -71.2%，Windows 运行态 CDP dev 全绿，WIN_ZERO_LEFTOVERS）。"
  ],
  "closure_ref": "archive/T-156.md#m-011"
}
```

[四阶段规划](plans/milestone-11-pre-runtime-generalization.md) · [关闭条件](plans/milestone-11-pre-runtime-generalization.md#m11-close) · [双端验证报告](validation/m11-pre-runtime/README.md) · [收口归档](archive/T-156.md#m-011) · [D-031](DECISIONS.md#d-031)。

<a id="m-010"></a>
### M-010 · 核心通用能力硬化、传输减重与双端自有夹具实测闭环

```tracking-milestone
{
  "id": "M-010",
  "name": "核心通用能力硬化、传输减重与双端自有夹具实测闭环",
  "status": "done",
  "goal": "按 D-030 补齐跨引擎发现能力与协议语义对齐、单次运行内零回归传输减重与 web/runtime.js 抗策略/XHTML/Shadow 加固，并在 macOS Apple Silicon 与联想 Windows x64 完成双端多引擎实机闭环（含 WebView2 33% 附着降幅与自有 WPF/WinUI 3 验真）。",
  "scope": "按 D-030 分四阶段推进：T-146 跨引擎能力与 BiDi 懒标题/边界固化、T-147 BiDi 连接复用与 Frida 冗余附着消除、T-148 runtime.js 静默 CSP/opt-in Shadow & adoptedStyleSheets/XHTML/dom.rs srcdoc 加固、T-149 双端实机闭环与文档收口。仅使用自有夹具与受控测试环境，不启动未授权商业软件，保持 19 crate、core 零依赖与 D-010 10/32。",
  "acceptance": "T-146 至 T-149 均验收关闭；macOS 与联想 Windows x64 双端通过全工作区合同、clippy -W unreachable_pub、Firefox 160.0 真实标题与单连接复用、严格 CSP/Shadow/XHTML、WebView2 附着降幅对照及自有 WPF/WinUI 3 验真，文档与追踪校验零告警。",
  "acceptance_evidence": [
    "Stage 1（T-146，4b51052）、Stage 2（T-147，96195b4）与 Stage 3（T-148，fee4d07）依次落地跨引擎发现能力快速失败、CDP undefined 归一、Gecko BiDi 懒标题与单次运行连接槽复用、Frida 冗余 connect() 附着消除（-33%/-50%）、静默 CSP style-src 检测、opt-in adopted-stylesheet/shadow、XHTML 安全与 dom.rs iframe[srcdoc] 拦截。",
    "Stage 4（T-149，07d2646..025ce39）在实机排查中根治 WebView2 43× 堆扫描膨胀、切换非侵入式 WH_CALLWNDPROC + WM_NULL 同步屏障、多接口 COM 对象聚类根除 .NET 宿主 0xc0000374 堆损坏及 Frida 卸载等待；在 macOS Apple Silicon（Electron 45.2.1 20/20、Firefox 160.0 16/16 + M-010 专项 1 连接 5 步闭环、Frida 50/50）与联想 Windows x64（025ce39 归档 SHA-256 089f2d9b...，CLI SHA-256 9cae553b...，check-workspace 132 Rust passed / 4 ignored，Session 1 Electron recipe 及 Win32/WinForms/纯 WPF 三宿主 WebView2 全绿 0x0 退出、33% 附着降幅 12→8 / 9→6、0 ms 退出等待、0 残留）完成闭环，WinUI 3 因缺 Microsoft.WindowsAppSDK 如实留作未实测边界。"
  ],
  "closure_ref": "archive/T-149.md#m-010"
}
```

[四阶段规划](plans/milestone-10-core-hardening-and-calibration.md) · [关闭条件](plans/milestone-10-core-hardening-and-calibration.md#m10-close) · [收口归档](archive/T-149.md#m-010) · [D-030](DECISIONS.md#d-030)。

<a id="m-009"></a>
### M-009 · 通用多引擎注入底座与零句柄配方演进

```tracking-milestone
{
  "id": "M-009",
  "name": "通用多引擎注入底座与零句柄配方演进",
  "status": "done",
  "goal": "围绕主流桌面 Web-UI 引擎补齐跨宿主通用识别、运行态端口/协议发现、零句柄无状态多操作配方与 Windows WebView2 COM 跨框架泛化，消除应用特判与外围胶水依赖。",
  "scope": "按 D-029 分四阶段推进：T-141 无状态多操作配方与目标选择诊断、T-142 通用多引擎静态识别与运行态端口发现（QtWebEngine/JCEF/多可执行/PE 导入/BiDi 复用）、T-143 Windows WebView2 COM 线程编组/标题/稳定性泛化、T-144 文档同步与双端多引擎实机闭环。聚焦主流引擎，显式忽略小众引擎，保持 D-010 10/32 与核心零品牌分支。",
  "acceptance": "T-141 至 T-144 均验收关闭；macOS Apple Silicon 与联想 Windows x64 双端通过全工作区合同、clippy -W unreachable_pub、零句柄配方闭环与多引擎真机回归，文档与追踪校验零告警。",
  "acceptance_evidence": [
    "Stage 1（T-141，05462ab）与 Stage 2（T-142，9cc3ee6 + 8ee46f4）落地零句柄多操作配方/目标绑定别名/诊断、QtWebEngine/JCEF/Electron Fuse v1 识别、Windows 零 unsafe PE Import/Delay-Import 与跨平台回环端口/BiDi 探活；通过 macOS Firefox 160.0 web_ready_bidi 零重启复用与双端 Electron 45.2.1 7 步零句柄配方闭环。",
    "Stage 3（T-143，bab6ccd）根治 WinForms WebView2 COM 崩溃并落地按 STA UI 线程编组与真实 get_DocumentTitle；联想 Windows x64 Session 1 自有 Win32（PID 16568）与 WinForms（PID 14020）WebView2 宿主双通免 CDP 多操作配方闭环，退出后等待 0 ms，残留均为 0。",
    "Stage 4（T-144）在 macOS 与联想 Windows x64（8ee46f4 归档 SHA-256 e00b06a7...，CLI SHA-256 3cbf3797...）完成 19 crate 全工作区合同（136 Rust passed / 4 ignored，D-010 10/32）、clippy -W unreachable_pub、windows-formal-smoke、Electron/Gecko/Preparation 实测与文档/追踪门禁全绿收口。"
  ],
  "closure_ref": "archive/T-144.md#m-009"
}
```

[四阶段规划](plans/milestone-9-general-multi-engine.md) · [关闭条件](plans/milestone-9-general-multi-engine.md#m9-close) · [收口归档](archive/T-144.md#m-009) · [D-029](DECISIONS.md#d-029)。

<a id="m-008"></a>
### M-008 · 跨应用通用性复验与兼容性基线建设

```tracking-milestone
{
  "id": "M-008",
  "name": "跨应用通用性复验与兼容性基线建设",
  "status": "done",
  "goal": "以 macOS Apple Silicon 和联想 Windows x64 当前真实桌面应用为样本，验证常见场景的覆盖、跨产品配置复用与同款双端一致性，提供下次版本可复算的基线。",
  "scope": "按 D-024 分四阶段推进。T-114 锁定样本与口径，T-115 与 T-116 分端实测且各自必测豆包主页面，T-117 归因并评估通用复用，T-118 固化回归基线。历史、浏览器自有页、夹具与实验路线分列，不含产品改造和逐应用定制。",
  "acceptance": "五项任务按各自定义完成。双端豆包各有主页面首测及独立复验，跨产品对照有实际页面结果。逐项核对首轮分母、排除、覆盖率、实测完成率、配置复用率和双端同款通过率。保留失败、未知和不可比项，未处置的错误目标、数据影响或清理风险阻止收口。归档可追溯并给出复跑规则。",
  "acceptance_evidence": [
    "99596d2 的双端 138 条候选记录与 51 项入组、87 项未入组闭合。197c523 的两端豆包四轮、draw.io 和 Logseq 对照覆盖定制 Chromium 与 Electron。Windows 豆包首轮隔离证据缺口保留。",
    "3ea93af 明确 45 项未验证的停止位置和复核条件。T-118 核实六类首轮状态与四项指标，20 对中仅 draw.io 双端首轮完整通过。未发现未处置的错误目标、用户数据影响或清理风险。新版本按独立规则分批比较。"
  ],
  "closure_ref": "archive/T-118.md#m-008"
}
```

[四阶段规划](plans/milestone-8-cross-app-validation.md) · [双端基线](validation/m8-baseline/README.md) · [回归规则](validation/m8-baseline/regression.md) · [关闭条件](plans/milestone-8-cross-app-validation.md#m8-close) · [收口归档](archive/T-118.md#m-008) · [D-024](DECISIONS.md#d-024) · [D-025](DECISIONS.md#d-025)。

<a id="m-007"></a>
### M-007 · 核心工程加固、全工作区 CI 门禁与模块解耦

```tracking-milestone
{
  "id": "M-007",
  "name": "核心工程加固、全工作区 CI 门禁与模块解耦",
  "status": "done",
  "goal": "以可复现的 Windows 检查和正确的会话行为支撑常见场景，保持 16 crate 边界和既有公开契约。",
  "scope": "按 D-022 在 M-006 收口后依次推进 T-106@v2 的公开入口、Windows 全工作区 CI 与 D-010 策略清单，以及 T-107@v2 的请求目录治理、动态选页与按需性能优化。T-108@v2 独立候选，不参与关闭。",
  "acceptance": "公开能力与实测范围一致，干净 Windows 环境全工作区检查通过，已知正式策略漏登和第 33 项违规均能拦截。已结束现场有界、活跃请求受保护、动态目标和双端回归通过。留存性能测量结论，未触发优化须说明依据，不要求固定调用数或模块拆分。",
  "acceptance_evidence": [
    "T-106 的双语入口、Windows 干净安装、16 crate 检查和 D-010 10/32 反例均已验收。T-107 的 Windows 隔离工作区回归再次通过，原有测试边界保留。",
    "WebView2 管道等待的基线、隔离对照和两次最终复测均已留证。用户实例与动态目标核验不变，保留已完成现场的数量上限，未确认结束的请求不清理。T-108 不参与关闭。"
  ],
  "closure_ref": "archive/T-107.md#m-007"
}
```

[规划与验收条件](plans/milestone-7-engineering-hardening.md#m7-close) · [收口归档](archive/T-107.md#m-007) · [D-022](DECISIONS.md#d-022)。

<a id="m-006"></a>
### M-006 · 启动链解耦、双层宿主指纹与确定性配方重放

```tracking-milestone
{
  "id": "M-006",
  "name": "启动链解耦、双层宿主指纹与确定性配方重放",
  "status": "done",
  "goal": "将 Agent 首次慢路径探索与日常零 LLM 确定性配方重放彻底分层：在核心落地双层宿主结构指纹、缓存式会话获取、声明式 TargetSelector 与 HostRecipe/PayloadBinding 两段式无状态执行协议。",
  "scope": "按 D-020、D-022 与 D-023 依次推进 T-101@v1 双层指纹与会话获取、T-102@v1 声明式选择、T-103@v1 两段式配方与 macOS 验证、T-105@v3 执行进度、回收权、指纹兼容和双端复核。核心不维护配方库、启用状态或自动重探。",
  "acceptance": "四阶段分别验收。跨目标、预载、跨绑定失败按实际执行证据返回 3/4/5，回收仅限未提交且归属明确的本次临时隔离子进程。L1/L2 和旧配方边界符合验证矩阵。完成双端适用的全量检查、macOS Electron 45.2.1 及联想 Windows x64 自有宿主独立 webview2（无 CDP）、Electron CDP 两条路线实测并汇总证据。",
  "acceptance_evidence": [
    "T-101、T-102、T-103 和 T-105 分别验收。534f22c 的合同覆盖多目标、预载、跨绑定、结果未知、临时资源归属与结构变化。macOS 和联想 Windows 的 Electron 45.2.1 通过 CDP 重放。",
    "按 D-023，联想 Windows x64 自有 Win32 窗口在 WebView2 Runtime 159.0.4402.55 上完成独立 webview2 重放，两次无 CDP、配置复用且 PID 不同，页面和列表清理后宿主存活。WinForms 失败另记。"
  ],
  "closure_ref": "archive/T-105.md#m-006"
}
```

[规划](plans/milestone-6-deterministic-recipe-replay.md) · [收口归档](archive/T-105.md#m-006) · [双端实测](validation/m6-recipe.md) · [D-020](DECISIONS.md#d-020) · [D-022](DECISIONS.md#d-022) · [D-023](DECISIONS.md#d-023)。

<a id="m-005"></a>
### M-005 · Windows 大规模实测普查与通用核心补全收口

```tracking-milestone
{
  "id": "M-005",
  "name": "Windows 大规模实测普查与通用核心补全收口",
  "status": "done",
  "goal": "暂缓非核心业务扩展，先在 Windows 端对大规模真实 Web 桌面应用（存量＋多引擎新装）使用正式 CLI 开展全面实测，识别真实通用短板并在核心层补齐动态生命周期护航与免重启组件层能力，最终完成双端回归收口。",
  "scope": "按 D-018 三阶段推进：Windows 存量与新装多引擎代表桌面应用大规模正式 CLI 实测普查（T-098）→ 运行期延迟 WebView 与跨导航预载护航原语（T-099）→ Windows 免重启组件层探针/通用桥接与 M-005 失败项协同复测闭环（T-100）。不修改 core 通用领域假设，不写入应用品牌分支，不强制终止或破坏既有用户运行进程。",
  "acceptance": "完成全量存量＋经用户确认的新装多引擎应用正式 CLI 普查矩阵并区分免登录/需登录/引擎缺口边界；完成 T-099 生命周期预载与 T-100 探针/桥接及辅助登录后的闭环复测，macOS 与 Windows 双端全量检查通过。",
  "closure_ref": "archive/T-100.md#m-005",
  "acceptance_evidence": [
    "阶段 1（T-098）：完成联想 Windows Wave 1/Wave 2 共 65 项实测普查，形成 docs/validation/m5-windows-census.md 与 docs/compatibility/current-matrix.md 实证矩阵。",
    "阶段 2（T-099，docs/archive/T-099.md#t-099）：落地 web/runtime.js waitMs、session wait、targets --wait-ms、preload 与 UTF-16LE DevToolsActivePort 扫描及 MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1，通过 macOS 与联想 Windows（Chrome/Doubao/Hoppscotch/LibreWolf/Zen/Quark）双端回归。",
    "阶段 3（T-100，docs/archive/T-100.md#t-100，D-019）：b411481 落地 gecko-bidi 超时释放与 Doubao 主可执行优先修复；隔离探针 P-001 证伪 CEF 后接入并在 1e29bbe 正式晋升 crates/webview2（16 crate 架构），通过 macOS 全量 check/test-frida/test-electron 与联想 Windows 无调试口 pot.exe（双视图）/hoppscotch-desktop.exe 正式 CLI --backend webview2 闭环验收（需登录项留为可选后续）。"
  ]
}
```

[规划与实测口径](plans/milestone-5-windows-breadth-and-core-closure.md) · [D-018](DECISIONS.md#d-018) · [D-019](DECISIONS.md#d-019) · [里程碑收口](archive/T-100.md#m-005)。

<a id="m-004"></a>
### M-004 · 面向 Agent 的通用发现、嵌套帧树与多引擎覆盖扩展

```tracking-milestone
{
  "id": "M-004",
  "name": "面向 Agent 的通用发现、嵌套帧树与多引擎覆盖扩展",
  "status": "done",
  "goal": "围绕一般性、通用型注入与 LLM/Agent 零胶水调用定位，补齐运行态进程/PE导出表自动发现与一步附加/启动、嵌套帧树（iframe/OOPIF/webview）隔离执行，以及自定义 Chromium/Gecko 通用覆盖与正式 gecko-bidi 后端。",
  "scope": "按 D-017 三阶段渐进推进：Agent 原生进程/引擎自动发现与零胶水会话附加/启动（T-094）、嵌套帧树寻址与隔离执行（T-095）、通用宿主二进制特征识别、静态受限切层引导与正式 crates/gecko-bidi 后端（T-096）。保持 core/platform-windows 零 unsafe、零应用品牌硬编码与不强杀既有用户实例边界，不把 O(N) 单应用私有加壳脱壳逻辑并入静态核心。",
  "acceptance": "所有成员任务（T-094..T-096）均完成或获准收口：Agent 仅传 --app 或 --pid 即可完成发现与单主实例一步 attach-v8 / session launch；targets --include-frames 支持同进程 iframe、跨源 OOPIF 与 Electron webview 隔离注入和清理且 100% 兼容旧默认 targets 与单窗 dev；inspect-app 可基于通用二进制特征识别自定义 Chromium 与 Gecko 并为 .jsc/系统 WebView 返回 suggested_routes；gecko-bidi 正式接入并在双端全量回归通过。",
  "closure_ref": "archive/T-096.md#m-004",
  "acceptance_evidence": [
    "阶段 1（T-094，478afa7）：platform-windows 零 unsafe .edata PE32/64 V8 扫描、跨平台只读进程枚举、hosts discover_running 与 attach-v8 --app|--pid / launch --route cdp 落地，通过 macOS Electron 45.2.1（t094-macos-0L3T3F）及 Lenovo Windows QQ 发现/零胶水 V8 夹具单多实例碰撞/Electron 启动发现（win-m4-PnqaXO）双端实证。",
    "阶段 2（T-095，14dafdb）：PageContext（MainFrame/SubFrame/GuestView）与 targets --include-frames 打通 CDP/Bootstrap/ElectronGadget 隔离执行且保持唯一 web/runtime.js 与默认 targets/dev 兼容，通过 macOS（electron-BmaqPv、preparation-fixtures-EMwrDn 5/5）与 Lenovo Windows 同源 iframe/跨源 OOPIF（win-m4-PnqaXO、win-formal-qlBAW9）双端实证。",
    "阶段 3（T-096，133ec19/bbe9685）：落地 CustomChromium/Gecko BMH 通用特征识别、reason_codes/suggested_routes 切层引导与正式 crates/gecko-bidi 后端（15 crate 架构、D-010 9/32 策略计数），通过 macOS Quark.app/Firefox 160.0（firefox-bidi-llLCAR）及 Lenovo Windows Quark/Firefox 160.0.1（win-m4-PnqaXO）双端全量验收。"
  ]
}
```

[规划与架构边界](plans/milestone-4-general-agent-engine.md) · [D-017](DECISIONS.md#d-017) · [里程碑收口](archive/T-096.md#m-004)。

<a id="m-003"></a>
### M-003 · 商业宿主正式 CLI 实证闭环与准备器减重收口

```tracking-milestone
{
  "id": "M-003",
  "name": "商业宿主正式 CLI 实证闭环与准备器减重收口",
  "status": "done",
  "goal": "将 M-002 已落地的通用底层注入引擎与正式 CLI 原语在代表性商业桌面宿主上完成端到端实证闭环，刷新全项目兼容性总表导航，并完成准备器纯 Rust ASAR 统一切换以移除 @electron/asar 依赖树。",
  "scope": "按 D-016 三阶段渐进推进：商业宿主 Trusted Types 与正式 CLI 真机回测（T-088）、兼容性总表刷新与正式 CLI 证据索引收口（T-089）、准备器纯 Rust ASAR 统一切换与 npm 依赖收口（T-090）。回测仅限受控隔离副本或显式隔离会话，不改写历史任务原证据；iframe/webview 子帧按需触发暂不纳入，重加壳/二进制补丁与上层产品/MCP/Agent 编排保持在范围外。",
  "acceptance": "所有成员任务均完成或获准收口：代表性商业宿主全程仅用 injectra 正式 CLI 完成诊断、接入、挂载/热更新、观测与清理（零实验脚本介入）；docs/compatibility/current-matrix.md 准确索引正式 CLI 能力与实测边界且不篡改历史行；setup-preparation 移除 @electron/asar 并通过 macOS 与 Windows 全布局实机回归，无应用品牌特判侵入核心。",
  "closure_ref": "archive/T-090.md#m-003",
  "acceptance_evidence": [
    "阶段 1（T-088，9b76703/e471385）：四类代表商业宿主双端正式 CLI 闭环全部实机通过（macOS Devin.app、Windows Devin/Quark Trusted Types html_mode=\"dom\" 与 PolicyBlocked 分离；Windows Folo ESM+PE INTEGRITY prepare→dev；Windows QQ session attach-v8 --bootstrap-output→dev；Quark/Douyin pe-x86/notepad/macOS Quark.app 诊断边界），并收敛 platform-windows 主 exe 排序与 UTF-8 BOM 剥离两项通用缺陷。",
    "阶段 2（T-089，32e2458）：docs/compatibility/current-matrix.md 刷新至 2026-11-27 正式 CLI 口径并同步双语 README，保留全部 T-014/T-043/T-044 历史原证据零篡改。",
    "阶段 3（T-090）：prepare 的 macOS rebuild 与 Windows append_rewrite 统一切换至纯 Rust crates/preparation/src/asar.rs，移除 @electron/asar 与 chromium-pickle-js（setup-preparation 外部依赖 16 包→3 包，零弃用告警），通过 macOS 五布局（preparation-fixtures-0ZNnlg）与 Lenovo Windows 四布局（win-formal-gCAie4，Rust 59 passed/Node 12/12）实机全绿验收。"
  ]
}
```

[规划与回测边界](plans/milestone-3-empirical-closure.md) · [D-016](DECISIONS.md#d-016) · [里程碑收口](archive/T-090.md#m-003)。

<a id="m-002"></a>
### M-002 · 通用底层注入引擎与 CLI 底座夯实

```tracking-milestone
{
  "id": "M-002",
  "name": "通用底层注入引擎与 CLI 底座夯实",
  "status": "done",
  "goal": "将 Injectra 打磨为人类开发者与各类 LLM Agent 可直接复用的通用底层注入引擎／SDK 与一等公民 CLI，消除正式能力与外部实验脚本之间的断层。",
  "scope": "按 D-015 四阶段渐进推进：CLI 机器契约与只读观测（T-083）、跨平台应用引擎诊断与非 CDP 会话收敛（T-084）、主流 Web 桌面架构调研与跨平台正式 crate 沉淀（T-085）、共享 Web Runtime 策略容错与依赖减重（T-086）。不纳入 iframe 子帧、重加壳/原生二进制补丁、内置 MCP Server、日常托管 runner 或图形工作台。",
  "acceptance": "所有成员任务均完成或获准收口：CLI 进程边界完整保留结构化错误与确定性且提供只读状态/观测原语；只读应用诊断覆盖主流 Web 桌面架构且非 CDP 会话接入不再依赖手拼外部脚本；已验证的 Windows 通用能力与 Electron ESM 入口按正规分层迁入正式 workspace 并通过对应平台实测；明确记录不支持边界与遗留限制，无应用品牌补丁侵入核心。",
  "closure_ref": "archive/T-086.md#m-002",
  "acceptance_evidence": [
    "阶段 1（T-083，64e00bb）：CLI 全局 --machine 单行 JSON 信封与 0/2/3/4/5 确定性退出码、无锁 list 与受控只读 eval 原语在 macOS Electron 45.2.1 实机通过。",
    "阶段 2（T-084，aa8e194）：跨宿主只读 inspect-app、通用 launch-plan（Electron/NW.js/CEF/WKWebView/WebView2 与未知目标 Unsupported）及 session launch/register/verify 收敛在 Electron/WKWebView/Gadget/CEF/NW.js 实机通过。",
    "阶段 3（T-085，ad76b92）：产出多架构调研基线 host-mechanisms.md；新增无 unsafe 的 injectra-platform-windows，重构 injectra-preparation 支持 macOS 与 Windows（含 Electron ESM esm-delegate、Junction、PE INTEGRITY）并正式化 session attach-v8，在 macOS 5 布局与 Lenovo Windows（win-formal-0XELcm）全部实机通过。",
    "阶段 4（T-086）：唯一 web/runtime.js 落地声明式安全 DOM 挂载（html_mode=\"dom\"）与 ErrorKind::PolicyBlocked 策略错误分离并通过真实 Chromium Trusted Types（trusted-types 'none'）实机验收；落地纯 Rust asar.rs 与依赖减重评估 dependency-reduction.md 并通过 macOS 与 Lenovo Windows 跨平台全绿验证。"
  ]
}
```

[规划与架构边界](plans/milestone-2-core-engine.md) · [D-015](DECISIONS.md#d-015) · [里程碑收口](archive/T-086.md#m-002)。

## 当前执行

<a id="t-161"></a>
### T-161 · Post-M-012 核心微硬化、永久自有夹具 CI 闭环与受限双项商业收口

```tracking-task
{
  "id": "T-161",
  "name": "Post-M-012 核心微硬化、永久自有夹具 CI 闭环与受限双项商业收口",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "unplanned_reason": "M-012 收口复盘识别出 4 项真实通用工程缺口（跨平台优雅信号与 ws-rpc EINTR、JCEF 四面 fail-closed 对齐、Electron <webview> GuestView 两个潜在缺陷、永久自有夹具 CI 缺失 electron-gadget/webview/preload 闭环）及两项受限商业收口线索，用户批准按双 Neon XHigh 评审方案作为独立轻量任务收口而不开设 M-013。",
  "goal": "落地全部 O(1) 通用工程修复、建立永久自有夹具 CI 闭环（覆盖 electron-gadget、real <webview> 与双端 CDP/Gecko BiDi preload），并在 D-033 止损门下以 <= 2 款商业样本完成 W08 与 ONLYOFFICE 正文 sub-frame 收口后零残留关闭。",
  "scope": "覆盖 T-161A（信号/ws-rpc EINTR/JCEF fail-closed/CDP & electron-gadget webview 修复与单测）、T-161B（electron/preparation/gadget/gecko/webkit 永久自有夹具套件升级及双端 CI 验证）、T-161C（W08 根因诊断及通用 bootstrap.cjs syncWebContents 修复与配对复验、ONLYOFFICE 10.0.0 正文 sub-frame 零句柄 recipe run）及文档同步；不开设 M-013，保持 19 crate、core 零依赖、D-010 10/32、HostRecipe v1 零破坏、零品牌字词，不改写 M-012 results.csv 与已提交终态 JSON 块。",
  "execution_ref": "archive/T-161.md#t-161",
  "acceptance": "macOS 与联想 Windows x64 全工作区合同、clippy --lib -W unreachable_pub 零告警、全部自有夹具套件（含 Windows Firefox 160.0 preload + CTRL_BREAK_EVENT 立即释槽）全绿；W08 与 ONLYOFFICE 两项受限商业收口闭环留证且双端零残留；文档与 tracking_check.py 全绿。",
  "acceptance_evidence": [
    "T-161A（64572ab / e77f637 / dec12c4）：落地 with_shutdown_flag 跨平台优雅信号（Unix SIGINT/SIGTERM + Windows CTRL_C/CTRL_BREAK/CTRL_CLOSE + 二次信号 130/143）、ws-rpc EINTR 容错、signal_shutdown 进程隔离集成测试、JCEF 四面 fail-closed 对齐（含 PyCharm.app 8 项零启动 CLI 验证）及 CDP FrameCollector / electron-gadget <webview> 修复（53/53 Frida 单测）。",
    "T-161B（3e2217a）：macOS 全 6 套自有夹具（test-electron 23 项、test-recipe、test-preparation 5/5 + bootstrap webview + recipe --artifact、test-gadget 含 webview + runtime dev + 增强 cli_backend_smoke、test-gecko Firefox 160.0 preload + unix-sigterm 立即释槽、test-webkit）及联想 Windows x64（3e2217a 归档 SHA-256 845ab016...，clippy -W unreachable_pub 0 告警，check-workspace win32 x64，windows-formal-smoke 5/5 + attach-v8，Session 1 Firefox 160.0 preload + windows-ctrl-break 立即释槽）全部通过。",
    "T-161C（5589882）：Windows W08 CocosDashboard 线迹定位其启动壳调用 app.removeAllListeners() 清空 web-contents-created，落地通用 bootstrap.cjs syncWebContents() 修复与 evaluation.test.cjs 回归单测，经 Windows 重建（5589882 归档 SHA-256 b9bf84d8...）实测 prepare+dev target-selected/applied/CTRL_BREAK dev-stopped 退出 0；macOS ONLYOFFICE 10.0.0 零点击零 AppleScript 打开自有 .docx 并在 frameEditor sub-frame 通过单次零句柄 recipe run（fast-hit、apply/click/update/list/remove/absent、父页 0 残留、.docx SHA-256 不变）；双端清理对账零残留（Windows D:\\exe 50/50、T161_CACHE_LEFT=0、COCOS_AFTER=0、TEST_FF_LEFT=0、TASKS_AFTER=0；macOS ONLYOFFICE_AFTER_RUNNING=False）。"
  ]
}
```

[执行归档](archive/T-161.md#t-161) · [D-033](DECISIONS.md#d-033)

<a id="t-160"></a>
### T-160 · M-012 证据勘误、归档一致机检与商业验证止损门控

```tracking-task
{
  "id": "T-160",
  "name": "M-012 证据勘误、归档一致机检与商业验证止损门控",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "M-012 推送后独立审计发现归档摘要三处笔误（5/6 后端误标 6/6、Wave B tar.gz 哈希 66 位拼接污染、Wave A 45 行误写 44）并需固化 Post-M-012 商业验证止损门，用户批准按双 Neon XHigh 评审方案立即落地。",
  "goal": "在不改写原始测量 results.csv 与任何已提交终态 tracking-* JSON 块的前提下完成 M-012 透明勘误、新增离线归档一致机检并在 AGENTS.md 与 D-033 固化 Post-M-012 商业软件实机验证止损门。",
  "scope": "覆盖 docs/validation/m12-commercial-matrix/{matrix.json,README.md}、非 JSON 摘要文档勘误、tests/validation/m12-matrix.test.mjs、AGENTS.md 与 docs/DECISIONS.md#d-033；不开设 M-013，不修改产品源码。",
  "execution_ref": "archive/T-160.md#t-160",
  "acceptance": "results.csv 与已提交终态 JSON 块 0 字节未变；git archive --format=tar.gz f174d24 复算 64 位 SHA-256 一致；make test-validation-archives、make doc-check 与 tracking_check.py --root . 零告警全绿。",
  "acceptance_evidence": [
    "完成 matrix.json/README.md 内联勘误及非 JSON 摘要同步，新增 tests/validation/m12-matrix.test.mjs 校验全部 64 位 SHA-256、Wave A/B 行数与覆盖后端。",
    "在 AGENTS.md 与 D-033（supersedes: []）生效商业软件实机验证止损门；make test-validation-archives、make doc-check 与 tracking_check.py --root . 零告警全绿。"
  ]
}
```

[执行归档](archive/T-160.md#t-160) · [M-012 勘误](validation/m12-commercial-matrix/README.md#errata) · [D-033](DECISIONS.md#d-033)

<a id="t-159"></a>
### T-159 · 双端临时样本零残留回收、使用与 Agent 手册及 M-012 归档收口

```tracking-task
{
  "id": "T-159",
  "name": "双端临时样本零残留回收、使用与 Agent 手册及 M-012 归档收口",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-012",
  "status": "done",
  "priority": "P0",
  "goal": "按 pre-flight 快照完成双端临时便携样本精准卸载与 Post-Pre 零残留对账，交付面向人类与 AI Agent 的 docs/usage-and-agent-guide.md 并接入主入口，产出瘦身 M-012 验证归档并关闭里程碑。",
  "scope": "覆盖双端临时便携目录/偏好/注册表/定时任务清理（严禁触碰既有应用）、docs/usage-and-agent-guide.md、README/README.zh-CN/docs/README/dev/compatibility/validation/releases/DECISIONS/TODO/tasks 与 docs/validation/m12-commercial-matrix/；不推送远端。",
  "execution_ref": "archive/T-159.md#t-159",
  "acceptance": "双端 Post-Pre 核对 0 临时残留且既有应用/金丝雀 100% 未动；使用手册与瘦身归档完成链接；make check、make doc-check 与 tracking_check.py --root . 全绿。",
  "acceptance_evidence": [
    "macOS Post-Pre 对账：m012-temp-apps 已删、清理 25 份临时 plist 与 10 个 /tmp/m012-*，/Applications 126/126、~/Applications 20/20、Injectra QA 42/42、3 份金丝雀全存。",
    "Windows Post-Pre 对账：8 条 InjectraM012_* 定时任务清零、临时进程 0、长路径彻底删除 m012-temp-apps 与 m012-win、清理 HKCU nwjs/ONLYOFFICE、profile 剩余差异 0、D:\\exe 50/50 未动。",
    "交付 docs/usage-and-agent-guide.md 与 docs/validation/m12-commercial-matrix/{README.md,results.csv,matrix.json}，同步全套入口与追踪文档，make check 与 tracking_check.py 全绿。"
  ]
}
```

[执行归档](archive/T-159.md#t-159) · [M-012 收口](archive/T-159.md#m-012) · [使用指南与 AI Agent 调用手册](usage-and-agent-guide.md) · [D-032](DECISIONS.md#d-032)

<a id="t-158"></a>
### T-158 · Wave B 五笔原子 O(1) 通用修复、双端 CI 合同与配对复验

```tracking-task
{
  "id": "T-158",
  "name": "Wave B 五笔原子 O(1) 通用修复、双端 CI 合同与配对复验",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-012",
  "status": "done",
  "priority": "P0",
  "goal": "落地经 D7 双 Gemini Neon (XHigh) 评审通过的 5 笔原子 O(1) 通用修复（30a59eb..f174d24），并在 macOS 与联想 Windows x64 Session 1 完成全量 CI 合同与 14 组配对复验。",
  "scope": "覆盖 platform-macos/platform-windows/hosts/frida/asar/preparation/bootstrap/cli 5 笔通用提交及双端配对验证，维持 19 crate、core 零依赖、D-010 10/32、3/3 准备工具与零品牌字词，不改写 Wave A 分母。",
  "execution_ref": "archive/T-158.md#t-158",
  "acceptance": "双端归档 SHA-256 一致、clippy --lib -W unreachable_pub 0 告警、make check / check-workspace.mjs / 5/5 准备验收 / 零品牌字词门检全绿，双端 14 组配对复验逐项留证。",
  "acceptance_evidence": [
    "30a59eb..f174d24 落地 Finder Alias 拒绝 + QtWebEngine 隔离环境、Windows 辅/安装包过滤 + UTF-8 WebView2 静态识别、无 <?xml?> plist 容错、ASAR append_rewrite 结构校验与双端统一、SessionStore 确定性排序 + did-navigate 存活修复 + dev 重绑 URL 守卫。",
    "macOS（f174d24，CLI 3622cff9...）：make check、clippy -W unreachable_pub 0 告警、test-frida、test-preparation 5/5 及 WB-M01..WB-M08 留证（含 Tiny RDM WKWebView 全通与 6s idle=0、抖音 4-Control 解锁、draw.io/Logseq 取消重载存活）。",
    "联想 Windows x64（f174d24 archive bd195b71...，CLI b1ff87ac...）：clippy 0 告警、check-workspace.mjs（injectra-contracts-L8hJ0C）、windows-formal-smoke 5/5 及 WB-W01..WB-W06（含 WB-W02r 13.4s 全通）留证。"
  ]
}
```

[执行归档](archive/T-158.md#t-158) · [M-012 双端矩阵报告](validation/m12-commercial-matrix/README.md) · [D-032](DECISIONS.md#d-032)

<a id="t-157"></a>
### T-157 · 双端便携补齐与冻结基线 cb1bd37 全量 7 引擎商业实测（Wave A）

```tracking-task
{
  "id": "T-157",
  "name": "双端便携补齐与冻结基线 cb1bd37 全量 7 引擎商业实测（Wave A）",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-012",
  "status": "done",
  "priority": "P0",
  "goal": "在冻结基线 cb1bd37 上通过双端免安装便携样本补齐缺失引擎并完成 7 大主流桌面 Web-UI 引擎家族 × 6 套 CLI 后端的隔离商业实测、4-Control 独占解锁对照与 D-030 遥测采集。",
  "scope": "全程不改产品源码、不运行系统安装器、不触碰运行中用户进程或易互踢活跃登录态，留存双端独立 Wave A JSONL 与二进制 SHA-256 证据并完成缺陷分型。",
  "execution_ref": "archive/T-157.md#t-157",
  "acceptance": "双端完成全部 7 引擎 × 6 后端槽位与负向/OS 墙对照实测，输出可复算的 D-030 遥测与待评审通用缺陷清单。",
  "acceptance_evidence": [
    "macOS arm64（cb1bd37，CLI c8fb5e8f...）与联想 Windows x64 Session 1（cb1bd37，CLI 92be995b...）完成 44 项核心槽位 + 双端负向/OS 墙对照实测。",
    "5/5 商业 Windows WebView2（Pot、Hoppscotch、Readest、Tiny RDM、DevToys 2.0）横跨 3 框架全通免 CDP 与 6s 空闲 0 附着且 dom_iframe_count=0（D-030 保持 HOLD）；Windows Claude 证实 4-Control 独占解锁；精准暴露 6 项通用缺陷转入 T-158。"
  ]
}
```

[执行归档](archive/T-157.md#t-157) · [M-012 双端矩阵报告](validation/m12-commercial-matrix/README.md) · [D-032](DECISIONS.md#d-032)

<a id="t-156"></a>
### T-156 · 跨引擎零改包 DevTransport 泛化、双端终验与 M-011 归档收口

```tracking-task
{
  "id": "T-156",
  "name": "跨引擎零改包 DevTransport 泛化、双端终验与 M-011 归档收口",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-011",
  "status": "done",
  "priority": "P0",
  "goal": "通过 DevTransport（BootstrapDevTransport / RuntimeDevTransport）将 injectra dev 零改包泛化至全部主流运行态后端（cdp/gecko-bidi/webview2/electron-gadget/webkit），完成 macOS 与联想 Windows x64 全量及隔离商业样本终验并归档关闭 M-011。",
  "scope": "覆盖 crates/cli/src/dev{,.rs,/transport.rs}、args/endpoint/main/Cargo.toml、application/dev Revision.bundle_id、scripts/electron-smoke.mjs 及 Windows 实机暴露的 nested_asar 规范化修复，以及 M-011 文档/报告/归档收口；保持 19 crate、D-010 10/32，不推送远端。",
  "execution_ref": "archive/T-156.md#t-156",
  "acceptance": "双端归档 SHA-256 一致、全工作区合同与 clippy -W unreachable_pub 零告警、macOS（Electron CDP + Firefox 160.0 gecko-bidi + 商业 draw.io.app）与 Windows（5/5 形式验收 + 商业 drawio/Folo + 运行态 CDP dev）全绿零残留，make doc-check 与 tracking_check.py 全绿。",
  "acceptance_evidence": [
    "7c9aa8a 落地 DevTransport 与运行态 dev 外部缓存作用域锁/Journal（Frida 后端空闲零轮询）并将 CDP runtime dev 回归固化进 electron-smoke.mjs；af68252 修复 Windows nested_asar 路径双侧对称 canonicalize。",
    "macOS Apple Silicon（af68252）：clippy --lib -W unreachable_pub（0 告警）、make check、make test-electron（21/21）、make test-recipe、make test-preparation（5/5 + Stage 2 回归）、Firefox 160.0 gecko-bidi 零改包 dev 与商业 /Applications/draw.io.app（prepare=5816 ms，-57.7% vs Anchor 0）全绿且 MAC_ZERO_LEFTOVERS。",
    "联想 Windows x64（af68252 归档 SHA-256 40f099bf...）：clippy --lib -W unreachable_pub（0 告警）、check-workspace.mjs（win32 x64）、windows-formal-smoke.mjs（5/5）、商业 drawio（4084 ms + bootstrap CLI + recipe --artifact）、商业 Folo（3650 ms，-71.2% vs Anchor 0 12677 ms）与 Windows 运行态 CDP dev 全绿且 WIN_ZERO_LEFTOVERS；文档与追踪检查全绿。"
  ]
}
```

[执行归档](archive/T-156.md#t-156) · [M-011 收口](archive/T-156.md#m-011) · [双端验证报告](validation/m11-pre-runtime/README.md) · [D-031](DECISIONS.md#d-031)

<a id="t-155"></a>
### T-155 · Bootstrap 传输硬化、统一 --backend bootstrap CLI、recipe --artifact 与 opt-in 重载重绑

```tracking-task
{
  "id": "T-155",
  "name": "Bootstrap 传输硬化、统一 --backend bootstrap CLI、recipe --artifact 与 opt-in 重载重绑",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-011",
  "status": "done",
  "priority": "P0",
  "goal": "硬化 Bootstrap 传输与客户端重连（独立线程 BootstrapHost、确定性 public_id、401/503 快速唤醒、agent:false 与 flush() 重入修复），修复 with_ctrl_c_flag SIGINT 悬挂，并统一 --backend bootstrap CLI、recipe run --artifact 与默认关闭的 dev --reapply-on-reload。",
  "scope": "覆盖 crates/bootstrap、crates/cli、scripts/adaptation-strategies.mjs 与 scripts/preparation-smoke.mjs；不改写无状态 HostRecipe Schema，preload --backend bootstrap 明确返回 Unsupported（exit 3），D-010 维持 10/32。",
  "execution_ref": "archive/T-155.md#t-155",
  "acceptance": "BootstrapHost 单元合同与真实 Electron 8 步 E2E（冷启连发 targets 确定性 public_id、apply/list/eval/remove、preload exit 3、pending.json 读写围栏、recipe run --artifact、dev --reapply-on-reload、SIGINT 退出 0）全绿，make check 与 make test-preparation 5/5 全绿。",
  "acceptance_evidence": [
    "b6fa8b9 落地 BootstrapHost、确定性 24 hex public_id、401/503 + Connection: close、bootstrap.cjs 重入/断连修复、with_ctrl_c_flag 独立信号线程、ManagedBootstrapBackend、recipe run --artifact 与 opt-in dev --reapply-on-reload。",
    "macOS（b6fa8b9）：clippy --lib -W unreachable_pub（0 告警）、make check、make test-windows-format、make test-preparation（5/5 + Stage 2 永久回归）与 8 步真实 Electron E2E（冷启 targets 123/76 ms 同 public_id、pending 围栏、recipe 3 步绑定、reload target-rebound）全绿。"
  ]
}
```

[执行归档](archive/T-155.md#t-155) · [M-011 规划](plans/milestone-11-pre-runtime-generalization.md) · [D-031](DECISIONS.md#d-031)

<a id="t-154"></a>
### T-154 · preparation 纯 Rust 管线重构、宿主无关打包层与数据驱动 LaunchSpec

```tracking-task
{
  "id": "T-154",
  "name": "preparation 纯 Rust 管线重构、宿主无关打包层与数据驱动 LaunchSpec",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-011",
  "status": "done",
  "priority": "P0",
  "goal": "退役 642 行单块 prepare.mjs 与旧 prepare.rs，在 crates/preparation 落地纯 Rust 4 阶段编排管线、不可绕过安全 workspace、宿主无关 OS 打包层与数据驱动 LaunchSpec，显著降低商业包准备耗时并保持旧 v1 产物兼容。",
  "scope": "覆盖 crates/preparation、Cargo.toml（sha2 dev 优化）与 scripts/adaptation-strategies.mjs；不新增 crate 或 npm 依赖，维持 preparation 与 hosts 隔离及 D-010 10/32。",
  "execution_ref": "archive/T-154.md#t-154",
  "acceptance": "clippy --lib -W unreachable_pub 0 告警、make check / make test-preparation 5/5 全绿、旧 v1 产物向后兼容单测通过、macOS draw.io.app prepare_ms 较 Anchor 0 显著下降。",
  "acceptance_evidence": [
    "e610e21 落地 pipeline/workspace/packaging/{macos,windows}/strategies/electron/{mod,integrity_macos}、去 Electron 化 platform.py（5-6→2 调用）、惰性 node_ops.mjs、向后兼容增量 PreparedArtifact v1 与数据驱动 launch.rs。",
    "macOS（e610e21）：clippy --lib -W unreachable_pub（0 告警）、make check、make test-windows-format、make test-preparation（5/5 + .jsc）全绿；配对商业 draw.io.app prepare_ms 从 Anchor 0 的 13,762 ms 降至 6,665 ms（-51.6%，后续 Stage 3 5,816 ms）。"
  ]
}
```

[执行归档](archive/T-154.md#t-154) · [M-011 规划](plans/milestone-11-pre-runtime-generalization.md) · [D-031](DECISIONS.md#d-031)

<a id="t-153"></a>
### T-153 · Anchor 0 双端基线建档、安全守卫补强与 Stage 0 契约缺陷修复

```tracking-task
{
  "id": "T-153",
  "name": "Anchor 0 双端基线建档、安全守卫补强与 Stage 0 契约缺陷修复",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-011",
  "status": "done",
  "priority": "P0",
  "goal": "采集 Anchor 0 双端实测对照基线，修复 dev 哈希漏计 css_mode/mount_mode、routes.rs 解析前 Origin+回环 Host 403 守卫、4 项 inspect-app ↔ prepare 契约失配与 Windows NTFS ReadOnly 阻断（Bug #8），并补齐 Windows esm_asar 5/5 与 preparation/tools <= 3 机检。",
  "scope": "覆盖 crates/application/src/dev、crates/bootstrap/src/routes.rs、crates/hosts/src/{inspect,asar_probe}、crates/preparation、scripts/{windows-formal-smoke,check-architecture}.mjs 与对应测试。",
  "execution_ref": "archive/T-153.md#t-153",
  "acceptance": "双端 Anchor 0 基线留证；macOS 与联想 Windows x64 通过全量检查、5/5 准备布局与商业 D:\\exe\\drawio 实机转绿。",
  "acceptance_evidence": [
    "Anchor 0（26397c3）建档：macOS draw.io.app prepare=13762ms、Windows Folo prepare=12677ms、Windows drawio 暴露 NTFS ReadOnly os error 5（Bug #8）。",
    "9f730df 修复上述全部基线缺陷并双端验真：macOS make check / test-windows-format / test-preparation 5/5 全绿；联想 Windows x64（归档 SHA-256 ecfaffbd...）check-workspace win32 x64、windows-formal-smoke 5/5（含新增 esm_asar）与商业 D:\\exe\\drawio（prepare=5658ms、Executed、0 残留）全绿。"
  ]
}
```

[执行归档](archive/T-153.md#t-153) · [M-011 规划](plans/milestone-11-pre-runtime-generalization.md) · [D-031](DECISIONS.md#d-031)

<a id="t-152"></a>
### T-152 · 静态应用识别补齐（嵌套 Helper 包、兄弟 JBR JCEF 与 dylib 过滤）与远端同步

```tracking-task
{
  "id": "T-152",
  "name": "静态应用识别补齐（嵌套 Helper 包、兄弟 JBR JCEF 与 dylib 过滤）与远端同步",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "unplanned_reason": "用户在 T-151 商业回测收口后授权按建议落地静态识别单点补齐（嵌套 Helper .app、Windows 兄弟 jbr/bin/jcef.dll、macOS alternate_executables .dylib 过滤）并推送 T-151/T-152 至 origin/main。",
  "goal": "以零品牌硬编码、零运行时契约变更、零 D-010 策略增量的方式补齐 macOS 外层原生包装壳对嵌套子 .app 的静态识别、macOS Contents/MacOS .dylib 过滤与 Windows bin/ 启动器兄弟运行时目录 JCEF 识别，完成双端单测与只读实机验收后同步 origin/main。",
  "scope": "覆盖 crates/platform-macos、crates/platform-windows、crates/hosts 静态识别与对应单测/文档，不修改运行时注入链路，不新增 D-010 策略，不启动用户商业应用。",
  "execution_ref": "archive/T-152.md#t-152",
  "acceptance": "新增合成布局单测通过；macOS 与联想 Windows x64 全工作区检查、clippy -W unreachable_pub、只读 inspect-app（Doubao.app / Zen.app / Hoppscotch.app / studio64.exe）均达标；docs/tracking 校验全绿并快进推送 origin/main。",
  "acceptance_evidence": [
    "1050e0d 落地 macOS 嵌套 Contents/Helpers/*.app 与 Applications/*.app 回退及严格磁盘重建 L1 校验、零 unsafe Mach-O 共享库（含 Universal Fat XUL）过滤、Windows bin/ 兄弟运行时（jbr/jre/runtime）与 jcef_helper.exe 扩展及正反合成布局单测；macOS clippy --lib -W unreachable_pub（0 告警）与 make check 全绿，只读验证 Doubao.app -> custom-chromium + L1 fast-hit、Zen.app alternate_executables 收敛至 2 项真可执行体、Hoppscotch.app 负向对照不变。",
    "联想 Windows x64（1050e0d 归档 SHA-256 f5d132d5...，CLI SHA-256 57b83b8a...）通过 check-workspace.mjs（injectra-contracts-kz0IXY）与 clippy --lib -W unreachable_pub（0 告警），并经盘面实证确认 Windows android-studio 261.23567.138.0-AI 仅含 Java stub jar 无原生 JCEF 二进制，studio64.exe 报 Unsupported 为真阴性。",
    "文档同步后通过 make doc-check、tracking_check.py --root . 与 make check，并将 T-151/T-152 快进推送至 origin/main（ls-remote 一致）。"
  ]
}
```

[执行归档](archive/T-152.md#t-152) · [多架构宿主机制](architecture/host-mechanisms.md) · [关联商业回测 T-151](validation/m10-commercial/README.md)

<a id="t-151"></a>
### T-151 · M-010 商业多引擎双端隔离回测与 D-030 遥测评估

```tracking-task
{
  "id": "T-151",
  "name": "M-010 商业多引擎双端隔离回测与 D-030 遥测评估",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "unplanned_reason": "用户在 T-150 只读勘察后批准对双端 10 款闲置商业软件 + 1 组只读 WKWebView 对照执行严格隔离的 M-010 实机回测，并采集 D-030 门禁遥测与静态识别缺口证据以评估 M-011。",
  "goal": "在 macOS Apple Silicon 与联想 Windows x64（Session 1）上对 10 款跨引擎闲置商业软件（Electron/QtWebEngine/CEF/Gecko/WebView2）与 1 组只读 WKWebView 负向对照完成严格隔离实机回测，核对 m8-v1 可比对与 M-010 核心能力，并汇总 D-030 门禁（ready_when、WebView2 P-002 子帧）及两处静态识别缺口遥测以给出 M-011 评估结论。",
  "scope": "仅运行仓库外严格隔离验证与新增 docs/validation/m10-commercial/ 报告及任务归档，不修改产品源码（不提前修补 Doubao.app 与 studio64.exe 静态识别缺口），不改写历史 m8-v1 证据，不登录账号，不碰触任何既有运行中用户进程或用户数据，不自行推送远端。",
  "execution_ref": "archive/T-151.md#t-151",
  "acceptance": "10 款商业软件与 1 组负向对照均按严格隔离口径执行并如实记录版本、CLI 摘要、逐步断言、阻塞/限制与零残留回收证据；产出 docs/validation/m10-commercial/README.md 含 m8-v1 可比对与 D-030/M-011 遥测结论；make doc-check、make check 与 tracking_check.py 全绿。",
  "acceptance_evidence": [
    "macOS Apple Silicon（CLI SHA-256 999cf7f2...）：draw.io 32.8.8、Super Productivity 16.5.3（附首启 Shepherd 层标注）、ONLYOFFICE 10.0.0（-ApplePersistenceIgnoreState YES）、Zen 1.27.1b（9 步仅 1 次 session.new/session.end + style-src 'none' 对照）完整通过；Sigil 2.8.7 在 application/xhtml+xml 挂载/样式/Shadow/清理通过且因宿主默认禁脚本记部分通过；Hoppscotch 26.11.1 负向对照确认 hardened_runtime_blocks_dyld；MACOS_ZERO_LEFTOVERS。",
    "联想 Windows x64 Session 1（CLI SHA-256 9cae553b...）：draw.io 32.6.10.0、Devin 3.12.43（inner-html PolicyBlocked 对比 dom 全通）、Pot 3.0.7 与 Hoppscotch 26.11.1（免 CDP webview2、sub-frame 0 附着、4 步挂载 8 附着 / 3 步清理 6 附着、domIframeCount=0、maxPostExitWaitMs=0）、LibreWolf 162.0-1 全部通过；TASK_RESULT=0、WIN_LEFT_TASKS=0、WIN_LEFT_PROCS=0。",
    "产出 docs/validation/m10-commercial/README.md 给出 D-030 门禁未触发（暂不开设 M-011）及静态识别缺口遥测结论；make doc-check、make check 与 tracking_check.py --root . 全绿。"
  ]
}
```

[执行归档](archive/T-151.md#t-151) · [商业回测与遥测报告](validation/m10-commercial/README.md) · [M-010 收口](archive/T-149.md#m-010)

<a id="t-150"></a>
### T-150 · M-010 远端同步与双端多引擎商业回测清单只读勘察

```tracking-task
{
  "id": "T-150",
  "name": "M-010 远端同步与双端多引擎商业回测清单只读勘察",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "unplanned_reason": "用户在 M-010 收口后授权按建议推进远端同步，并在启动商业多引擎回测前先完成只读样本与隔离边界勘察。",
  "goal": "将已通过双端实机验收的 M-010 提交序列快进同步至 origin/main，并对双端当前空闲的多引擎商业候选执行只读 inspect-app 勘察以产出待批准回测清单。",
  "scope": "仅新增任务归档与发布映射、执行 git push origin main 及只读 inspect-app 勘察，不修改产品源码、不创建 tag、不启动任何商业应用。",
  "execution_ref": "archive/T-150.md#t-150",
  "acceptance": "make doc-check 与 tracking_check.py 全绿；origin/main 与本地 main 零分叉；产出经只读核实的双端空闲多引擎候选与隔离口径。",
  "acceptance_evidence": [
    "make doc-check 与 tracking_check.py --root . 全绿；M-010（4b51052..f5e89fe）及本归档提交已快进推送至 origin/main 且 ls-remote 哈希一致。",
    "完成 macOS 与联想 Windows x64 运行中进程只读排除与空闲商业多引擎候选只读 inspect-app 核查。"
  ]
}
```

[执行归档](archive/T-150.md#t-150) · [M-010 收口](archive/T-149.md#m-010) · [交付映射](releases.md#m-010)

<a id="t-146"></a>
### T-146 · 跨引擎发现能力显式化、BiDi 懒加载真实标题与 OS 边界固化

```tracking-task
{
  "id": "T-146",
  "name": "跨引擎发现能力显式化、BiDi 懒加载真实标题与 OS 边界固化",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-010",
  "status": "done",
  "priority": "P0",
  "goal": "落地 WebBackend::discovery_capabilities() 快速失败、CDP/BiDi/WebView2 求值 undefined 归一、Gecko BiDi 懒加载预过滤紧超时 fail-open 真实标题，并正式固化 macOS 普通商业版 Hardened Runtime WKWebView/Tauri OS 安全墙边界。",
  "scope": "覆盖 crates/web、crates/application、crates/cdp、crates/bootstrap、crates/electron-gadget、crates/gecko-bidi 及 docs/webkit-backend.md；零 Schema 变更，保持 D-010 10/32。",
  "execution_ref": "archive/T-146.md#t-146",
  "acceptance": "新增能力快速失败、CDP undefined 归一与 BiDi 懒加载标题（跳过特权页、上限 8、fail-open）单测全绿；make check 与 clippy --lib -W unreachable_pub 0 告警。",
  "acceptance_evidence": [
    "make check、clippy --workspace --lib --offline -- -D warnings -W unreachable_pub（0 告警）与 tracking_check.py 全绿；新增跨引擎能力快速失败与 Gecko BiDi 懒加载标题单测全部通过。"
  ]
}
```

[执行归档](archive/T-146.md#t-146) · [M-010 规划](plans/milestone-10-core-hardening-and-calibration.md) · [D-030](DECISIONS.md#d-030)

<a id="t-147"></a>
### T-147 · 单次执行内 BiDi 连接复用与 Frida 冗余附着消除

```tracking-task
{
  "id": "T-147",
  "name": "单次执行内 BiDi 连接复用与 Frida 冗余附着消除",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-010",
  "status": "done",
  "priority": "P0",
  "goal": "在不破坏 T-107 零管道悬挂与崩溃隔离契约的前提下，为 GeckoBidiBackend 增加内部连接槽复用，为 PageRpc 增加 validates_target_on_eval() 消除 connect() 阶段 33% 冗余 Frida 附着。",
  "scope": "覆盖 crates/gecko-bidi、crates/web/src/rpc.rs、crates/webview2、crates/electron-gadget、crates/webkit；绝不引入常驻 stdio 管道 Frida Worker。",
  "execution_ref": "archive/T-147.md#t-147",
  "acceptance": "BiDi 单次多步连接复用（遇错即 poison、Preload 隔离）与 RpcWebBackend 去冗余附着单测通过；make check、clippy --lib -W unreachable_pub 与 make test-frida 全绿。",
  "acceptance_evidence": [
    "make check、clippy --workspace --lib --offline -- -D warnings -W unreachable_pub（0 告警）与 make test-frida（49/49）全绿；BiDi 单连接复用与 Preload 隔离单测、RpcWebBackend 去冗余附着单测全部通过。"
  ]
}
```

[执行归档](archive/T-147.md#t-147) · [M-010 规划](plans/milestone-10-core-hardening-and-calibration.md) · [D-030](DECISIONS.md#d-030)

<a id="t-148"></a>
### T-148 · web/runtime.js 静默 CSP 检测、Opt-in 样式/Shadow 与 XHTML/DOM 安全加固

```tracking-task
{
  "id": "T-148",
  "name": "web/runtime.js 静默 CSP 检测、Opt-in 样式/Shadow 与 XHTML/DOM 安全加固",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-010",
  "status": "done",
  "priority": "P0",
  "goal": "消除浏览器静默拦截 style-src 导致的假 applied 漏洞，支持显式 opt-in css_mode (adopted-stylesheet) 与 mount_mode (shadow)、补齐 XHTML/XML 命名空间安全，并在 dom.rs 拦截 iframe[srcdoc] TrustedHTML 沉槽。",
  "scope": "覆盖 web/runtime.js、crates/web/src/{bundle,dom,lib}.rs、tests/runtime.test.mjs 与 scripts/electron-smoke.mjs；禁止偷取宿主 CSP nonce 或内置 MutationObserver 守护。",
  "execution_ref": "archive/T-148.md#t-148",
  "acceptance": "runtime.test.mjs、crates/web 单测与真实 Electron 严格 style-src 'none' / adopted-stylesheet / shadow / XHTML 验证全绿；默认 v1 manifest 与 m8-v1 路径零回归。",
  "acceptance_evidence": [
    "make check（含 tests/runtime.test.mjs 15/15 与 crates/web 新单测）、clippy --workspace --lib --offline -- -D warnings -W unreachable_pub（0 告警）全绿。",
    "真实 macOS Electron 45.2.1（make test-electron，20/20 checks）实测 style-src 'none' 拦截默认 <style> 返回 PolicyBlocked（退出码 4、零节点残留）而 adopted-stylesheet 与 shadow 挂载/清理全部通过。"
  ]
}
```

[执行归档](archive/T-148.md#t-148) · [M-010 规划](plans/milestone-10-core-hardening-and-calibration.md) · [D-030](DECISIONS.md#d-030)

<a id="t-149"></a>
### T-149 · M-010 双端多引擎实机闭环（含 WebView2 附着降幅与自有 WPF/WinUI 3 验真）与文档收口

```tracking-task
{
  "id": "T-149",
  "name": "M-010 双端多引擎实机闭环（含 WebView2 附着降幅与自有 WPF/WinUI 3 验真）与文档收口",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-010",
  "status": "done",
  "priority": "P0",
  "goal": "在 macOS Apple Silicon 与联想 Windows x64 隔离环境完成 M-010 全工作区合同与多引擎实机闭环，验证 Firefox 160.0 真实标题与单连接复用、WebView2 33% 附着降幅与自有 WPF/WinUI 3 宿主，并同步文档关闭 M-010。",
  "scope": "macOS 实测 Electron/Firefox/Preparation/Frida；联想 Windows x64 隔离目录验证 check-workspace/windows-formal-smoke/Electron recipe/Win32+WinForms+WPF WebView2；同步架构/代码地图/双语 README 与归档，不启动用户商业软件、不自行推送远端。",
  "execution_ref": "archive/T-149.md#t-149",
  "acceptance": "双端归档 SHA-256 一致、全量检查与实机闭环全绿、make doc-check 与 tracking_check.py 零告警，T-146..T-149 与 M-010 完整归档关闭。",
  "acceptance_evidence": [
    "macOS Apple Silicon（025ce39）：make check、clippy --lib -W unreachable_pub（0 告警）、make test-frida（50/50）、make test-windows-format（7/7）、make test-validation-archives（147/147）、make check-workspace、make test-electron（20/20）、make test-recipe、make test-preparation（5/5）、make test-gecko（16/16）及 Firefox 160.0 M-010 专项实机（firefox-m010-0dVXGJ）全绿。",
    "联想 Windows x64（025ce39 归档 SHA-256 089f2d9b...，CLI SHA-256 9cae553b...）：check-workspace.mjs（injectra-contracts-prFuMh，132 Rust passed / 4 ignored）、clippy --lib -W unreachable_pub（0 告警）、152/152 归档与入口单测、windows-formal-smoke（runs\\win-formal-ESCDOZ）、Session 1 Electron recipe（desktop-runs\\recipe-b6b6bab543a54060a55486591bcc8b9b）与 Session 1 Win32+WinForms+自有纯 WPF 三宿主 WebView2 实机闭环（m010-win-verify\\wv2-triple-live\\result.json，33% 附着降幅 12→8 / 9→6、0x0 退出、0 ms 等待、LEFT_TASKS=0/LEFT_PROCS=0）全绿；WinUI 3 因缺 SDK 留作未实测边界。",
    "文档同步完成，make doc-check、make architecture-check 与 tracking_check.py --root . 全绿。"
  ]
}
```

[执行归档](archive/T-149.md#t-149) · [M-010 收口](archive/T-149.md#m-010) · [M-010 规划](plans/milestone-10-core-hardening-and-calibration.md) · [D-030](DECISIONS.md#d-030)

<a id="t-145"></a>
### T-145 · Frida 单测临时目录并发防重名与 M-009 远端同步

```tracking-task
{
  "id": "T-145",
  "name": "Frida 单测临时目录并发防重名与 M-009 远端同步",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "unplanned_reason": "用户在 M-009 收口后授权执行两项非阻塞收尾：消除 controller 单测临时目录微秒级碰撞并将已验收的 M-009 历史推送至 origin/main。",
  "goal": "为 crates/frida/src/controller/tests.rs 临时目录增加 AtomicU64 递增序号消除并发重名抖动，验证通过后将本地 main 同步至 origin/main。",
  "scope": "仅修改 #[cfg(test)] 下的 controller/tests.rs 与对应任务归档/发布映射，不修改运行时二进制，不创建 tag。",
  "execution_ref": "archive/T-145.md#t-145",
  "acceptance": "连续 5 轮 injectra-frida 单测、make check、clippy --lib -W unreachable_pub、make doc-check 与 tracking_check.py 全绿；本地 main 与 origin/main 零分叉。",
  "acceptance_evidence": [
    "bdb6cc8 消除 controller/tests.rs 临时目录并发碰撞，5/5 轮 injectra-frida 单测、make check 与 clippy --lib -W unreachable_pub（0 告警）全绿。",
    "归档与文档校验通过后推送至 origin/main。"
  ]
}
```

[执行归档](archive/T-145.md#t-145) · [M-009 收口](archive/T-144.md#m-009)

<a id="t-141"></a>
### T-141 · 无状态多操作配方、目标绑定别名与选择器诊断增强

```tracking-task
{
  "id": "T-141",
  "name": "无状态多操作配方、目标绑定别名与选择器诊断增强",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-009",
  "status": "done",
  "priority": "P0",
  "goal": "在保持 HostRecipe v1 / PayloadBinding v1 向后兼容的前提下，补齐配方层全生命周期操作、单次执行内目标身份绑定验证与可定位的选择器诊断信息，消除日常流程对瞬态 target_id 续传的依赖。",
  "scope": "覆盖 crates/web（TargetSelector 新谓词与诊断、page_state、公开 validate_id）、crates/application（DeliverySpec::Remove/List/Eval/State、bind_as/target_alias 运行期复验与 preflight_bindings）、crates/hosts（AcquisitionSpec extra_env 与 executable_override）、crates/cli（targets 过滤参数对齐、recipe compile --env 与 preflight）及 scripts/recipe-smoke.mjs 零句柄闭环回归。",
  "execution_ref": "archive/T-141.md#t-141",
  "acceptance": "现有 v1 配方与默认 JSON 零回归；新增 remove/list/eval/state、bind_as/target_alias 及漂移失败关闭、TargetSelector 排除/嵌套帧/大小写与失败诊断单测通过；make check、clippy --lib -W unreachable_pub、make test-electron 与升级后的 make test-recipe 全绿。",
  "acceptance_evidence": [
    "make check 全绿（19 crate 架构门与 D-010 10/32 反例 6/6、Rust/Node 全量测试通过）；cargo clippy --workspace --lib --offline -- -D warnings -W unreachable_pub 0 告警。",
    "macOS Electron 45.2.1 实机验收全通：make test-electron（electron-7wjhKb）与升级后的 make test-recipe（recipe-iXzzk1，含 7 步零句柄 bind_as->target_alias 全生命周期闭环与 TargetNotFound 诊断）。"
  ]
}
```

[执行归档](archive/T-141.md#t-141) · [M-009 规划](plans/milestone-9-general-multi-engine.md) · [D-029](DECISIONS.md#d-029)

<a id="t-142"></a>
### T-142 · 通用多引擎静态识别、PE 导入解析与运行态端口发现

```tracking-task
{
  "id": "T-142",
  "name": "通用多引擎静态识别、PE 导入解析与运行态端口发现",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-009",
  "status": "done",
  "priority": "P0",
  "goal": "补齐 QtWebEngine 一等识别与安全启动、macOS 多可执行与嵌套框架探测、Windows 零 unsafe PE 导入表与深层扫描、JCEF/Electron Fuses 识别及跨平台运行态回环端口/BiDi 探活。",
  "scope": "覆盖 crates/platform-macos、crates/platform-windows 与 crates/hosts（inspect/discover/companions），不添加应用品牌特判，不增加 D-010 正式策略数。",
  "execution_ref": "archive/T-142.md#t-142",
  "acceptance": "新增合成布局/PE 导入/QtWebEngine/JCEF/Fuse/回环探活单测通过；macOS 多可执行与嵌套 QtWebEngine/JCEF 可正确识别；运行中带调试口的 QtWebEngine/WebView2/Gecko 实例可复用；make check、clippy --lib -W unreachable_pub、make test-electron 与 make test-recipe 全绿。",
  "acceptance_evidence": [
    "make check 全绿（19 crate 架构门与 D-010 10/32 反例 6/6、Rust/Node 全量测试通过，含 PE32/PE64 导入解析、macOS 多可执行/嵌套框架、QtWebEngine、JCEF、Electron Fuse v1 与 BiDi 回环探活单测）；clippy --lib -W unreachable_pub 0 告警。",
    "macOS Electron 45.2.1 实机回归全通：make test-electron（electron-qTs3Sy）与 make test-recipe（recipe-fJiAF8）。"
  ]
}
```

[执行归档](archive/T-142.md#t-142) · [M-009 规划](plans/milestone-9-general-multi-engine.md) · [D-029](DECISIONS.md#d-029)

<a id="t-143"></a>
### T-143 · Windows WebView2 COM 跨框架线程编组、标题读取与稳定性泛化

```tracking-task
{
  "id": "T-143",
  "name": "Windows WebView2 COM 跨框架线程编组、标题读取与稳定性泛化",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-009",
  "status": "done",
  "priority": "P0",
  "goal": "修复 Windows WebView2 COM 辅助脚本对 Win32/WinForms/WPF/WinUI 3 通用性受限的结构性短板：按 UI 线程分组编组、消除超时回调 UAF、规范 COM 引用计数、补齐真实文档标题并解除大堆硬上限。",
  "scope": "覆盖 crates/webview2/helper/*.js、webview2_route.py 与 tests/frida/test_webview2_route.py；不强杀宿主进程，仅对实测验证过的能力声明升级。",
  "execution_ref": "archive/T-143.md#t-143",
  "acceptance": "Python 单元合同测试扩展并通过；联想 Windows x64 Session 1 Win32 与 WinForms 自有 WebView2 宿主实机回归通过（含真实标题筛选、多实例 AmbiguousTarget 与零残留）。",
  "acceptance_evidence": [
    "bab6ccd 落地按 STA UI 线程分组编组、超时回调保活、规范 COM 引用计数、真实 ICoreWebView2::get_DocumentTitle（槽 48）与跳过文件映射段的分块大堆扫描；macOS make test-frida 49/49 与 make check 全绿。",
    "联想 Windows x64 Session 1（8ee46f4 构建 CLI SHA-256 3cbf3797...，WebView2 Runtime 159.0.4402.78）实机双通：Win32（PID 16568）与 WinForms（PID 14020）自有宿主均在无 CDP/零监听下通过真实标题匹配（\"Owned T105 fixture\" == document.title）与 7 步零句柄配方闭环，退出后等待 0 ms；双实例歧义返回 AmbiguousTarget（退出码 3），任务/进程/目录残留均为 0。"
  ]
}
```

[执行归档](archive/T-143.md#t-143) · [M-009 规划](plans/milestone-9-general-multi-engine.md) · [D-029](DECISIONS.md#d-029)

<a id="t-144"></a>
### T-144 · M-009 文档同步与 macOS/Windows 双端多引擎全量验收收口

```tracking-task
{
  "id": "T-144",
  "name": "M-009 文档同步与 macOS/Windows 双端多引擎全量验收收口",
  "version": "v1",
  "mode": "lightweight",
  "milestone": "M-009",
  "status": "done",
  "priority": "P0",
  "goal": "同步 M-009 架构与使用文档，在 macOS Apple Silicon 与联想 Windows x64 隔离环境完成全工作区合同与多引擎真机回归，完成 M-009 归档收口。",
  "scope": "更新 host-mechanisms.md、boundaries.md、code-map.md、dev.md 与双语 README；macOS 与联想 Windows 隔离目录双向验证并核对归档 SHA-256，不触碰同步目录或用户应用，不自行推送远端。",
  "execution_ref": "archive/T-144.md#t-144",
  "acceptance": "双端全工作区检查、clippy --lib -W unreachable_pub、零句柄配方与多引擎真机回归全绿；文档、架构门禁与追踪校验零告警；T-141..T-144 与 M-009 完整归档关闭。",
  "acceptance_evidence": [
    "macOS Apple Silicon 全量验收通过：make check、clippy --lib -W unreachable_pub（0 告警）、make test-frida（49/49）、make test-windows-format（7/7）、make test-validation-archives（147/147）、make check-workspace、make test-electron（electron-qTs3Sy）、make test-recipe（recipe-fJiAF8）、make test-preparation（preparation-fixtures-sfTIP0）、make test-gecko（firefox-bidi-RGEYNF）、Firefox 160.0 web_ready_bidi 零重启复用与 7 款多引擎应用只读 inspect-app。",
    "联想 Windows x64 隔离验收通过（8ee46f4 归档 SHA-256 e00b06a7...，CLI SHA-256 3cbf3797...）：check-workspace.mjs（injectra-contracts-p1ibiB，136 Rust passed / 4 ignored）、clippy --lib -W unreachable_pub（0 告警）、147/147 离线归档、5/5 entry.test.mjs、windows-formal-smoke.mjs（runs\\win-formal-smMZqP）、Session 1 Electron recipe（desktop-runs\\recipe-aadc1bdc46a143769f1f418f208534c4）及 Session 1 Win32+WinForms 双 WebView2 实机闭环。",
    "架构文档、代码地图、dev.md、双语 README 与 releases.md 同步完成，make doc-check、make architecture-check 与 tracking_check.py --root . 零告警。"
  ]
}
```

[执行归档](archive/T-144.md#t-144) · [M-009 收口](archive/T-144.md#m-009) · [D-029](DECISIONS.md#d-029)

<a id="t-140"></a>
### T-140 · T-139 重构联想 Windows x64 实机回归与远端推送

```tracking-task
{
  "id": "T-140",
  "name": "T-139 重构联想 Windows x64 实机回归与远端推送",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户在 T-139 macOS 全量验收后明确要求推进联想 Windows x64 实机回归并推送验证后的主线基线至 origin/main。",
  "goal": "在联想 Windows x64 隔离环境补齐 T-139 重构后的全工作区合同、windows-formal-smoke、Electron recipe-smoke 与自有 Win32 WebView2 实机回归闭环，修复跨平台缺陷并同步推送至 origin/main。",
  "scope": "遵循 D-028 与双端编辑边界：所有源码修复在 macOS 主工作区完成并验证；联想主机仅在仓库外隔离目录 D:\\exe\\injectra-validation-20261112\\t140-win-verify 运行检查与自有宿主实测，不触碰同步目录或用户应用。",
  "execution_ref": "archive/T-140.md#t-140",
  "acceptance": "联想 Windows x64 通过 check-workspace.mjs、clippy --lib -W unreachable_pub、windows-formal-smoke.mjs（含 session attach-v8 与 4 布局 prepare/dev）、Session 1 Electron recipe-smoke.mjs 与自有 Win32 WebView2 免调试口回归（含多实例 AmbiguousTarget 与零残留核验），文档与追踪校验通过后推送至 origin/main。",
  "acceptance_evidence": [
    "在 macOS 修复 Windows clippy 暴露的 crates/asar/src/rewrite.rs:341 cfg(unix) 测试导入并提交 95bb25a；双端归档 SHA-256（b9b44c8b...）一致。",
    "联想 Windows x64 通过 check-workspace.mjs（injectra-contracts-JUIMtr，120 Rust passed / 4 ignored、19 crate、D-010 10/32、3 负对照、10 组 Node 测试、6+8 项 Python 合同）、clippy --lib -W unreachable_pub、147/147 离线归档测试与 5/5 entry.test.mjs。",
    "联想 Windows x64 实机全通：windows-formal-smoke.mjs（runs\\win-formal-rL2y2S）、Session 1 Electron recipe-smoke.mjs（desktop-runs\\recipe-4c920519b22c4c1d9007694f0c8ecb22）及 Session 1 自有 Win32 WebView2 回归（t140-win-verify\\wv2-live，0 ms 退出后关闭延迟、多实例 AmbiguousTarget 退出码 3、残留目录/进程/任务均为 0）；归档校验通过后推送至 origin/main。"
  ]
}
```

[执行归档](archive/T-140.md#t-140) · [关联重构 T-139](archive/T-139.md#t-139)

<a id="t-139"></a>
### T-139 · 全仓代码质量重构、内聚拆分与冗余清理

```tracking-task
{
  "id": "T-139",
  "name": "全仓代码质量重构、内聚拆分与冗余清理",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户明确要求暂停新功能推进，按 7 大软件设计原则与 23 种设计模式开展全仓代码质量评审、低耦合高内聚重构与冗余/死代码清理。",
  "goal": "分 6 个可独立验证与回退的阶段完成死代码与依赖清理、10 项已核实 Bug 根因修复、底层支撑 crate 抽取（platform-common/asar/ws-rpc）、高体量核心模块拆分（同步闭环 T-108）、WebSession ISP 扩展端口拆分、CLI 与多语言 Helper 收敛及外围测试/脚本整理。",
  "scope": "遵循 D-028，保持 core 零依赖、native D-004 独立、references D-006 不动、D-010 策略计数 10/32 不变及历史验收证据不可变；不混入 QtWebEngine 或配方 remove 新功能。",
  "execution_ref": "archive/T-139.md#t-139",
  "acceptance": "Phase 0 至 Phase 5 逐阶段小步提交，每阶段通过 make check 与专项回归；全仓重构收口时通过 make check、make check-workspace、clippy -W unreachable_pub、make test-frida/test-electron/test-recipe/test-preparation 及文档/代码地图同步。",
  "acceptance_evidence": [
    "分 6 个小步提交完成 Phase 0–5（4ee7754、ecd8a70、7050de2、3b87b55、218bd6f 及 Phase 5 收口提交）；工作区由 16 crate 演进为 19 crate（新增 platform-common/asar/ws-rpc），保持 core 零依赖、native D-004 隔离、references D-006 不动及 D-010 10/32 策略计数不变。",
    "macOS Apple Silicon 全量验收通过：cargo fmt、clippy --lib -W unreachable_pub、make check（121 Rust passed / 4 ignored、19 crate 架构门与 D-010 反例 6/6、doc-check 全可达）、make test-frida（47/47）、make test-windows-format（7/7）、make test-validation-archives（147/147）、make check-workspace（含 3 项负对照与 test_v8_attach）。",
    "macOS 实机回归全通：make test-electron（electron-cSi9bp）、make test-recipe（recipe-phha2K）、make test-preparation（preparation-fixtures-Mi1ACW 5/5 布局 + jsc 拒绝）；联想 Windows x64 实机回归（make test-windows 及真实 WebView2/V8 宿主）明确列为待验证项，未做跨平台外推。"
  ]
}
```

[执行归档](archive/T-139.md#t-139) · [D-028](DECISIONS.md#d-028) · [T-108](#t-108)

<a id="t-122"></a>
### T-122 · 联想 Windows 交互桌面与六款应用复验

```tracking-task
{
  "id": "T-122",
  "name": "联想 Windows 交互桌面与六款应用复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "blocked",
  "priority": "P0",
  "unplanned_reason": "T-121 在联想机 SSH 非交互会话未取得六款应用的可核对窗口，用户要求优先解决。",
  "goal": "验证交互桌面观测能力，逐项确认 6 个既有主场景的真实身份与可测范围。",
  "scope": "在 e73242a 上使用联想 Windows 原配置、同账号交互桌面和既有构建。只对可独立确认的空白测试目标执行，保留未验证原因。仅改验证和文档。",
  "execution_ref": "TODO.md#t-122",
  "acceptance": "核对会话、应用版本、可见窗口及其归属，按 6 项固定分母分别记录准入、行为和清理。可实测项核对独立页面回执，否则给出停止阶段及复核条件。确认临时任务注销、不影响既有实例和文件。",
  "acceptance_evidence": [
    "同一账号的联想 Windows 交互桌面可见。六款两轮均核对窗口归属，12 份应用记录含 202 个观察点；此前会话 0 共 48 个点没有主窗口句柄。",
    "初次交互桌面复核时尚无样本独立确认空白主场景及所需执行条件。正式写入 0 次，6 项未验证。按用户选择保留三款后台，临时任务复查为零。",
    "本次业务复核共 16 次应用运行、253 个原生观察点。Logseq、Folo、VS Code 匹配到预期区域线索，6 款均未独立确认可写的空白主场景。保留窗口与业务证据的差异。",
    "9edbe96 预登记的 P03-WIN 补充验证通过。Logseq 2.0.2.0 在原配置下正常退出后自动恢复同一专用空图谱，先做一次原生复核，再在两个新进程中分别完成失效目标拒绝、正式 CLI 挂载、点击、更新及移除。原首轮未验证保留，另五项仍受阻。",
    "998832b 登记的剩余五项已在原配置复核。VS Code 确认唯一选中欢迎标签和同一区域的无文件夹提示，持续 12632 ms。仍未核实个人会话隔离和全部非目标边界。其他四款未取得指定空资源证据，五项均未提交载荷。",
    "351efbf 登记的 W04-WIN 专项完成 4 次原配置启动。两次核实欢迎标签与空目录，连续 12877 和 9056 ms。未确认只对该测试区域可执行，VS Code 写入 0 次。自有 Electron 宿主多页面写入两轮通过，分母外单列。"
  ]
}
```

[后续十项实测](validation/t124/README.md) · [VS Code 专项](validation/t122/vscode/README.md) · [预登记](validation/t122/vscode/plan.md) · [剩余五项实测](validation/t122/five/README.md) · [Logseq 重启复验](validation/t122/logseq/README.md) · [D-026](DECISIONS.md#d-026)

```tracking-execution
{
  "id": "T-122/E-001",
  "name": "交互会话核验与原配置复测",
  "task_id": "T-122",
  "task_version": "v1",
  "status": "paused",
  "authorization": "2026-12-19 用户要求优先解决联想 Windows 交互桌面验证问题，直接操作 6 款软件，沿用原配置，不创建新环境，记录结果并同步文档，暂不改核心。 关闭窗口后用户明确保留 Anytype、墨刀、ZCode 后台，避免打断同步。 用户继续授权在原有配置下核对六款业务页面身份与持续就绪，争取在满足条件后实测，不改核心。 用户指定优先复核 Logseq 空图谱与主页面绑定，验证重启后实际行为，原有配置不变。 用户指定继续复核余下五项的业务身份、确定性绑定与可执行性。只用原配置，不创建新环境，不改核心代码。 继续核对 W04-WIN 欢迎窗口的确定性绑定与个人会话隔离，只用原配置，不新建环境或修改核心。 用户要求直接开展注入验证，沿用原配置，无需另行确认账号用途。",
  "scope": "遵循 D-026。同账号、非提权、临时交互验证，保护 Codex、账号、用户文件和其他应用。",
  "steps": [],
  "evidence": [
    "同一账号的联想 Windows 交互桌面可见。六款两轮均核对窗口归属，12 份应用记录含 202 个观察点；此前会话 0 共 48 个点没有主窗口句柄。",
    "初次交互桌面复核时尚无样本独立确认空白主场景及所需执行条件。正式写入 0 次，6 项未验证。按用户选择保留三款后台，临时任务复查为零。",
    "两次校准与全部应用回执已核对，离线验证测试在 macOS 与联想 Windows 各通过 15 项，未修改核心。",
    "ee5d0c5 登记本次范围。修正验证侧窗格标签漏检，增加分区、时序和辅助功能对照。按用户要求保留前轮三款后台，其他应用退出。16 份应用证据与 3 份校准摘要已匹配，双端各 23 项测试通过。",
    "9edbe96 预登记的 P03-WIN 补充验证通过。Logseq 2.0.2.0 在原配置下正常退出后自动恢复同一专用空图谱，先做一次原生复核，再在两个新进程中分别完成失效目标拒绝、正式 CLI 挂载、点击、更新及移除。原首轮未验证保留，另五项仍受阻。",
    "lgverify-43f4f4a5 和 lgrepeat-2ec7291f 的页面连续合格跨度分别为 4291、4314 ms。11 份回传摘要一致，测试图谱原地保留，Logseq 已退出，无临时作业残留。Mac 与 Windows 各 28 项验证测试通过。",
    "998832b 登记的剩余五项已在原配置复核。VS Code 确认唯一选中欢迎标签和同一区域的无文件夹提示，持续 12632 ms。仍未核实个人会话隔离和全部非目标边界。其他四款未取得指定空资源证据，五项均未提交载荷。",
    "17 份原记录、275 个观察点已关联，保留一次初始化读取错误。原状态下复查 VS Code 侧栏已恢复。三款前轮后台保留，临时作业零残留。双端各 34 项离线测试通过。",
    "W04-WIN 共 64 个窗口观察点。菜单干扰单列，3504 ms 出现第二个可见区域时中断计时。最后一次只读启动确认侧栏恢复。VS Code 已退出，三款后台保留，临时作业零残留。",
    "联想机自有 Electron 测试宿主沿用既有配置，分别写入主文档和同源子文档。两轮共 164 次 CLI 调用，48 组非目标读回无测试内容残留。另用正式 CLI 只读识别 VS Code 为 Electron 与 Chromium，修正摘要字段比较后核验一致。6 份运行原件与两份识别记录双端摘要一致，双端各 41 项离线测试通过。"
  ],
  "stop_reason": "Logseq 已单独通过。VS Code 在 T-124 取得独立证据，默认模式执行失败，声明式模式通过，不回填本批。Anytype、墨刀、ZCode、Folo 仍缺空白空间、设计区、无项目窗口或空订阅证据。"
}
```

<a id="t-138"></a>
### T-138 · 35 款已通过产品接入能力审计与独立复验

```tracking-task
{
  "id": "T-138",
  "name": "35 款已通过产品接入能力审计与独立复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户暂停扩样，要求区分正式产品能力与外围脚本贡献。",
  "goal": "审计固定 35 款历史链路，再用正式 CLI 及配置逐项独立复验，量化通用接入复用率与可核成本。",
  "scope": "从 e4a74c6 开始。保留历史、原配置与安全约束，不改核心。",
  "execution_ref": "archive/T-138.md#t-138",
  "acceptance": "35 项先审后测，保留每条路径和停止阶段，分开计算历史与独立 A/B、分层结果、额外配置和适配成本。",
  "acceptance_evidence": [
    "6052959 锁定 35 个历史通过产品。0c16acc 完成 63 条历史调用链审计，按产品 33 款为 C，2 款待核。",
    "6df3031、690e764、a408f7c、1315fc9、3ccffd8 归档独立轮与补查。31 启动、23 提交、21 完整，普通版 20/34、专用 1/1。12 A 和 9 B 均仍需续传正式句柄。",
    "b484a9a 汇总统计、逐项分工和成本。恢复 21 款原版，回收 13 款，8 款未完整保留。无核心变更，历史判定未覆盖。"
  ]
}
```

[执行归档](archive/T-138.md#t-138) · [逐项审计与独立复验](validation/t138/README.md) · [交互报告](validation/t138/report.html)

<a id="t-137"></a>
### T-137 · 普通版 WebKit 外部接入可行性验证

```tracking-task
{
  "id": "T-137",
  "name": "普通版 WebKit 外部接入可行性验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求进一步排查无需改动宿主、安全设置或增加应用插件的普通版通道。",
  "goal": "核对外部工具通过公开接口能够触达的层级与通用性，按实测划分接入边界。",
  "scope": "基线 8dcf93d，原有正式发行包、正常公开接口、现有配置。只改验证和文档。",
  "execution_ref": "archive/T-137.md#t-137",
  "acceptance": "按原有安全和行为边界直接执行可用项。保留停止阶段、自有目标证据、旧结论与增量统计，区分 UI 操作和正式 CLI。",
  "acceptance_evidence": [
    "ee6be98 登记普通版外部接入核查范围。122d6dc 归档自有标记读回、窗口查询返回码和普通版脚本字典证据。",
    "原 106 款正式判定不变。N146 按用户选择保留试用，仅读取原包字典。累计 107 款中 59 启动、41 正式提交、35 完整、4 部分、2 明确失败、66 未验证。",
    "未证明可跨普通版投送。未改动宿主、核心、安全设置或用户文件。"
  ]
}
```

[执行归档](archive/T-137.md#t-137) · [公开接口实测](validation/t137/README.md) · [交互矩阵](validation/t137/report.html)

<a id="t-136"></a>
### T-136 · WebKit 与 Tauri 普通发行版接入归因

```tracking-task
{
  "id": "T-136",
  "name": "WebKit 与 Tauri 普通发行版接入归因",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求分清 Injectra 与普通发行版宿主的限制，并核实通用方案。",
  "goal": "对齐实际 Web 区、官方入口、正式 CLI 接入与面板证据，给出可复核的限制与通用方案。",
  "scope": "从 cc1c1c8 开始。沿用原配置、安全和排除范围，仅验证和文档。",
  "execution_ref": "archive/T-136.md#t-136",
  "acceptance": "按实际可用条件完成普通版准入和对照，区分自有控件、运行时观察、静态判定与未决问题，按 ID 对账，给出复验条件。",
  "acceptance_evidence": [
    "0c2e444 登记普通版分层核查。fec4cc8 保存三款六轮观察、三组无连接 CLI 参数对照和四份历史回执的摘要核查。",
    "Typora 自有文档区与 Readest 网页区域满足持续观察，Hoppscotch 未满足。三款因无获准的正式 WebKit 会话均未提交。启动记录由 56 增至 59，产品数 106 和正式判定保持。",
    "区分发行包静态限制、会话能力和 CLI 提示问题。给出有宿主配合时的通用接口方案与复验条件，未修改产品和系统设置。"
  ]
}
```

[执行归档](archive/T-136.md#t-136) · [归因和方案](validation/t136/README.md) · [交互矩阵](validation/t136/report.html)

<a id="t-135"></a>
### T-135 · 主流非浏览器宿主实机补验

```tracking-task
{
  "id": "T-135",
  "name": "主流非浏览器宿主实机补验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户明确允许网易云音乐恢复播放及 Anki 默认首次初始化，要求重点推进四类宿主。",
  "goal": "验证 CEF 和 QtWebEngine 实际应用行为，核对普通版 WebKit 与 Tauri 正式 CLI 的可用条件。",
  "scope": "以 413213b 为基线，原配置、原 CLI，保留历史排除项。不扩展浏览器与 Electron，不改核心。",
  "execution_ref": "archive/T-135.md#t-135",
  "acceptance": "按原行为合同执行可测项，分离静态、首轮、补测、独立重启与恢复，按产品归并并记录回收。",
  "acceptance_evidence": [
    "02ffae7 登记实测范围。a3a1317 保存两款真实应用共五轮观察。网易云音乐首轮、重启通过。Anki 首轮未提交，牌组页补测和独立重启通过。",
    "3b961cb 归档三个普通版 WebKit 产品的静态准入、回收及增量报告。106 款中 56 启动、41 正式提交，35 完整、4 部分、2 明确失败、65 未验证。",
    "只卸载 QA 新装的 Anki，包占用 666087424 字节，确认应用与回执均已移除，未清除配置。"
  ]
}
```

[执行归档](archive/T-135.md#t-135) · [实机结果](validation/t135/README.md) · [交互矩阵](validation/t135/report.html)

<a id="t-134"></a>
### T-134 · 远端同步与主流宿主定向补验

```tracking-task
{
  "id": "T-134",
  "name": "远端同步与主流宿主定向补验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求推送所有本地提交，并调整 69 款未验证产品的优先级以补充主流非 Electron 宿主。",
  "goal": "核实远端同步，分层复查少样本宿主与实际应用，保留可核验增量。",
  "scope": "从 21489b8 的 106 款出发，原配置和先前排除项不变。仅验证、归档及获准的回收，不改核心。",
  "execution_ref": "archive/T-134.md#t-134",
  "acceptance": "本地全部分支提交在远端可达。69 个 ID 有明确取舍。可测产品有分轮回执，按宿主、引擎、页面归并，记录未测原因与回收。",
  "acceptance_evidence": [
    "推送原有 main 54 个提交及两个旧分支 7 和 28 个提交。三条同名引用逐项一致。53853e3 含本轮实测证据并已推送，核对时本地独有提交数为 0。",
    "7af9db2 与 9141f96 登记定向范围。原 69 款分组完整，Chrome 同名页与 Edge 内嵌区 4 次正式提交完整通过，含各一次独立重启。Edge 首轮未提交另存。",
    "106 款累计 55 启动、39 正式提交、33 完整、4 部分、2 明确失败、67 未验证。Anki 和网易云音乐仅静态核查，未获准的首次初始化和可能恢复播放不执行。无回收对象。"
  ]
}
```

[执行归档](archive/T-134.md#t-134) · [分层复验](validation/t134/README.md) · [交互矩阵](validation/t134/report.html)

<a id="t-133"></a>
### T-133 · macOS 主流应用兼容性有限补测与收口

```tracking-task
{
  "id": "T-133",
  "name": "macOS 主流应用兼容性有限补测与收口",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求按代表性和证据缺口做一次有限补测及一次集中复核后结束扩样。",
  "goal": "明确普通发行版、测试构建和已有历史证据各自可证明的范围，交付可复算的去重矩阵。",
  "scope": "以 ae3ea0e 为基线，保持原配置、全部排除项、工作会话与安全设置，不变更核心，不重复已知阻塞路径。",
  "execution_ref": "archive/T-133.md#t-133",
  "acceptance": "依预选名单核对版本、准入和可做的正式行为，新增通过时复测重启。保留旧判，分列未执行与明确失败，交付证据、历史交叉索引及磁盘账。",
  "acceptance_evidence": [
    "1cdf392 锁定 6 款。4 个上游发行标签未变，2 个本机程序只读识别成功，没有取得新准入条件。未启动、未连接或提交，未产生需要重启复验的新路径。",
    "按 ID 保留 106 个产品，37 款正式 CLI 投送，31 完整、4 部分、2 明确失败、69 未验证。历史 45 条正向证据涉及 30 款，分表保存。交互报告及 CSV 逐项对账。",
    "目录 37 个包，36 个元数据一致，OpenBoard 仅计名称。未下载安装应用，未卸载，回收 0 字节。按用户要求停止常规扩样。"
  ]
}
```

[执行归档](archive/T-133.md#t-133) · [兼容性收口](validation/t133/README.md) · [产品矩阵](validation/t133/matrix.csv)

<a id="t-132"></a>
### T-132 · macOS 普通发行版宿主覆盖与重启复验

```tracking-task
{
  "id": "T-132",
  "name": "macOS 普通发行版宿主覆盖与重启复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求从 T-131 继续补齐普通发行版与独立产品证据。",
  "goal": "按引擎和宿主缺口验证普通发行产品，分开统计初测和重启复验，核查四个已知异常。",
  "scope": "Mac 自有控件与正常测试接口。优先 WebKit、Tauri 和 NW.js，另查 CEF、QtWebEngine 与非浏览器 Gecko。保留原配置和历史证据，不改核心。",
  "execution_ref": "archive/T-132.md#t-132",
  "acceptance": "逐项记录来源、资格、实际界面与停止原因，新增正式路径条件允许时独立重启复验。保留首轮、盲区和清理证据，按产品复算历史及增量。",
  "acceptance_evidence": [
    "以 0f3681d 的 102 款为起点，新产品 4 款，新提交 3 款，正式 CLI 完整通过净增 1 款。OpenBoard 内置浏览器首轮与重启完整通过，PageEdit 部分通过，Brackets 正式应用失败，EdrawMind 未验证。",
    "核实旧 4 项、Firefox PDF 阅读器、Zotero 和群晖新版。SDK、特殊构建和静态证据没有冒充普通发行版完整通过。未补齐的入口与重测条件逐项保留。",
    "fa6170d 先归档 OpenBoard 两次退出和恢复。卸载前比对官方镜像发现包内配置差异，停止卸载。原 33 个包与新增 4 个均在盘，未处理共享依赖、原缓存或用户资料。"
  ]
}
```

[执行归档](archive/T-132.md#t-132) · [实测报告](validation/t132/README.md) · [归因和限制](validation/t132/review.md) · [安装与回收](validation/t132/recovery.md)

<a id="t-131"></a>
### T-131 · macOS 多宿主正式 CLI 外部注入复验

```tracking-task
{
  "id": "T-131",
  "name": "macOS 多宿主正式 CLI 外部注入复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户明确要求 WebKit、Tauri 和 NW.js 以正式 Injectra CLI 验证，SDK 对照不计通过。",
  "goal": "从进程外核实正式 CLI 在指定平台、宿主、页面和构建上的实际控件效果与边界。",
  "scope": "Mac 本机获准的正常接口、自有控件，保留用户数据与配置，仅两份专用 QA 构建允许 CLI 自动创建临时 HOME。保持产品核心和历史证据不变。",
  "execution_ref": "archive/T-131.md#t-131",
  "acceptance": "记录正式 CLI 身份、样本来源、主目标与对照、动作及独立读回、清理与退出。独立宿主、产品测试构建、普通发行版分别计数。回收确认通过且不再使用的 QA 软件，保留未验证项与不确定性。",
  "acceptance_evidence": [
    "6dcb36b 归档同一正式 CLI 的两份完整读回。W131 为独立双页宿主，N133 是 bd board 的上游原生测试构建，未通过 WebDriver 交付。正式 CLI 完整通过的去重产品增加 1 款。",
    "NW.js 在 Pinegrow 有正式目标发现，另 5 款取得正式静态识别。未取得可操作的独立普通页面，NW.js 控件行为仍未验证。",
    "核验两类构建与监听退出后，清理专属产物。临时 HOME 授权仅限本次两份专用构建，未修改日常安装、核心代码和既有批次。"
  ]
}
```

[执行归档](archive/T-131.md#t-131) · [正式 CLI 报告](validation/t131/README.md) · [限制与新增样本](validation/t131/nwjs.md)

<a id="t-130"></a>
### T-130 · macOS 外部注入覆盖与 Sigil 交互复核

```tracking-task
{
  "id": "T-130",
  "name": "macOS 外部注入覆盖与 Sigil 交互复核",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求延续 T-129，优先补 WebKit、Tauri 和 NW.js 的实际外部注入，并排查 Sigil 点击。",
  "goal": "核实能从独立控制端向已存在的明确目标交付控件的路径，复核 Sigil 交互缺口。",
  "scope": "Mac 本机获准的正常测试接口和无副作用自有控件。沿用原配置，保护用户数据、在用实例、后台及安全设置，不改核心或回填历史。",
  "execution_ref": "archive/T-130.md#t-130",
  "acceptance": "标明实际引擎和宿主、接入入口、页面归属与独立行为。区分正式 CLI、其他受支持的外部对照、内嵌和未执行。保留首轮、补测、退出、卸载或保留依据及已知限制。",
  "acceptance_evidence": [
    "8 款产品中 6 款新增，独立宿主分列。cmux 发行版和 bd board 的上游原生测试构建各有一条完整外部 SDK 对照，正式 CLI 本轮复测 Sigil，保留部分通过。",
    "Sigil 按钮命中、对照控件、原预览的脚本媒体状态和 2.8.7 源码均已核对。Pinegrow 的 NW.js 页面发现和未提交原因独立留存。",
    "已核实退出和安装回收。卸载 cmux，清理 bd board 专属构建产物。其他应用或安装介质按证据和授权边界保留。未改动核心、既有测试入口或历史记录。"
  ]
}
```

[执行归档](archive/T-130.md#t-130) · [实测报告](validation/t130/README.md) · [Sigil 交互原因](validation/t130/sigil.md)

<a id="t-129"></a>
### T-129 · macOS 多引擎应用实测与测试安装回收

```tracking-task
{
  "id": "T-129",
  "name": "macOS 多引擎应用实测与测试安装回收",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求补充非 Electron 实际应用，并优先回收 T-128 新装且已完整通过的应用。",
  "goal": "增加 macOS 不同引擎和宿主内实效证据，回收符合条件的本批专用安装。",
  "scope": "T-128 新装的 46 款及新选应用。保持原配置与用户资料、缓存、共享依赖和在用会话。只用获准的正常测试接口，验证自有面板。不改核心和旧批次。",
  "execution_ref": "archive/T-129.md#t-129",
  "acceptance": "逐项记录身份、动作、恢复、卸载前后及空间测量。按产品、层级、宿主、实际引擎分列首轮、补测和未测原因。测试线与安装回收线合计同时最多两款。",
  "acceptance_evidence": [
    "首轮见 873bad4，补查单列。8 款中 4 款实际提交正式 CLI 面板，完整通过 3、部分通过 1、明确失败 0、未验证 4。ONLYOFFICE 启动页、编辑器父页、正文子帧三层均通过，父页负对照见 91173e1。Waterfox、LibreWolf 为自有网页。Sigil 仅部分通过。",
    "dbd75ac 对账原批 46 款并移除 17 款。连同后续回收共 20 款，QA 目录仍有 31 款。已核实各次回执、保留条件、测试文档与空间变动。",
    "验证侧修正 XHTML 根节点读取，保留原始错误和交互读回。未变更核心或旧批次。"
  ]
}
```

[执行归档](archive/T-129.md#t-129) · [覆盖报告](validation/t129/README.md) · [回收记录](validation/t129/recovery.md)

<a id="t-128"></a>
### T-128 · macOS 主流 Web UI 应用分层兼容性复验

```tracking-task
{
  "id": "T-128",
  "name": "macOS 主流 Web UI 应用分层兼容性复验",
  "version": "v2",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求在 T-127 之外扩大真实应用和引擎覆盖，按产品去重，不设通过数量目标。",
  "goal": "扩大受控应用内扩展验证的产品、类别、框架与实际引擎覆盖，区分行为结果和测试入口限制。",
  "scope": "仅 macOS 原安装或可信来源安装，使用已有支持接口与自有测试控件。全局并行应用不超过两款，不改核心或历史结果。",
  "execution_ref": "archive/T-128.md#t-128",
  "acceptance": "全部候选均有版本、来源、首轮处置。逐次记录可验证的层级、动作和恢复。分开统计首轮与补测并汇总不确定性。 v2 按独立行为证据判定，采样间隔仅作质量数据，复核既有超限项，保留 v1 结果。",
  "acceptance_evidence": [
    "锁定的 85 款均核实在盘版本与来源。首轮按 1e83b02 保留，20 款另有补测或复核。29 款实际提交面板，26 款完整通过、2 款部分通过、1 款明确失败、56 款未验证。69 次启动均有恢复证据。",
    "4518ddb 分离采样质量和行为结果。176 条历史记录未发现可据间隔单独改判的项。本批 ZCode 改计完整通过，Mattermost 仍有颜色偏差，Xmind 实际失焦且未提交。已按产品、引擎、层级和具体路径分别记录。"
  ],
  "previous_versions": [
    "v1"
  ]
}
```

[执行归档](archive/T-128.md#t-128) · [实机报告](validation/t128/README.md) · [采样复核](validation/t128/sampling.md)

<a id="t-127"></a>
### T-127 · 双端真实应用注入能力复验

```tracking-task
{
  "id": "T-127",
  "name": "双端真实应用注入能力复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户明确以 Injectra 实际注入能力为目标，不要求空白业务页。",
  "goal": "在可安全使用的原配置页面验证测试面板，不改动业务数据。",
  "scope": "Mac Folo 重启，继续 P06、P08、P14 双端及 P04-WIN。只操作测试面板，保留原后台与既有场景记录。",
  "execution_ref": "archive/T-127.md#t-127",
  "acceptance": "按实际命中页面记录挂载、样式、交互、更新、移除、恢复和未测原因。",
  "acceptance_evidence": [
    "Mac Folo 1.19.0 重启两轮通过。Anytype 分别在标签栏及主内容页通过，墨刀在本地标签栏通过，ZCode 在工作台通过。六轮挂载、点击、更新和移除均有独立页面状态。",
    "联想 Windows Folo 沿用 T-126 两轮回执。其余三款保留后台，Windows Xmind 上次停在协议页，本轮未写入。Mac Folo 已恢复常规启动。"
  ]
}
```

[实机报告](archive/T-127.md#t-127)

<a id="t-126"></a>
### T-126 · Folo 真实页面注入能力验证

```tracking-task
{
  "id": "T-126",
  "name": "Folo 真实页面注入能力验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户澄清目标是验证 Injectra 注入能力，原空订阅场景不能代表全部业务页。",
  "goal": "在真实 Folo 页面上验证完整的注入与恢复行为。",
  "scope": "原配置、固定测试按钮、独立记录平台和页面，不改变订阅或核心。",
  "execution_ref": "archive/T-126.md#t-126",
  "acceptance": "实际宿主可核对，独立验证拒绝、挂载、交互、更新、移除及重启，未执行平台给出边界。",
  "acceptance_evidence": [
    "联想 Windows 上 Folo 1.17.0 的访客文章页两次独立启动均完成正式 CLI 挂载、点击、更新、移除，12 组独立读回。两份原件摘要匹配，退出后进程和临时作业为零。",
    "Mac 1.19.0 在用实例无已启用的测试入口，未写入。原空订阅场景单独保留。"
  ]
}
```

[实测记录](archive/T-126.md#t-126)

<a id="t-125"></a>
### T-125 · Folo 双端原配置专项复验

```tracking-task
{
  "id": "T-125",
  "name": "Folo 双端原配置专项复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求单独重试 T-124 中的 Folo。",
  "goal": "核实双端当前实际订阅列表是否为空，符合条件才执行原行为合同。",
  "scope": "仅 P16，沿用原配置，不改订阅或账号，不在个人内容上写入。",
  "execution_ref": "archive/T-125.md#t-125",
  "acceptance": "两端各记录当前状态、空列表证据或具体停点和恢复结果。",
  "acceptance_evidence": [
    "P16-MAC 复用 Folo 1.19.0 的在用窗口，订阅管理页显示 4 项。P16-WIN 1.17.0 重新启动后，末段 17 点同时出现空内容和引导订阅。两端均未写入。",
    "Mac 已返回文章页。Windows 测试窗口、进程与临时作业均为零，回传摘要一致。"
  ]
}
```

[双端记录](archive/T-125.md#t-125)

<a id="t-124"></a>
### T-124 · 剩余十项双端原配置实机复验

```tracking-task
{
  "id": "T-124",
  "name": "剩余十项双端原配置实机复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "T-123 核对原 13 项后仍有 10 项没有完整行为，用户要求连续实测并集中归因。",
  "goal": "逐项实机复核 Mac 四项、联想 Windows 六项，在符合空白角色和执行范围的真实窗口验证完整行为。",
  "scope": "仅原配置和明确属于测试的空白目标。保留在用实例和同一批后台，不改核心，不选协议、操作账号或用户文件。单项受阻就转下一项。",
  "execution_ref": "archive/T-124.md#t-124",
  "acceptance": "十个 ID 都有本轮证据、停点或行为结果，明确版本、重启与复显差别。实测按原合同核对负对照、读回及移除，受阻项集中归因。复核文件与进程并同步文档。",
  "acceptance_evidence": [
    "原十项各有当次实机证据。Mac 4 项、联想 Windows 6 项。9 项未满足真实空白页面条件，未提交载荷。联想 VS Code 默认模式两次 PolicyBlocked，原清单记执行失败。",
    "独立声明式 DOM 对照沿用相同测试内容，在 VS Code 1.149.1 的空白欢迎工作台两轮通过，退出后重新绑定。联想机 25 份记录和 8 个对照文件摘要一致，三款后台保留，临时作业为零。双端各 62 项离线测试通过。"
  ]
}
```

[实机报告](validation/t124/README.md) · [十项结论](validation/t124/results.csv) · [执行记录](archive/T-124.md#t-124)

<a id="t-123"></a>
### T-123 · 双端真实应用原配置连续复验

```tracking-task
{
  "id": "T-123",
  "name": "双端真实应用原配置连续复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "用户要求优先推进可直接实测的真实应用，Mac 可先行，单项阻塞留待批末统一处理。T-122 的范围固定为联想机六款。",
  "goal": "复核两端当前安装情况，按可测性连续验证原配置下的真实空白业务页面，集中记录尚未验证项。",
  "scope": "继承 D-026，使用原安装与原配置，限空白测试窗口和自有测试资料。不改核心、不以测试宿主替代真实应用，不改变旧批次结论。",
  "execution_ref": "archive/T-123.md#t-123",
  "acceptance": "按原样本 ID 登记安装、在用、版本差异及分批处置。真实应用运行逐次保留身份、行为与恢复证据，跳过原因明确。复核摘要及双端记录，原有后台不受影响。",
  "acceptance_evidence": [
    "按原样本 ID 核对 51 项，实际启动 13 项。7 个组合各完成两轮真实注入，6 项仅原生观察，38 项逐一保留跳过原因。Mac draw.io 新版本与 Xmind 补测单列，保留原版及未写入的首轮结果。",
    "14 轮均完成失效目标拒绝、挂载、按钮交互、同 ID 更新和移除。84 组读回，Xmind 另有 24 组非目标观察，均无残留。两端既有测试图摘要不变，联想机 28 份回传记录摘要相符，临时作业为零。",
    "原有三组后台保留。Windows Figma 测试窗口已关闭并保留后台，Mac Figma 退出后另有新进程，未干预。双端各通过 53 项离线测试。"
  ]
}
```

[原配置条件](validation/t123/plan.md) · [双端报告](validation/t123/README.md) · [处置表](validation/t123/results.csv) · [执行记录](archive/T-123.md#t-123)。

<a id="t-121"></a>
### T-121 · 十三项未验证场景双端复验与验证方法改进

```tracking-task
{
  "id": "T-121",
  "name": "十三项未验证场景双端复验与验证方法改进",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "unplanned_reason": "承接已完成的 T-120，独立复核其全部 13 项未验证场景。",
  "goal": "用主角色、持续就绪和独立重启证据判断 13 项是否可测，避免以临时可见或默认示例代替目标。",
  "scope": "macOS 6 项、联想 Windows 7 项。仅在自有空白、独立可恢复的测试实例上复验；增加只处理脱敏观测的离线判定与测试，保留历史记录，不改核心。",
  "execution_ref": "archive/T-121.md#t-121",
  "acceptance": "13 项逐项有版本、停点、复核结论和证据。三类验证规则有正反例，并以实机观察复核。首次、补充与重启前后可区分，未授权或歧义时不提交，测试实例退出与清理可核对。",
  "acceptance_evidence": [
    "T-120 的 13 项按 ID 对齐。用户指定原配置后按 D-026 分批记录。首次均未验证，P05-MAC 独立补测通过。Xmind 两端未确认完整候选集合，原生 UI 与 Windows 进程证据单列。",
    "两端各 10 项离线测试通过，10 个窗口共 158 个时点可重放。补测核对失效目标、同 ID 更新及清理。12 份 Windows 回执摘要一致，复查测试进程退出。"
  ]
}
```

[原预登记](validation/t121/plan.md) · [D-026](DECISIONS.md#d-026) · [实测结果](validation/t121/README.md) · [执行记录](archive/T-121.md#t-121)。

<a id="t-120"></a>
### T-120 · 主流桌面应用隔离复验与验证方法校验

```tracking-task
{
  "id": "T-120",
  "name": "主流桌面应用隔离复验与验证方法校验",
  "version": "v1",
  "mode": "lightweight",
  "priority": "P0",
  "status": "done",
  "unplanned_reason": "M-008 已关闭。用户要求继续深入验证主流软件，先解决实测与判定质量问题，另立独立批次。",
  "goal": "用可隔离的真实桌面应用复核已有正例及多候选、角色未确认等缺口，区分页面已就绪、执行通过和受阻。",
  "scope": "在 2e9ac95 上复用原构建和测试内容。先登记 t120-v1 子集与规则，再在 macOS 和联想 Windows 逐项复核，保存负对照和清理证据。保留 m8-v1，不改产品代码。",
  "execution_ref": "archive/T-120.md#t-120",
  "acceptance": "双端真实应用有独立运行记录，逐项核对角色与隔离。比较同款、首轮、复验和未验证原因，核验歧义及失效目标、同 ID 更新和移除。结果能从脱敏证据复算，未确认恢复不能收口。",
  "acceptance_evidence": [
    "72e2968 先登记 9 对同款及 Windows 版 VS Code。Mac 首轮完整通过 3/9，联想 Windows 3/10。豆包和 draw.io 双端首轮通过，豆包两端各两轮均通过。13 项未验证保留。",
    "31 份应用记录、51 次行为观察、213 条候选观察与 10 份浏览器对照已归档。六次失效目标均正确拒绝，测试实例退出已复核。Mac 离线同名双页对照 4/4，联想机该对照未具备就绪条件。"
  ]
}
```

[批次与判据](validation/t120/plan.md) · [实测与对照](validation/t120/README.md) · [执行记录](archive/T-120.md#t-120)。

<a id="t-114"></a>
### T-114 · 双端真实应用样本清单与验收口径锁定

```tracking-task
{
  "id": "T-114",
  "name": "双端真实应用样本清单与验收口径锁定",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-008",
  "goal": "建立 macOS Apple Silicon 与联想 Windows x64 的可复核候选、正式样本和同款配对清单。",
  "scope": "承接 T-112，核对安装版本、应用身份、页面、授权和隔离条件。预先登记主场景、执行版本、分母、排除与重试规则。不做正式页面测试。",
  "execution_ref": "archive/T-114.md#t-114",
  "acceptance": "历史来源逐项可对账，两端豆包各有不可替换的主场景。确定双端同款和跨产品复用对照、单端补充集及独立对照。首个正式结果前锁定版本化清单和判据，留存摘要与变更规则。",
  "acceptance_evidence": [
    "2026-12-19，m8-v1 对账 69 个候选、138 条平台记录。macOS 确认单一版本 45 项，联想 Windows 56 项。入组 20 对同款与 11 个 Windows 补充项。",
    "豆包主聊天页为 P01-MAC 2.41.12、P01-WIN 2.40.18，各预排两轮。P02、P03 为复用对照。D-025 锁定输入摘要、准入条件、判据与分母，正式复验 0 次。"
  ]
}
```

[验收明细](plans/milestone-8-cross-app-validation.md#t-114) · [清单与判据](validation/m8-v1/README.md) · [锁定摘要](validation/m8-v1/lock.md) · [D-025](DECISIONS.md#d-025) · [执行记录](archive/T-114.md#t-114)。

<a id="t-115"></a>
### T-115 · macOS 真实应用复验与豆包主页面验收

```tracking-task
{
  "id": "T-115",
  "name": "macOS 真实应用复验与豆包主页面验收",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-008",
  "goal": "验证 macOS 当前安装版本在应用自身页面上的通用执行与清理。",
  "scope": "依赖 T-114，先验豆包，再按同款配对集及 macOS 补充集推进。按应用逐项留证，浏览器自有页和测试宿主分列。",
  "execution_ref": "archive/T-115.md#t-115",
  "acceptance": "满足规划中 macOS 真实应用最低证据要求。豆包新建两次独立主页面记录，逐项核对绑定、页面、更新、清理与用户状态。全表有结论或明确缺口，保留首轮与复验。",
  "acceptance_evidence": [
    "m8-v1 的 20 项均有首轮结论。11 项启动，2 项完整通过、1 项部分通过、17 项未验证。豆包 2.41.12 两轮主聊天页完整通过。",
    "draw.io 首轮及 Logseq 绑定独立空图谱后补测通过。定制 Chromium、Electron 均有真实页面证据，失效目标被正确拒绝，测试实例退出已复核。"
  ]
}
```

[验收明细](plans/milestone-8-cross-app-validation.md#t-115) · [双端实测](validation/m8-stage2/README.md) · [逐项结论](validation/m8-stage2/results.csv) · [执行记录](archive/T-115.md#t-115)。

<a id="t-116"></a>
### T-116 · 联想 Windows 真实应用复验与豆包主页面验收

```tracking-task
{
  "id": "T-116",
  "name": "联想 Windows 真实应用复验与豆包主页面验收",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-008",
  "goal": "在联想 Windows x64 独立验证同款应用及 Windows 特有宿主的真实页面行为。",
  "scope": "依赖 T-114，使用同源 Windows 本机构建，先验豆包，再按同款配对集及 Windows 补充集推进。保护既有会话与基础设施，单列执行路线。",
  "execution_ref": "archive/T-116.md#t-116",
  "acceptance": "满足规划中联想 Windows 真实应用最低证据要求。豆包新建两次独立主页面记录，核对本机二进制、实际后端、页面更新清理与实例状态。全表可与 macOS 配对，未测、失败和复验分列。",
  "acceptance_evidence": [
    "m8-v1 的 31 项均有首轮结论。19 项启动，2 项完整通过、1 项部分通过、28 项未验证。豆包 2.40.18 首轮非目标集合变化，部分通过，第二轮完整通过。",
    "联想机本地构建和 22 份运行记录摘要核对一致。draw.io 首轮及 Logseq 空图谱补测通过。定制 Chromium、Electron 均有真实页面证据，失效目标正确拒绝，临时任务与测试实例无残留。"
  ]
}
```

[验收明细](plans/milestone-8-cross-app-validation.md#t-116) · [双端实测](validation/m8-stage2/README.md) · [逐项结论](validation/m8-stage2/results.csv) · [执行记录](archive/T-116.md#t-116)。

<a id="t-117"></a>
### T-117 · 双端差异归因与通用机制复用评估

```tracking-task
{
  "id": "T-117",
  "name": "双端差异归因与通用机制复用评估",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-008",
  "goal": "区分共性缺口、平台或版本差异、应用限制及验证工具问题。",
  "scope": "依赖 T-115 与 T-116 的双端证据。逐对解释差异，核对是否改动执行器或引入专用逻辑，对照 D-010 登记策略。只形成归因与处置建议。",
  "execution_ref": "archive/T-117.md#t-117",
  "acceptance": "豆包有双端对照。每项未通过、未知或不可比记录均可回指证据、影响范围与复核条件。确认回归需可比对照；证据不足明确标注。共性建议列出受益产品与回归判据。",
  "acceptance_evidence": [
    "对照豆包四轮、20 对同款及 11 个单端补充项，逐项回指 51 条首轮结论、37 份运行记录和 66 次观察。未启动项保留准入依据及空运行 ID。",
    "45 项未验证中，22 项优先核对环境与场景、14 项优先核对验证工具、9 项待分辨。无一提交测试内容，不能确认核心回归。已按 D-010 区分机制复用和应用准备，登记改进范围、成本与回归条件。"
  ]
}
```

[验收明细](plans/milestone-8-cross-app-validation.md#t-117) · [归因报告](validation/m8-stage3/README.md) · [逐项归因](validation/m8-stage3/attribution.csv) · [执行记录](archive/T-117.md#t-117)。

<a id="t-118"></a>
### T-118 · 兼容性基线归档与后续版本回归规则

```tracking-task
{
  "id": "T-118",
  "name": "兼容性基线归档与后续版本回归规则",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-008",
  "goal": "固化可从逐项证据重新计算、可与后续版本比较的双端基线。",
  "scope": "依赖 T-117，核对双端分母、同款配对结果、覆盖率与复用率。更新兼容性总表、验证入口和交付映射，保留历史批次。",
  "execution_ref": "archive/T-118.md#t-118",
  "acceptance": "按规划独立复算逐端与配对统计，抽核两端豆包和跨产品对照，列明未验证及不可比范围。定义下一版本复跑、漂移和基线变更规则，满足 M-008 关闭条件后归档。",
  "acceptance_evidence": [
    "按样本与首轮结果、按样本与实际运行两条路径复算一致。Mac 覆盖率 2/20、完成率 3/20、配置复用率 N/A，Windows 分别为 2/31、3/31、0/8。同款通过 1/20 对。",
    "核对 37 份原记录、66 条观察、四个计数边界及退出证据。已归档配对表、指标、下版可比范围与漂移规则，明确风险归属。"
  ]
}
```

[验收明细](plans/milestone-8-cross-app-validation.md#t-118) · [双端基线](validation/m8-baseline/README.md) · [回归规则](validation/m8-baseline/regression.md) · [执行记录](archive/T-118.md#t-118)。

<a id="t-113"></a>
### T-113 · M-008 跨应用通用性复验与兼容性基线规划

```tracking-task
{
  "id": "T-113",
  "name": "M-008 跨应用通用性复验与兼容性基线规划",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "unplanned_reason": "用户在 T-112 复核后要求先规划 M-008，规划交付独立于后续实测。",
  "goal": "明确四阶段依赖、双端真实应用复验与豆包必测条件、覆盖和复用指标以及收口证据。",
  "scope": "仅更新 docs 内规划、任务、决策与导航。不改代码，不采集新样本，不执行实测。",
  "acceptance": "规划、权威任务定义和验收标准一致。两端豆包分别可追溯，后续里程碑和任务均未启动，文档与追踪检查通过。",
  "execution_ref": "archive/T-113.md#t-113",
  "acceptance_evidence": [
    "M-008 按四阶段五项任务登记，豆包在 macOS 与联想 Windows 各自要求主页面首测和独立复验。计划已记录对照范围、计数反例、风险边界和关闭条件。",
    "核对 T-114 至 T-118 与 D-024 的版本、依赖、锚点和状态。无实测记录迁移，文档、任务追踪与差异校验通过。"
  ]
}
```

[规划执行归档](archive/T-113.md#t-113) · [M-008 规划](plans/milestone-8-cross-app-validation.md) · [D-024](DECISIONS.md#d-024)。

<a id="t-112"></a>
### T-112 · 跨应用通用性证据核对与当前版本复验

```tracking-task
{
  "id": "T-112",
  "name": "跨应用通用性证据核对与当前版本复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "unplanned_reason": "M-007 后用户要求对照已公开的验证结果复核通用性，原始批次不能直接代表当前版本。",
  "goal": "核对历史安装与页面验证记录，区分当前版本的受控复验和原应用逐项复现。",
  "scope": "只读核对历史证据。用 7329cfd 在 macOS 上复验已安装的 Chrome、Edge、独立 Firefox 发行版及自有 Electron、CEF、NW.js 测试宿主。使用独立配置和自有页面，不修改既有应用实例、历史样本或稿件。",
  "acceptance": "按批次注明可核对的应用数、通过条件和缺失证据。新样本逐项保留结果和失败原因，不能用受控宿主替代原应用，不能因重试改变分母。",
  "execution_ref": "archive/T-112.md#t-112",
  "acceptance_evidence": [
    "逐项对齐历史 41 个应用名和三个专项，定位 36 个不同范围的页面正向记录。Windows 38 项首轮和六份补测逐一核对。尚未恢复 macOS 38/38 的统一证据。",
    "7329cfd 三个浏览器在同一自有页面合同上各通过两轮，三个独立测试宿主分别通过。原始失败、目标标题差异和未验证范围保留。"
  ]
}
```

[执行归档](archive/T-112.md#t-112) · [实测与证据核对](validation/cross-app-recheck.md)

<a id="t-111"></a>
### T-111 · M-007 收口文档同步与远端推送

```tracking-task
{
  "id": "T-111",
  "name": "M-007 收口文档同步与远端推送",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "unplanned_reason": "用户在 M-007 验收后要求更新文档、提交并推送当前分支。待同步的 main 同时包含 M-006 的交付。",
  "goal": "使远端 main 包含两个已关闭里程碑的代码、验收证据和交付映射。",
  "scope": "核对 b945652 至 4cec2b2 的 16 个待推送提交，更新项目导航与交付记录，仅快进推送 origin/main。",
  "acceptance": "文档、任务追踪和提交差异检查通过，远端 main 回读包含交付提交，不改变其他分支或标签。",
  "execution_ref": "archive/T-111.md#t-111",
  "acceptance_evidence": [
    "M-006、M-007 的代码基线与收口提交已登记。origin/main 从 b945652 快进至 590794a，远端回读与本地交付提交一致。"
  ]
}
```

[同步与核验记录](archive/T-111.md#t-111)

<a id="t-110"></a>
### T-110 · M-006/M-007 工程加固方案与验收基线修订

```tracking-task
{
  "id": "T-110",
  "name": "M-006/M-007 工程加固方案与验收基线修订",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "unplanned_reason": "用户采纳 T-109 评审，要求在实施前同步修订两个里程碑的规划。",
  "goal": "以常见场景复用和执行正确性为准，明确 M-006 收口条件与 M-007 必做项、条件项。",
  "scope": "仅修订规划、决策、任务版本、验收和导航，保留 T-103 及历史证据，不改产品代码、测试或 CI 配置。",
  "execution_ref": "archive/T-110.md#t-110",
  "acceptance": "T-109 结论可追溯到有效决策与 T-105 至 T-108 的新定义。计划与状态一致，文档、任务追踪和差异检查通过。",
  "acceptance_evidence": [
    "按 D-022 修订两个里程碑与四项任务的 v2 验收条件。已核对任务成员、优先级、旧版映射、决策替代链和 T-103 执行证据，文档及追踪检查通过。"
  ]
}
```

[修订与验证记录](archive/T-110.md#t-110) · [D-022](DECISIONS.md#d-022)

<a id="t-109"></a>
### T-109 · M-006/M-007 工程加固方案通用性评审

```tracking-task
{
  "id": "T-109",
  "name": "M-006/M-007 工程加固方案通用性评审",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "unplanned_reason": "用户要求评审 T-104 交付的跨里程碑规划，重点是常见场景的复用收益与覆盖边界。",
  "goal": "区分影响既有契约的缺口与可后移的覆盖、性能和维护工作。",
  "scope": "对照 fe46354 的七份文档、现有实现与实测记录，核对 T-105 至 T-108。只记录评审，不变更原方案、验收口径或产品代码。",
  "execution_ref": "archive/T-109.md#t-109",
  "acceptance": "列明各项建议的依据、反例、验证边界与优先级，评审记录可从任务入口定位。",
  "acceptance_evidence": [
    "评审归档列明 T-105 至 T-108 的取舍与验收反例。受控夹具复现两类局部未执行误报及指纹快路径假命中，隔离环境复核两组 Node 依赖与 26 项测试。进程归属仅静态核对。"
  ]
}
```

[评审与执行证据](archive/T-109.md#t-109)

<a id="t-102"></a>
### T-102 · 声明式目标选择器（TargetSelector）与歧义阻断

```tracking-task
{
  "id": "T-102",
  "name": "声明式目标选择器（TargetSelector）与歧义阻断",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-006",
  "goal": "在 web/application/cli 落地零新依赖声明式 TargetSelector（URL/Title/PageContext/基数），0 命中报 TargetNotFound、ExactOne 多命中立即报 AmbiguousTarget。",
  "scope": "新建 crates/web/src/selector.rs（纯 Rust 迭代线性 glob、ContextFilter、MatchCardinality、deny_unknown_fields），新增 application::select_targets_wait 与 web_contract 契约测试，在 CLI targets 增加向后兼容可选过滤参数。",
  "execution_ref": "archive/T-102.md#t-102",
  "acceptance": "TargetSelector 单测、application 契约测试与 targets 过滤回归及全量检查通过。",
  "acceptance_evidence": [
    "crates/web/src/selector.rs 与 crates/application/src/lib.rs（select_targets_wait）单测及 web_contract 9/9 通过，严格 fail-closed 覆盖 TargetNotFound 与 AmbiguousTarget。",
    "sh scripts/cargo.sh fmt --all && make check && make test-frida（43/43）&& make test-windows-format（7/7）全部通过。"
  ]
}
```

[执行归档](archive/T-102.md#t-102)

<a id="t-101"></a>
### T-101 · 启动链解耦与双层宿主结构指纹

```tracking-task
{
  "id": "T-101",
  "name": "启动链解耦与双层宿主结构指纹",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-006",
  "goal": "在 core/hosts 落地 ErrorKind::RecipeStale/AmbiguousTarget、L1(ExeDigest)+L2(HostFingerprint) 双层宿主结构指纹、DataDirPolicy 与不重扫 inspect_app 的缓存式会话获取原语。",
  "scope": "扩展 crates/core 错误语义与 crates/hosts Cargo.toml 既有 sha2 边；新建 crates/hosts/src/{fingerprint.rs,acquire.rs}；更新 inspect.rs（host_fingerprint/exe_digest/launch_plan_for_host）与 discover.rs（discover_running_for_executable 与 acquire_loopback_from_cached_host），保持既有 CLI/API 100% 向后兼容。",
  "execution_ref": "archive/T-101.md#t-101",
  "acceptance": "L1 FastHit 跳过 inspect_app、L2 模拟小版本变更返回 Renewed、架构变更返回 RecipeStale(NotExecuted)、acquire 拒绝瞬态字段且 UserProfile 不注入隔离目录，全部单测与 make check 通过。",
  "acceptance_evidence": [
    "crates/core ErrorKind::RecipeStale/AmbiguousTarget（2/2）与 crates/hosts/src/{fingerprint.rs,acquire.rs,inspect.rs,discover.rs}（hosts 10/10）单测及 16 crate 架构门检通过。",
    "make check（159 Markdown/1456 链接、clippy -D warnings、WKWebView 8/8、Gecko parsed-html 3/3、Rust workspace 全绿、runtime.test.mjs 8/8）、make test-frida（43/43）与 make test-windows-format（7/7）全部通过。"
  ]
}
```

[执行归档](archive/T-101.md#t-101)

<a id="t-103"></a>
### T-103 · 两段式无状态配方协议（HostRecipe + PayloadBinding）与端到端验证

```tracking-task
{
  "id": "T-103",
  "name": "两段式无状态配方协议（HostRecipe + PayloadBinding）与端到端验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-006",
  "goal": "落地 HostRecipe v1、PayloadBinding v1 与 injectra recipe compile|verify|run，并在真实 Electron 45.2.1 完成端到端验证与文档同步。",
  "scope": "新建 hosts/recipe.rs、application/recipe.rs 与 cli/recipe.rs；新增 scripts/recipe-smoke.mjs（覆盖 L1/L2/Stale、单次启动挂载 3 份 Binding、UserProfile 复跑已有实例与 AmbiguousTarget）与 Makefile test-recipe；同步架构/开发文档与状态簿（保留未连 Windows 实机的诚实边界说明）。",
  "execution_ref": "archive/T-103.md#t-103",
  "acceptance": "macOS 全量 check/test-frida/test-windows-format/test-electron/test-recipe 与 tracking_check/git diff --check 全部通过。",
  "acceptance_evidence": [
    "阶段 3 的配方 v1、顺序执行和 macOS Electron 45.2.1 原始验收见 recipe-qRAFki。534f22c 复测 recipe-BDAhNp、electron-9zj3TL 通过，Windows 共同验收引用 T-105/E-001 与 T-105/E-002。",
    "受控 WebView2 独立路线和双端 CDP 均有实机证据。文档、任务追踪和 Git 差异检查通过。"
  ]
}
```

[执行归档](archive/T-103.md#t-103) · [双端验证](validation/m6-recipe.md)。

<a id="t-104"></a>
### T-104 · 综合架构审查缺口归属与 M-006/M-007 工程加固规划

```tracking-task
{
  "id": "T-104",
  "name": "综合架构审查缺口归属与 M-006/M-007 工程加固规划",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "goal": "将全仓综合架构审查暴露出的契约、性能、CI 门禁、大模块体量与公开文档缺口按风险等级拆分为 M-006 收口补强阶段（T-105）与 M-007 工程加固里程碑（T-106..T-108），写入 docs 形成可执行蓝图。",
  "scope": "更新 docs/plans/milestone-6-deterministic-recipe-replay.md，新建 docs/plans/milestone-7-engineering-hardening.md 与 docs/archive/T-104.md，登记 D-021、M-007 与 T-104..T-108 并同步 tasks.md 和 docs/README.md；不改动产品源码。",
  "execution_ref": "archive/T-104.md#t-104",
  "acceptance": "M-006 补强设计与 M-007 三阶段规划文档结构完整、验收句柄清晰，make doc-check、tracking_check.py 与 git diff --check 全部通过。",
  "acceptance_evidence": [
    "更新 docs/plans/milestone-6-deterministic-recipe-replay.md（阶段 4 T-105 详细规格）并新建 docs/plans/milestone-7-engineering-hardening.md（M-007 三阶段 T-106..T-108 详细规格与非目标边界）。",
    "登记 D-021、M-007、T-104..T-108 并更新 docs/README.md 与 docs/tasks.md 路由，make doc-check 与 tracking_check.py 校验全绿。"
  ],
  "unplanned_reason": "用户在 M-006 阶段 3 macOS 实测完成后发起全仓综合审查，并要求将审查发现的加固方案在 docs 中拟定立项。"
}
```

[执行归档](archive/T-104.md#t-104)

<a id="t-105"></a>
### T-105 · L1 附属包联合哨兵、多步配方聚合确定性与 Windows 实机闭环

```tracking-task
{
  "id": "T-105",
  "name": "L1 附属包联合哨兵、多步配方聚合确定性与 Windows 实机闭环",
  "version": "v3",
  "previous_versions": [
    "v1",
    "v2"
  ],
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-006",
  "goal": "使整条配方的执行反馈与目标实际进度一致，独立判定临时资源归属，按关键结构输入校验宿主并完成双端复核。",
  "scope": "以 T-103@v1 交付物为输入，无需等待其关闭。application 保留逐目标和预载进度，CLI 聚合错误，hosts 与 CLI 判定进程处置。补齐 L1 附属包哨兵、L2 复核和旧配方兼容，在受控夹具及 macOS、联想 Windows 验证。按 D-023 单独验证未开启 CDP 的自有 WebView2 测试宿主，其余范围沿用 v2。",
  "acceptance": "未执行、已有执行和结果未知分别为 3/4/5，覆盖首份多目标部分失败、预载后失败和后续绑定失败。仅回收本次拥有且无目标提交的临时隔离子进程，保护新旧 UserProfile，回收失败可见。等长同秒清单换入口及选中组件切换触发复查，兼容业务改动可直通，旧配方证据缺失转 L2。按 M-006 矩阵完成双端检查与实机验收。独立 webview2 路线须命中已启动的自有实例，在无 CDP 条件下完成配方重放、宿主独立观察、移除清空与存活核验。",
  "execution_ref": "archive/T-105.md#t-105",
  "acceptance_evidence": [
    "4f3a2e5、6d3cd9a、534f22c 修订复合进度、进程归属和双层指纹。macOS recipe-BDAhNp 与 Windows recipe-nuJnkJ 验证两类首步失败和部分执行，旧配方、清单与组件变化另有合同证据。",
    "D-023 的自有 Win32 宿主实测 wv-m6-20261219-0144-win32，未开启 CDP。相同配方在两个独立实例上通过挂载、页面观察、移除和存活断言。WinForms 对照两次在连接阶段失败，结论限于 Win32 样本。"
  ]
}
```

[执行归档](archive/T-105.md#t-105) · [双端验证](validation/m6-recipe.md) · [v2 归档](archive/T-105-v2.md#t-105)。

<a id="t-106"></a>
### T-106 · 公开入口文档对齐、Windows 全工作区 CI 门禁与 D-010 策略清单机检

```tracking-task
{
  "id": "T-106",
  "name": "公开入口文档对齐、Windows 全工作区 CI 门禁与 D-010 策略清单机检",
  "version": "v2",
  "previous_versions": [
    "v1"
  ],
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-007",
  "goal": "对齐公开能力和验证边界，在无项目缓存的 Windows 上验证整个工作区并检查 D-010 清单的完整性。",
  "scope": "M-006 关闭后同步中英文 README、docs/README 和策略口径。保留 workflow_dispatch，按工具链声明和两份锁文件准备 Web 与 Windows 测试依赖。架构检查核对策略标识、路径、正式路线、准备入口和数量阈值。",
  "acceptance": "公开文档与 CLI 和证据一致。干净 Windows 实跑全部 16 crate 的 Clippy、测试、架构检查与指定 Node/Python 集合，缺 jsdom 或 resedit 应显式失败。已知策略漏登、重复、失效路径与违规第 33 项均被拦截，同机制新增应用不增计数。云端作业另列实跑状态。",
  "execution_ref": "archive/T-106.md#t-106",
  "acceptance_evidence": [
    "380d587 在 macOS arm64、联想 Windows x64 的隔离检查均退出 0。各 93 项 Rust 测试通过，4 项显式实机测试按原规则忽略，7 个 Node 文件 26 项、WebView2 Python 合同 4 项、策略测试 6 项均通过。",
    "已核对中英文 README 各 21 条 CLI 示例，验证缺 jsdom 和 resedit 的失败路径。D-010 登记 10/32，漏项、重复、无效路径和第 33 项均被拒绝。工作流静态检查通过，未触发 GitHub Actions。"
  ]
}
```

[双端验收与执行归档](archive/T-106.md#t-106) · [验收标准](plans/milestone-7-engineering-hardening.md#t-106) · [D-022](DECISIONS.md#d-022)。

<a id="t-107"></a>
### T-107 · Frida 请求目录有界治理与 WebView2 按需性能优化

```tracking-task
{
  "id": "T-107",
  "name": "Frida 请求目录有界治理与 WebView2 按需性能优化",
  "version": "v2",
  "previous_versions": [
    "v1"
  ],
  "mode": "lightweight",
  "status": "done",
  "priority": "P2",
  "milestone": "M-007",
  "goal": "使已结束请求可控回收，保护仍在运行的请求，保持动态目标选择和执行反馈正确。",
  "scope": "T-106@v2 验收后推进请求目录治理、动态目标合同与受控 Windows 回归。分开测量直接指定目标与配方重放，只有重复开销可复现且影响正常使用时才实施性能优化。",
  "acceptance": "成功请求结束后清理临时目录，已结束的失败现场按明确上限留存，超时仍活跃或归属未明的目录受保护。复核失配、延迟出现、新增匹配页的歧义与多目标部分失败。记录测量结论及优化前后收益或暂缓原因，1+N 仅供固定样本比较，双端回归通过。",
  "execution_ref": "archive/T-107.md#t-107",
  "acceptance_evidence": [
    "同宿主基线和隔离对照确认额外等待发生在 CLI 退出后。4e280bb 双端合同与 Windows 两轮最终实测通过，成功目录无残留，失败现场按完成证据修剪。",
    "保留逐次目标复核。未引入快照复用或固定调用次数要求。适用范围、完整日志摘要和未覆盖场景见 validation/m7-webview2-latency.md。"
  ]
}
```

[执行归档](archive/T-107.md#t-107) · [双端验证](validation/m7-webview2-latency.md)。

<a id="t-108"></a>
### T-108 · 核心高体量模块（hosts / gecko-bidi）按单一职责内聚拆分

```tracking-task
{
  "id": "T-108",
  "name": "核心高体量模块（hosts / gecko-bidi）按单一职责内聚拆分",
  "version": "v2",
  "previous_versions": [
    "v1"
  ],
  "mode": "lightweight",
  "status": "done",
  "priority": "P3",
  "unplanned_reason": "D-022 将原 M-007 第三阶段调整为独立候选。维护压力尚需按模块分别确认，未触发时不阻塞 M-007。",
  "goal": "按实际维护问题拆分 hosts 或 gecko-bidi 的私有职责，减少跨职责修改与回归。",
  "scope": "优先观察 hosts 的宿主判定与会话归属。gecko-bidi 按自身变更和耦合证据单独评估。仅触发模块进入实施，保持 16 crate 结构、公开 API、机器输出和错误语义，更新代码地图。",
  "acceptance": "启动时记录触发证据、涉及模块和前置回归基线。对触发范围核对职责边界、公开行为、依赖方向、代码地图、双端全量测试及相关实机用例，列明未触发范围。文件行数不能单独触发或证明验收。",
  "execution_ref": "archive/T-139.md#t-108",
  "acceptance_evidence": [
    "随 T-139（D-028）完成全仓架构评审，确认 hosts（inspect.rs 1,314 行 / discover.rs 1,213 行存在预扫描冗余、参数过载与职责交织）与 gecko-bidi（lib.rs 1,121 行混杂传输、身份编码、帧树与预载）均触发维护与耦合拆分条件。",
    "在 7050de2（抽离 ws-rpc/asar/platform-common）与 3b87b55（拆分 hosts/inspect/*、hosts/discover/* 与 gecko-bidi/{identity,session,tests}）完成两模块内聚拆分，同步更新 docs/architecture/boundaries.md 与 docs/architecture/code-map.md，保持公开 API、错误语义、--machine 契约与 D-010 10/32 策略计数不变。",
    "通过 macOS 全量 make check、clippy --lib -W unreachable_pub、make check-workspace 及 Electron/Recipe 实机回归；联想 Windows x64 实机回归留待 Windows 主机随 T-139 一并核验。"
  ]
}
```

[执行收口](archive/T-139.md#t-108) · [T-108@v2 验收明细](plans/milestone-7-engineering-hardening.md#t-108) · [D-022](DECISIONS.md#d-022) · [D-028](DECISIONS.md#d-028)。

<a id="t-098"></a>
### T-098 · Windows 大规模 Web 桌面应用正式 CLI 实测普查

```tracking-task
{
  "id": "T-098",
  "name": "Windows 大规模 Web 桌面应用正式 CLI 实测普查",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-005",
  "goal": "在联想 Windows（DESKTOP-F4B6E6C）全程使用 M-004 正式 CLI 对存量全部 Web 桌面应用与新装多引擎代表应用开展真实页面注入普查，产出可核验的真实通过率、需登录协同清单与通用引擎缺陷输入。",
  "scope": "Wave 1 对联想 Windows 全量存量桌面软件执行只读 inspect-app/discover 及非运行态隔离正式 CLI 实测（严守不触碰基础设施与用户运行中进程），并核对安装 Wave 2 跨 Electron/Tauri-WebView2/CEF/Gecko/原生对照的多引擎候选，同步兼容性矩阵并收口归档；需登录与活跃保留项移交后续协同/T-100 闭环。",
  "execution_ref": "archive/T-098.md#t-098",
  "acceptance": "完成全量存量应用 Wave 1 实测矩阵与 Wave 2 候选核验；完成 Wave 2 安装应用实测与结果分类汇总，无遗留测试进程或用户运行实例干扰。",
  "acceptance_evidence": [
    "3697fd8 / e65b0d7 落地 3 项 O(1) 核心识别与 DOMContentLoaded 有界等待修复并双端通过，使 Wave 1 复测新增通过 5 项（Quark、TraeSoloCN、Xmind、CockpitTools、CodexSwitcher）及 Figma V8 附着验证。",
    "Wave 1（45 项）+ Wave 2（20 项候选，12 项已装）合计 41 项隔离实测中 27 项完整通过正式 CLI（含 6/7 Tauri/WebView2、20/26 Electron 及 ZenBrowser gecko-bidi），精准暴露 Hoppscotch 首屏跳转、LibreWolf 系统访问策略、BaiduNetdisk/WeCom/Telegram 延迟 WebView 等共性缺口。",
    "详细实证数据写入 docs/validation/m5-windows-census.md 并索引至 docs/compatibility/current-matrix.md 与 docs/validation.md（提交 a5dbe47），零残留任务/进程。"
  ]
}
```

[执行归档](archive/T-098.md#t-098)

<a id="t-099"></a>
### T-099 · 运行期动态生命周期与文档预载护航原语

```tracking-task
{
  "id": "T-099",
  "name": "运行期动态生命周期与文档预载护航原语",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-005",
  "goal": "针对真实应用普查中暴露的原生登录壳延迟创建 WebView（native_pre_webview → web_ready）与跨导航/重建失注问题，在核心协议层补齐有界等待与声明式文档初始化预载能力。",
  "scope": "扩展 web 契约与 runtime.js waitMs、cdp（Page.addScriptToEvaluateOnNewDocument + Target.setAutoAttach）、gecko-bidi（script.addPreloadScript + 系统访问 PolicyBlocked 映射）、hosts（launch-plan Gecko 系统访问开关、Windows UTF-16LE DevToolsActivePort 与 wait_for_host_stage）、application 与 cli（session wait / targets --wait-ms / preload），保持 Unknown 不自动盲目重放语义并完成 macOS 与 Windows 双端实测。",
  "execution_ref": "archive/T-099.md#t-099",
  "acceptance": "在真实或可控延迟 WebView / 跨导航 Electron 与 Firefox / Windows Hoppscotch 与 LibreWolf 场景中通过自动预载与独立清理，并完成 macOS 与 Windows 回归。",
  "acceptance_evidence": [
    "提交 a22ad9c 与 clippy 修复 c98d088 落地运行期有界等待（runtime.js waitMs、hosts wait_for_host_stage、targets --wait-ms、session wait）、CDP/BiDi 文档预载与生命周期监听（preload）及 MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1 / UTF-16LE 标记扫描；macOS make check、Frida 39/39、Windows format 7/7、Electron 45.2.1 smoke 18/18 及 verify_t099_macos.mjs（Electron + Firefox 160.0）全通过。",
    "联想 Windows（c98d088）全量 Rust/Node（26/26）编译测试与实机 verify_t099_win.mjs 全通过（0 残留任务/进程）：Chrome/Doubao custom-chromium 识别、Hoppscotch 闪屏 Unknown 边界与主页重加载 preload、LibreWolf about:home 全链路、Zen Browser 跨导航 gecko-bidi preload 与 Quark session wait + preload 均实测通过。"
  ]
}
```

[执行归档](archive/T-099.md#t-099)

<a id="t-100"></a>
### T-100 · Windows 免重启组件层通用桥接与 M-005 闭环复测

```tracking-task
{
  "id": "T-100",
  "name": "Windows 免重启组件层通用桥接与 M-005 闭环复测",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-005",
  "goal": "先以独立探针评估 Windows 已运行 WebView2/CEF 宿主组件层（ICoreWebView2 COM / libcef C API）O(1) 免重启接入可行性并按结论收敛核心支持，同时联合用户辅助登录完成 M-005 首轮失败/未测应用复测收口。",
  "scope": "Stage 1 落地 gecko-bidi 连接超时收口与 Doubao 主可执行优先修正（b411481）；隔离探针 P-001 实证 CEF 后接入定界与 WebView2 COM 免重启桥接并经批准晋升为 crates/webview2（1e29bbe）；完成双端全量检查及无调试口真实 WebView2 宿主 CLI 闭环复测；需人工登录的应用留作按需复测项。",
  "execution_ref": "archive/T-100.md#t-100",
  "acceptance": "组件层探针给出明确实证结论，M-005 复测报告与双端全量检查通过。",
  "acceptance_evidence": [
    "b411481：gecko-bidi 连接期超时 session.end 释放（4/4）与 platform-windows select_executable 避让 User Data 更新器（7/7 + 联想 Windows Doubao inspect-app）。",
    "隔离探针 P-001（closed / promote-implementation）与 D-019：明确拒绝 6 份实装 libcef.dll 均无全局后枚举且耦合 cef_api_hash 的 CEF 后接入，验证 /GR- 下冻结 IID_ICoreWebView2 + PE .pdata 动态定位方案。",
    "1e29bbe + docs/archive/T-100.md#t-100：crates/webview2（--backend webview2 --app|--pid）并入 16 crate 架构，通过 macOS 全量 check/frida/electron 与联想 Windows cargo/Node 26/26/webview2_route 4/4 及无调试口 pot.exe/hoppscotch-desktop.exe 全链路 CLI 闭环验收（需登录项留为可选后续）。"
  ]
}
```

[执行归档](archive/T-100.md#t-100)

<a id="t-097"></a>
### T-097 · M-004 里程碑发布映射与远端推送

```tracking-task
{
  "id": "T-097",
  "name": "M-004 里程碑发布映射与远端推送",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将已通过双端验证收口的 M-004（基线 3bcbdfb）登记至发布映射、创建第四个注解式里程碑 tag 并推送至 origin 远端仓库。",
  "scope": "更新 docs/releases.md 新增 milestone/agent-discovery-frames-and-gecko-bidi 映射，新建 docs/archive/T-097.md 归档并同步 TODO/tasks 索引；运行文档/架构/追踪校验并提交后，创建 annotated tag 并推送 main 与新 tag 至 origin，回读核对 refs 与提交 SHA 一致；不改动产品源码，不移动既有 tag。",
  "acceptance": "docs/releases.md 与 archive/T-097.md 准确记录 M-004 双端验收范围与基线提交；本地 make doc-check、make architecture-check、tracking_check.py 与 git diff --check 全绿；origin/main 与远端 tag milestone/agent-discovery-frames-and-gecko-bidi 解引用 SHA 与本地完全一致。",
  "execution_ref": "archive/T-097.md#t-097",
  "acceptance_evidence": [
    "docs/releases.md 新增 milestone/agent-discovery-frames-and-gecko-bidi（基线 3bcbdfb，汇总 T-094..T-096 与保留边界）；docs/archive/T-097.md、TODO.md 与 tasks.md 同步完成。",
    "本地校验全绿提交后，创建 annotated tag milestone/agent-discovery-frames-and-gecko-bidi 并推送至 origin/main，远端 refs 回读一致。"
  ],
  "unplanned_reason": "2026-12-14 用户明确批准将本地 M-004 成果推送至远端并创建第 4 个里程碑标签。"
}
```

[执行归档](archive/T-097.md#t-097)

<a id="t-093"></a>
### T-093 · 建立第四个里程碑与面向 Agent 通用化规划文档

```tracking-task
{
  "id": "T-093",
  "name": "建立第四个里程碑与面向 Agent 通用化规划文档",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将用户校准后的通用型演进方向（Agent 零胶水进程/引擎发现、嵌套帧树支持、自定义 Chromium/Gecko 覆盖与时机切层引导）登记为第四个里程碑（M-004），同步概念台账、决策、任务与导航文档。",
  "scope": "更新概念台账并通过校验；新建 M-004 规划与 T-093 归档，登记 D-017、M-004 与 T-094..T-096 成员任务并同步 tasks/README/requirements 导航；不改动产品源码。",
  "acceptance": "~/.codex ledger 与 doc-check 通过；M-004 规划、D-017 决策、TODO 里程碑与 T-093..T-096 任务结构完整且 make doc-check / tracking_check.py 全绿。",
  "execution_ref": "archive/T-093.md#t-093",
  "acceptance_evidence": [
    "概念台账新增面向 Agent 自动发现与 O(1) 通用底层插桩切层两条判据，ledger-refresh 与 doc-check 通过。",
    "新增 docs/plans/milestone-4-general-agent-engine.md 与 docs/archive/T-093.md，登记 D-017、M-004 及 T-093..T-096，同步 tasks.md、README.md 与 requirements.md。"
  ],
  "unplanned_reason": "用户结合 M-003 评审与通用注入/逆向讨论提出三方面架构缺口校准并要求立即推进落地。"
}
```

[执行归档](archive/T-093.md#t-093)

<a id="t-094"></a>
### T-094 · Agent 原生进程与引擎自动发现及零胶水会话附加

```tracking-task
{
  "id": "T-094",
  "name": "Agent 原生进程与引擎自动发现及零胶水会话附加",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-004",
  "goal": "消除调用方与 Agent 手写 OS 脚本获取 PID、主可执行文件路径和 V8 引擎 DLL 路径的胶水负担，实现只读运行态发现与一步受控 attach-v8 / launch。",
  "scope": "在 crates/platform-windows 新增纯 Rust（零 unsafe）PE .edata MSVC V8 导出表解析与 find_v8_modules，并在跨平台 platform crate 补齐只读进程/模块枚举；在 crates/hosts 新增 discover_running（识别 web_ready_cdp/web_engine_loaded/native_pre_webview/not_running、排除 --type=* 辅助进程并扫描活动 CDP 端口）、Windows V8 自动解析器与受控 loopback launch；升级 crates/frida 支持精确路径或唯一短模块名，在 CLI 落地 session discover、升级 session attach-v8 支持 --app/--pid 并在 session launch 支持 --route cdp。",
  "execution_ref": "archive/T-094.md#t-094",
  "acceptance": "PE .edata 单测通过；macOS 与 Windows 实机验证 session discover 区分主进程与辅助进程并识别活动端口；仅传 --app 或 --pid 即可完成单主实例一步 attach-v8（多主实例时 NotExecuted 返回候选 PID），session launch --route cdp 通过真实就绪检查且不终止既有用户会话。",
  "acceptance_evidence": [
    "crates/platform-windows/src/pe.rs 实现零 unsafe PE .edata MSVC V8 导出表解析与 PE32/64 单测，crates/hosts/src/discover.rs 落地 discover_running、resolve_windows_v8_target 与 launch_loopback_session。",
    "crates/frida 与 crates/cli 落地 session discover、attach-v8 --app|--pid 与短模块名匹配及 session launch --route cdp。",
    "macOS clippy -D warnings、workspace 单测及真机 session discover / launch --route cdp / 冲突保护（run t094-macos-0L3T3F）通过；Windows 实机验证随 M-004 收口统一核验。"
  ]
}
```

[执行归档](archive/T-094.md#t-094)

<a id="t-095"></a>
### T-095 · 嵌套帧树（iframe / OOPIF / webview）寻址与隔离执行

```tracking-task
{
  "id": "T-095",
  "name": "嵌套帧树（iframe / OOPIF / webview）寻址与隔离执行",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P0",
  "milestone": "M-004",
  "goal": "使 Injectra 在不破坏现有单主帧 CLI 输出与 dev 自动选择的前提下，原生发现并隔离执行同进程 iframe、跨源 OOPIF 与 Electron webview 子帧。",
  "scope": "扩展 crates/web PageContext（MainFrame / SubFrame / GuestView）与 WebBackend::targets_with_frames 默认方法，保持唯一 web/runtime.js 不变；扩展 crates/cdp（/json/list iframe/webview + Page.getFrameTree + Runtime.executionContextCreated main-world contextId）、crates/bootstrap（${wcId}_frame_${proc}_${rout} 独立世代追踪与 pagehide 失效）及 crates/electron-gadget；在 CLI targets 新增 --include-frames，并通过真实 Electron 45.2.1 同源/跨源嵌套帧端到端验收。",
  "execution_ref": "archive/T-095.md#t-095",
  "acceptance": "默认 targets 输出保持 id/title/url 字段且单窗 dev 自动选择保持兼容；targets --include-frames 准确发现 SubFrame/GuestView；同源 iframe 与跨源 OOPIF 在真实 Electron 45.2.1 完成隔离 apply/list/eval/remove 与独立世代失效验证，Bootstrap 单测/烟测与双端 make check 通过。",
  "acceptance_evidence": [
    "crates/web、crates/application、crates/cdp、crates/bootstrap、crates/electron-gadget 与 crates/cli 完成 PageContext 多帧模型、targets --include-frames 与各后端子帧主世界/独立世代执行，保持单一 web/runtime.js 与默认 targets/dev 完全兼容。",
    "macOS workspace 测试（含 CDP/Bootstrap 子帧合同测试）、make test-web（7/7）、make test-frida（39/39）、Electron 45.2.1 同源/跨源 OOPIF 实机烟测（run electron-BmaqPv）及五布局 preparation-smoke（run preparation-fixtures-EMwrDn）全部通过。"
  ]
}
```

[执行归档](archive/T-095.md#t-095)

<a id="t-096"></a>
### T-096 · 通用宿主二进制覆盖扩展与正式 gecko-bidi 后端

```tracking-task
{
  "id": "T-096",
  "name": "通用宿主二进制覆盖扩展与正式 gecko-bidi 后端",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-004",
  "goal": "摆脱对固定目录命名的依赖，基于通用二进制特征覆盖自定义 Chromium 与 Gecko 宿主，为静态受限路线提供结构化时机切层引导，并将 gecko-bidi 正式纳入产品 CLI 与 crate 架构。",
  "scope": "在 crates/hosts 新增基于 BMH 二进制特征标记（remote-debugging-port + DevToolsActivePort）的 HostFamily::CustomChromium 与 HostFamily::Gecko 识别，并在 RouteAssessment 输出结构化 reason_codes 与 suggested_routes；新建 crates/gecko-bidi（WebBackend/WebSession、SubFrame 递归树、drop 时强制 session.end 释放）；注册 15 crate 架构白名单与 D-010 9/32 策略计数，在真实 Firefox 160.0、Quark.app 及双端全量回归验证后收口 M-004。",
  "execution_ref": "archive/T-096.md#t-096",
  "acceptance": "macOS Quark.app 与 Firefox.app 的只读 inspect-app 与 launch-plan 按通用二进制特征准确识别，静态受限路径返回结构化 reason_codes 与 suggested_routes；crates/gecko-bidi 通过合约单测与真实 Firefox 160.0 正式 CLI（含子帧、html_mode=\"dom\" 与连续无状态命令 session.end 释放）验证；15 crate 架构与双端全量回归通过，M-004 验收关闭。",
  "acceptance_evidence": [
    "133ec19 & bbe9685：落地 HostFamily::CustomChromium/Gecko 识别、RouteAssessment reason_codes/suggested_routes、crates/gecko-bidi 正式后端与 15 crate / D-010 9/32 策略对齐。",
    "macOS 全量验证通过：make check（docs 151/1304、15 crates、clippy -D warnings、WK 8/8、Gecko parsed-html 3/3、workspace tests、Web 7/7；live.rs 1 ignored）、make test-frida（39/39）、make test-windows-format（7/7）、Quark.app 诊断及 Firefox 160.0 CLI --backend gecko-bidi 16 项实测（firefox-bidi-llLCAR）。",
    "Lenovo Windows 全量验证通过（DESKTOP-F4B6E6C，rustc 1.96.1，2b08728）：cargo build/clippy -D warnings/test（0 failed，4 ignored）、Node 19/19、15 crate 架构检查、windows-formal-smoke（win-formal-qlBAW9）与 win_m4_smoke（win-m4-PnqaXO，含 .jsc/WebView2 切层、QQ QQNT.dll 发现、Quark/Firefox 诊断、零胶水 attach-v8 --app|--pid 及多实例拒绝、Electron launch/discover 与同源 iframe/OOPIF、无桌面 SSH 下 Firefox 160.0.1 --headless gecko-bidi 子帧）。"
  ]
}
```

[执行归档](archive/T-096.md#t-096)

<a id="t-092"></a>
### T-092 · 切换 GitHub Actions 检查为仅手动触发

```tracking-task
{
  "id": "T-092",
  "name": "切换 GitHub Actions 检查为仅手动触发",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "移除 GitHub Actions 工作流的 push 与 pull_request 自动触发条件，避免受账户级计费锁定影响每次推送产生失败告警，保留手动触发入口。",
  "scope": "调整 .github/workflows/ci.yml 仅保留 workflow_dispatch，同步 docs/github.md 与任务归档并校验推送；不改动产品源码，不移动既有里程碑 tag，不篡改 T-070 历史。",
  "acceptance": ".github/workflows/ci.yml 仅保留 workflow_dispatch，docs/github.md 口径一致，本地文档/YAML/tracking 校验全部通过，推送 origin/main 后确认不触发新的失败 workflow run。",
  "execution_ref": "archive/T-092.md#t-092",
  "acceptance_evidence": [
    ".github/workflows/ci.yml 已移除 push 与 pull_request 自动触发，保留 workflow_dispatch；docs/github.md 已同步更新。",
    "本地 make doc-check、make architecture-check、tracking_check.py --root .、scripts/check-github.py 与 git diff --check 全部通过，推送 origin/main 后确认未新增失败 run。"
  ],
  "unplanned_reason": "2026-11-27 用户授权按方案 A 关闭 GitHub Actions 自动推送报错。"
}
```

[执行归档](archive/T-092.md#t-092)

<a id="t-091"></a>
### T-091 · M-003 里程碑发布映射与远端推送

```tracking-task
{
  "id": "T-091",
  "name": "M-003 里程碑发布映射与远端推送",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将已完成并验收的第三个里程碑 M-003 登记至交付映射，推送本地 main 至远端并打第三个注解式里程碑标签。",
  "scope": "更新 docs/releases.md、任务与归档记录，校验并本地提交后创建 annotated tag milestone/empirical-closure-and-rust-asar，推送 main 与该 tag 至 origin 并回读核对；不改产品源码、不移动旧 tag。",
  "acceptance": "docs/releases.md 含 M-003 精确映射，make doc-check 与 tracking_check.py 通过，origin/main 与远端 milestone/empirical-closure-and-rust-asar 指向及提交哈希与本地完全一致。",
  "execution_ref": "archive/T-091.md#t-091",
  "acceptance_evidence": [
    "docs/releases.md 已新增 milestone/empirical-closure-and-rust-asar · 2026-11-27 映射条目，执行记录归档于 docs/archive/T-091.md。",
    "make doc-check、make architecture-check、tracking_check.py --root . 与 git diff --check 全绿；main 与 annotated tag milestone/empirical-closure-and-rust-asar 已推送至 origin 并完成远端回读一致确认。"
  ],
  "unplanned_reason": "2026-11-27 M-003 验收关闭后，用户明确要求推送本地 M-003 提交至远端并打第三个里程碑 tag。"
}
```

[执行归档](archive/T-091.md#t-091)

<a id="t-088"></a>
### T-088 · 商业宿主 Trusted Types 与正式 CLI 真机回测

```tracking-task
{
  "id": "T-088",
  "name": "商业宿主 Trusted Types 与正式 CLI 真机回测",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "priority": "P0",
  "milestone": "M-003",
  "goal": "在真实商业桌面宿主上验证 M-002 正式 CLI 新能力（html_mode=\"dom\"、跨平台正式 prepare/dev 与 session attach-v8）可独立闭环，消除受控夹具与野生打包环境之间的实证缺口。",
  "scope": "在 macOS 与 Lenovo Windows 仓库外隔离副本或显式受控会话中，选取严格 Trusted Types 宿主（如 Cursor/Devin/Quark）、Electron ESM+PE INTEGRITY 宿主（如 Folo）、无调试端口 Windows GUI Electron 宿主（如 QQ/WorkBuddy）及架构边界样本，全程仅用 injectra 正式 CLI 执行诊断、接入、挂载/热更新、list/eval 与清理；若暴露通用宿主时序或路径缺陷则按正规分层修复，不写品牌硬编码、不触碰用户日常实例。",
  "acceptance": "四类代表边界均有可复核的正式 CLI 端到端运行记录与结构化证据（零 tests/windows 实验脚本或跨机测试控制端介入）；Trusted Types 样本验证 inner-html 精确报 PolicyBlocked 且 html_mode=\"dom\" 挂载清理成功；如有通用修复则双端 make check 全绿。",
  "execution_ref": "archive/T-088.md#t-088",
  "acceptance_evidence": [
    "严格 Trusted Types 商业宿主双端正式 CLI 回测全部通过：macOS Devin.app（Electron 42.2.0，run macos-devin-1795718507）、Windows Devin 与 Windows Quark（run tt-20261127-024224）在默认 inner-html 下精确返回退出码 4（kind=PolicyBlocked, certainty=Executed, list=[], nodes=0）；切换 html_mode=\"dom\" 后 apply v1/v2、list、eval（CSS、按钮交互 0→1、SVG 命名空间）及 remove（nodes=0, cleanups=2）全部返回退出码 0。",
    "Windows 正式 prepare/dev 与 session attach-v8 商业宿主实测全部通过（run formal-2026-11-26T18-50-50-176Z）：Folo（ESM + PE INTEGRITY）经原生 prepare（esm-delegate，原 exe 与 app.asar SHA-256 零变动）→ dev 完成 v1→v2 热更新；QQ（QQNT.dll）经原生 session attach-v8 --bootstrap-output（windows-v8-attach, hooks=3）→ dev 完成 v1→v2 热更新；Quark（7.5.4.1068\\quark.exe）、Douyin（douyin.exe, pe-x86）、Folo、QQ、notepad.exe（Unsupported 退出码 3）与 macOS Quark.app（Unsupported 退出码 3）诊断边界全部核验。",
    "修复回测暴露的两项通用缺陷（crates/platform-windows 多版本目录降序与主 exe 排序过滤；crates/web 与 crates/application 可选 UTF-8 BOM 剥离，零品牌硬编码）并新增 4 项单元测试；macOS make check、Lenovo Windows 原生 build/clippy/test（Rust 57 passed / 0 failed / 4 ignored，Node 12/12）及 tracking_check.py 全部通过。",
    "实证报告沉淀于 docs/validation/m3-commercial-cli.md 并在 docs/validation.md 建立入口；执行与步骤归档于 docs/archive/T-088.md。"
  ]
}
```

关联规划：[M-003 阶段 1](plans/milestone-3-empirical-closure.md) · [D-016](DECISIONS.md#d-016) · [实证报告](validation/m3-commercial-cli.md) · [执行归档](archive/T-088.md#t-088)。

<a id="t-089"></a>
### T-089 · 兼容性总表刷新与正式 CLI 证据索引收口

```tracking-task
{
  "id": "T-089",
  "name": "兼容性总表刷新与正式 CLI 证据索引收口",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-003",
  "goal": "消除全项目唯一兼容性入口 docs/compatibility/current-matrix.md 的过时口径，建立 M-002/M-003 正式 CLI 路线与实测证据的清晰索引。",
  "scope": "更新 current-matrix.md 更新日期与阅读口径（清理已过时的未推送与非正式 CLI 陈述），按新增分节汇总 M-002 宿主/架构基线与 T-088 商业宿主正式 CLI 回测证据，必要时同步 validation.md 与 README 导航；严禁回填或篡改 T-014/T-043/T-044 等历史行原始结论。",
  "acceptance": "从 current-matrix.md 可直接查清各平台/引擎下正式 CLI（CDP/Gadget/WKWebView/prepare+dev/attach-v8/html_mode=\"dom\"）的已实测样本与明确限制；历史分节原证据零破坏，make doc-check 与 tracking 检查全绿。",
  "execution_ref": "archive/T-089.md#t-089",
  "acceptance_evidence": [
    "docs/compatibility/current-matrix.md 已刷新至 2026-11-27 口径，清除过时的未推送与非正式 CLI 陈述，并新增 M-002/M-003 正式 CLI 能力矩阵与 T-088 代表商业宿主回测摘要分节，T-014/T-043/T-044 等历史分节与原证据行保持零改写。",
    "README.md 与 README.zh-CN.md 同步更新验证范围表（新增 Trusted Types / CSP 商业宿主实测与 Windows Folo/QQ 正式 CLI 证据）、pre-runtime 跨平台说明与 M-003 实证报告入口。",
    "make doc-check、make architecture-check、tracking_check.py --root . 与 git diff --check 全部通过，执行记录归档于 docs/archive/T-089.md。"
  ]
}
```

关联规划：[M-003 阶段 2](plans/milestone-3-empirical-closure.md) · [D-016](DECISIONS.md#d-016) · [兼容性总表](compatibility/current-matrix.md) · [执行归档](archive/T-089.md#t-089)。

<a id="t-090"></a>
### T-090 · 准备器纯 Rust ASAR 统一切换与 npm 依赖收口

```tracking-task
{
  "id": "T-090",
  "name": "准备器纯 Rust ASAR 统一切换与 npm 依赖收口",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P1",
  "milestone": "M-003",
  "goal": "将 injectra-preparation 的 ASAR 读写与流重建统一切换至纯 Rust asar.rs，彻底移除外部准备工具中的 @electron/asar 及其 11 个间接 npm 包。",
  "scope": "扩展 crates/preparation/src/asar.rs 支持完整目录与 macOS 符号链接条目流构建，更新 crates/preparation 与 helper/setup-preparation 移除对 @electron/asar 的安装与调用（保留零间接依赖的 acorn 及 Windows 按需 resedit），同步 docs/architecture/dependency-reduction.md 并在 macOS 与 Windows 跑通全部 Electron 布局实测。",
  "acceptance": "setup-preparation 与 preparation helper 不再依赖 @electron/asar；macOS 与 Windows 下 directory/asar/nested_asar/esm/esm_asar 及符号链接/PE INTEGRITY 准备与 dev 实机回归全部通过，make check 全绿。",
  "execution_ref": "archive/T-090.md#t-090",
  "acceptance_evidence": [
    "crates/preparation/src/asar.rs 补齐 stat_entry、create_package、streaming rebuild（保留符号链接/可执行位/.unpacked 及 0 字节与 4 MiB 块完整性）与 2 项新单测；crates/preparation/src/lib.rs 在 prepare 阶段直接调用纯 Rust asar::rebuild（macOS）与 asar::append_rewrite（Windows）。",
    "crates/preparation/helper/archive.mjs 改为零外部依赖内置实现；crates/preparation/tools 与 tests/windows/tools 移除 @electron/asar 与 chromium-pickle-js，外部准备工具包数由 16 收敛为 3（acorn、resedit、pe-library），零 npm 弃用告警。",
    "macOS 全量验证通过：make setup-preparation（3 packages）、make check、make test-windows-format（7/7）与 make test-preparation（Electron 45.2.1 五布局及 .jsc 拒绝，run preparation-fixtures-0ZNnlg）。",
    "Lenovo Windows（DESKTOP-F4B6E6C，rustc 1.96.1 MSVC，快照 89ca0dd）清空重装精简工具（3 packages）后原生 build/clippy/test（59 passed / 0 failed / 4 ignored）、Node 12/12 与 scripts/windows-formal-smoke.mjs（run win-formal-gCAie4，四布局+Junction+PE INTEGRITY+Folo+attach-v8+.jsc 拒绝）全部通过；文档与归档同步于 docs/archive/T-090.md。"
  ]
}
```

关联规划：[M-003 阶段 3](plans/milestone-3-empirical-closure.md) · [D-016](DECISIONS.md#d-016) · [依赖减重评估](architecture/dependency-reduction.md) · [执行归档](archive/T-090.md#t-090)。

<a id="t-087"></a>
### T-087 · 建立第三个里程碑与实证收口规划文档

```tracking-task
{
  "id": "T-087",
  "name": "建立第三个里程碑与实证收口规划文档",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将用户确认的商业宿主正式 CLI 实证闭环与准备器纯 Rust ASAR 收口路线登记为第三个里程碑（M-003），同步决策、任务与导航文档并提交。",
  "scope": "仅更新规划、决策、任务、需求与导航 Markdown 文档并在本地 main 提交；不改动产品源码、不推送远端、不改写历史证据。",
  "acceptance": "M-003 规划文档、D-016 决策、TODO 里程碑与三个 pending 成员任务（T-088..T-090）、tasks/README/requirements 导航全部同步；make doc-check、tracking_check.py 与 git diff --check 通过并完成干净本地提交。",
  "execution_ref": "archive/T-087.md#t-087",
  "acceptance_evidence": [
    "新增 docs/plans/milestone-3-empirical-closure.md 与 docs/archive/T-087.md，登记 D-016、M-003 及 T-088..T-090，同步 tasks.md、README.md 与 requirements.md。",
    "本地 make doc-check、tracking_check.py 与 git diff --check 全部通过，无孤儿文档或产品源码改动。"
  ],
  "unplanned_reason": "2026-11-27 用户确认将对齐的商业宿主正式 CLI 回测与准备器减重收口路线作为第三个里程碑（M-003）落文档。"
}
```

[执行归档](archive/T-087.md#t-087)

<a id="t-083"></a>
### T-083 · CLI 机器契约与只读观测原语

```tracking-task
{
  "id": "T-083",
  "name": "CLI 机器契约与只读观测原语",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "priority": "P0",
  "milestone": "M-002",
  "goal": "使 Injectra CLI 在进程边界完整保留执行确定性语义，并补齐面向脚本与 AI Agent 的只读状态与观测命令。",
  "scope": "扩展 CLI 错误输出与退出码，保留 core::Error 的 kind/phase/certainty 语义；新增 list 查询当前页面已注入受管 bundle，以及受控只读 eval 原语；保持既有成功 JSON 输出与 core/web/application 分层不变，不引入内置 MCP Server。",
  "acceptance": "CLI 所有子命令在失败时提供机器可解析的结构化错误与可区分退出码（区分 NotExecuted/Executed/Unknown）；list 与只读 eval 在 Rust 契约测试及真实 Electron fixture 上通过验收；make check 全绿且既有 CLI 合同不破坏。",
  "execution_ref": "archive/T-083.md#t-083",
  "acceptance_evidence": [
    "crates/core/src/error.rs 提供 ErrorKind/Phase/Certainty::as_str 与 Error::causes()；web/runtime.js 新增 operation=\"list\" 无锁读取受管注册表；crates/web 与 crates/application 新增 list 与 eval 原语并复用统一 WebSession 能力门禁。",
    "crates/cli 新增全局 --machine 参数（单行 JSON 信封 ok/data/error 与 0/2/3/4/5 退出码映射）及 list/eval（--expression/--file）子命令，保留默认 v0.1 输出及 0/1/2 退出码完全兼容。",
    "make check 全绿（Rust 39 项单测/合同测试、runtime.test.mjs 6 项、webkit host 8 项、gecko parsed-html 3 项、clippy -D warnings、13 crate 架构检查、133 份文档检查），make test-electron 在 Electron 45.2.1 真实夹具通过 13 项端到端验证（run electron-7t3qr0）。",
    "docs/dev.md、docs/architecture/boundaries.md、docs/architecture/code-map.md、README.md 与 README.zh-CN.md 已同步更新；执行与步骤证据归档于 docs/archive/T-083.md。"
  ]
}
```

关联规划：[M-002 阶段 1](plans/milestone-2-core-engine.md) · [D-015](DECISIONS.md#d-015) · [执行归档](archive/T-083.md#t-083)。

<a id="t-084"></a>
### T-084 · 应用引擎只读诊断与非 CDP 会话收敛

```tracking-task
{
  "id": "T-084",
  "name": "应用引擎只读诊断与非 CDP 会话收敛",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "priority": "P1",
  "milestone": "M-002",
  "goal": "降低调用方与 Agent 在接入前识别应用架构和准备非 CDP 会话的门槛，收敛外部脚本胶水。",
  "scope": "按 platform-* 与 hosts 分层实现只读 inspect-app 及扩展 launch-plan，识别 Electron/NW.js/CEF/Tauri/WebView2 架构、适用路线与缺失前置条件；梳理 Gadget/WKWebView 会话建立与校验契约，收口对 scripts/ 手工串联的依赖；保持不自动强杀用户实例、不静默降级。",
  "acceptance": "只读诊断命令对主流宿主夹具与已记录样本输出结构化架构/路线/前置清单，对未知或重加壳目标明确报 Unsupported；非 CDP 会话管理边界清晰并通过回归与受控实机验证。",
  "execution_ref": "archive/T-084.md#t-084",
  "acceptance_evidence": [
    "crates/platform-macos 扩展 Framework 详情、otool 动态库链接与 codesign 签名/entitlements 采集；crates/hosts 新增纯 Rust ASAR/入口探测（asar_probe.rs）与跨宿主只读诊断（inspect.rs）及通用 launch_plan，覆盖 Electron（CJS/ESM/字节码/嵌套 ASAR 与 HandleScope 检查）、NW.js、CEF、WKWebView 与 WebView2，未知/原生目标返回 Unsupported。",
    "crates/frida 新增 embedded session_ops.py 及 Rust launch_session/register_session/verify_session 接口（验证过程拒绝泄漏 token 并保持 0600 私有存储）；crates/cli 装配 inspect-app、通用 launch-plan 与 session launch/register/verify，scripts/frida-launch.py 与 scripts/frida-session.py 保持兼容包装。",
    "make check（Rust 45 项通过/4 项显式真机用例默认 ignored、Web runtime 6 项、WebKit host 8 项、Gecko parsed-html 3 项、clippy -D warnings、13 crate 架构白名单、134 份文档检查）与 make test-frida（39 项）全绿。",
    "真实夹具实机闭环通过：make test-electron（Electron 45.2.1 14 项含 inspect-app 与 DummyNative.app Unsupported，run electron-y0V6zm）、make test-webkit（run webkit-pe95aakm）、make test-gadget（Electron 36.4.0，run gadget-electron-bckv_75n）及缓存 CEF 156/NW.js 0.119.2 只读 inspect-app 与 launch-plan 核验全部通过。"
  ]
}
```

关联规划：[M-002 阶段 2](plans/milestone-2-core-engine.md) · [D-015](DECISIONS.md#d-015) · [执行归档](archive/T-084.md#t-084)。

<a id="t-085"></a>
### T-085 · Web 桌面架构调研与跨平台核心正式化

```tracking-task
{
  "id": "T-085",
  "name": "Web 桌面架构调研与跨平台核心正式化",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "priority": "P1",
  "milestone": "M-002",
  "goal": "以多架构调研基线指导 platform/hosts/preparation 跨平台重构，将已验证的 Windows 通用能力与 Electron ESM 准备沉淀为正式 crate 代码。",
  "scope": "系统核验 macOS 与 Windows 下 Electron（CJS/ESM）、Tauri/WebView2、CEF、NW.js 的调试与资源控制层边界；重构 preparation 解耦 macOS 硬编码，按正规分层迁入 Windows 通用准备/Bootstrap/V8 等已验证核心能力，不以应用品牌补丁或二进制脱壳换取覆盖。",
  "acceptance": "架构调研文档与核心 crate 抽象一致；Windows 正式 CLI 能力超越纯 CDP 并在 Windows 宿主完成对应实测验收；macOS 与 Windows 回归测试与架构边界检查全部通过。",
  "execution_ref": "archive/T-085.md#t-085",
  "acceptance_evidence": [
    "新增 docs/architecture/host-mechanisms.md 并同步 boundaries/code-map/dev-mode/dev/README/cli-dev，调研基线与 14 个 workspace crate 抽象一致，D-010 静态策略登记更新为 8/32（新增 esm-delegate 与 windows-v8）。",
    "新增无 unsafe 的 injectra-platform-windows crate（PE32/64 架构与 INTEGRITY/ELECTRONASAR 只读解析、版本子目录主 exe 识别），升级 injectra-hosts 跨平台诊断，重构 injectra-preparation 支持 macOS 与 Windows（copyTree/appendRewrite/PE integrity/INJECTRA_PREFLIGHT_FILE/Electron ESM esm-delegate），并在 injectra-frida 与 CLI 正式化 session attach-v8。",
    "macOS 全量回归全绿：make check（14 crate 架构、clippy -D warnings、Rust/Web/WebKit/Gecko 测试、文档检查）、make test-windows-format（7/7）、make test-frida、make test-electron、make test-preparation（Electron 45.2.1 5 布局含 ESM 目录/ASAR 及 .jsc 拒绝，run preparation-fixtures-gGsbj5）。",
    "Lenovo Windows（DESKTOP-F4B6E6C，rustc 1.96.1 MSVC，node v24.18.0，frida 17.25.2）原生构建、clippy -D warnings、cargo test（48 passed/0 failed）、Node 12/12 与 scripts/windows-formal-smoke.mjs（run win-formal-0XELcm：真实 Folo inspect-app、WebView2/native、session attach-v8 及 Windows Electron directory+Junction/asar+PE/nested_asar/esm 四布局 prepare/dev 与 .jsc 拒绝）全部实机通过。"
  ]
}
```

关联规划：[M-002 阶段 3](plans/milestone-2-core-engine.md) · [D-015](DECISIONS.md#d-015) · [执行归档](archive/T-085.md#t-085)。

<a id="t-086"></a>
### T-086 · 共享 Web Runtime 策略容错与依赖减重

```tracking-task
{
  "id": "T-086",
  "name": "共享 Web Runtime 策略容错与依赖减重",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "priority": "P2",
  "milestone": "M-002",
  "goal": "减少共享 Web Runtime 在 Trusted Types/严格 CSP 页面上的挂载摩擦，并评估准备器核心去重型外部运行时依赖。",
  "scope": "在唯一 web/runtime.js 中设计显式、可控的安全 DOM 挂载模式并将策略拦截与脚本运行异常分离报告；评估并按收益用纯 Rust 替换部分 Node ASAR/解析依赖；保持既有 manifest v1 与单文件运行语义。",
  "acceptance": "受限 Trusted Types 测试页面可通过声明式安全路径完成挂载、更新与清理且错误分类清晰；依赖减重方案给出明确收益/边界并在实施部分通过跨平台测试。",
  "execution_ref": "archive/T-086.md#t-086",
  "acceptance_evidence": [
    "crates/core 新增 ErrorKind::PolicyBlocked，crates/application 统一分离策略拦截与用户脚本 Execution 异常；crates/web 新增纯 Rust 声明式 DOM 编译器 dom.rs 与 manifest v1 可选 html_mode=\"dom\"（默认保持 inner-html）；唯一 web/runtime.js 新增无 innerHTML 沉槽的声明式 DOM 挂载与策略错误标记。",
    "crates/preparation 新增纯 Rust asar.rs（read_header/extract_file/append_rewrite，零新增 Cargo 依赖）并去除 archive.mjs/prepare.mjs 对 chromium-pickle-js 的运行期依赖；产出 docs/architecture/dependency-reduction.md 给出各外部依赖的收益与保留边界。",
    "macOS 全量回归与真实 Electron 45.2.1 Trusted Types 烟测（run electron-aRIFgF，16/16 通过：require-trusted-types-for 'script'; trusted-types 'none' 页面验证 PolicyBlocked 0 残留与 html_mode=\"dom\" 挂载/交互/SVG/更新/清理）全部通过。",
    "Lenovo Windows（DESKTOP-F4B6E6C，rustc 1.96.1 MSVC，快照 becfb75）原生构建、clippy -D warnings、cargo test（53 passed / 0 failed / 4 ignored）、Node 12/12 与 architecture-check 全绿。"
  ]
}
```

关联规划：[M-002 阶段 4](plans/milestone-2-core-engine.md) · [D-015](DECISIONS.md#d-015) · [执行归档](archive/T-086.md#t-086)。

<a id="t-082"></a>
### T-082 · 建立第二个里程碑与核心演进路线文档

```tracking-task
{
  "id": "T-082",
  "name": "建立第二个里程碑与核心演进路线文档",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将用户确认的通用底层注入引擎与 CLI 底座四阶段路线登记为第二个里程碑（M-002），同步决策、任务与导航文档并提交。",
  "scope": "仅更新规划、决策、任务、需求与导航 Markdown 文档并在本地 main 提交；不改动产品代码、不推送远端、不改写历史证据。",
  "acceptance": "M-002 规划文档、D-015 决策、TODO 里程碑与四个 pending 成员任务、tasks/README/requirements 导航全部同步；make doc-check、tracking_check.py 与 git diff --check 通过并完成干净本地提交。",
  "execution_ref": "archive/T-082.md#t-082",
  "acceptance_evidence": [
    "新增 docs/plans/milestone-2-core-engine.md 与 docs/archive/T-082.md，登记 D-015、M-002 及 T-083..T-086，同步 tasks.md、README.md 与 requirements.md。",
    "本地 make doc-check、tracking_check.py 与 git diff --check 全部通过，无孤儿文档或源码改动。"
  ],
  "unplanned_reason": "2026-11-25 用户确认将对齐的通用注入引擎核心演进路线作为第二个里程碑落文档并提交。"
}
```

[执行归档](archive/T-082.md#t-082)

<a id="t-080"></a>
### T-080 · GitHub论文残留入口清理与复核

```tracking-task
{
  "id": "T-080",
  "name": "GitHub论文残留入口清理与复核",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "使代码仓库当前展示与论文已迁出状态一致，并给出远端论文残留的可核验边界。",
  "scope": "清理GitHub About失效论文链接、当前项目文档中的过时论文入口及空置论文标签；核验远端分支/标签可达历史与已知稿件对象，保留软件验收和迁移历史，不重写Git历史、不删除Actions运行或改变private。",
  "acceptance": "About不再指向paper，过时当前入口消除，全部远端分支/标签新克隆无稿件目录及已知稿件blob；服务器旧SHA与非Git元数据结果独立披露，修订正常推送并回读。",
  "execution_ref": "archive/T-080.md#t-080",
  "acceptance_evidence": ["About homepage清空并API回读，area:paper标签无关联Issue后移除，仓库private保持。", "远端全新镜像覆盖2分支/3标签、121个提交与1957个对象；paper/paper-en历史路径0，163个已知稿件blob（大于100字节）匹配0。", "旧SHA认证API核验4项中2项仍可读；当前展示及可达历史清理不等于服务器旧对象已删除。未删Actions日志、修改可见性或重写历史。", "README中英文、贡献指南、PR模板、代码地图和GitHub说明残留已修正；ae55ee6正常推送，GitHub主分支文件对象与本地逐项一致且无稿件目录。", "make doc-check通过129文件/1009链接，tracking及diff检查通过；只改文档/展示，无运行代码变更。复核见docs/validation/github-paper-residuals.json。"],
  "unplanned_reason": "2026-11-16用户要求确认GitHub无论文资料并清理截图所示历史残留。"
}
```

[执行归档](archive/T-080.md#t-080)

<a id="t-072"></a>
### T-072 · README 中英文状态段落全历史清理

```tracking-task
{
  "id": "T-072",
  "name": "README 中英文状态段落全历史清理",
  "version": "v2",
  "mode": "lightweight",
  "status": "blocked",
  "goal": "清理指定双语状态段落及同类编辑性旁白，完成本地/远端相关历史重写，并记录仓库写作规则。",
  "scope": "指定段落及本轮识别的同类成熟度/投稿状态旁白，从当前文档和全部本地引用历史清理；具体功能、条件、实验数据与实际限制保留；其他工作树未提交内容不覆盖，保持private并按授权强制同步远端。",
  "acceptance": "当前双语段落消失；本地引用可达及对象库扫描无目标文本；远端分支/标签回读匹配且重新克隆扫描通过。GitHub服务器缓存/他人克隆等不可由本地直接清除的范围如实说明。",
  "execution_ref": "archive/T-072.md#t-072",
  "acceptance_evidence": [
    "已按27条定向替换规则清理双语README及同类编辑性旁白，项目AGENTS写入长期规则；具体实验数字、统计差异、TeX正文和代码职责保留。",
    "39个本地引用及相关reflog/工作树头完成重写；本地2624个对象零命中。八个工作树的未提交内容/状态哈希一致，stash与原有引用保留；索引中旧README冲突恢复项已清除。",
    "两个远端分支与三个远端标签以逐项force-with-lease原子同步；未发布本地辅助引用。GitHub独立镜像克隆2296个对象零命中，仓库PRIVATE。",
    "make doc-check、tracking、GitHub YAML/CFF schema及git diff --check通过；文档变更无需重跑产品实机测试。",
    "剩余阻塞：GitHub API仍能通过旧提交SHA返回旧内容；本地Git无法物理删除服务器保留对象。不能将可达历史清理写成服务器缓存已清除。",
    "E003终检发现重写/推送间后台fetch带回的旧远端reflog；按既有映射修复并gc，本地2632项、远端镜像2304项零命中。服务器旧SHA保留仍是唯一剩余阻塞。"
  ],
  "unplanned_reason": "2026-11-16用户明确要求中英文指定段落从所有Git历史彻底删除。",
  "previous_versions": [
    "v1"
  ]
}
```

[v1定义](archive/T-072-v1.md)

上下文r5：main负责；本地/远端可达历史与当前说明文案已清理，剩余GitHub旧SHA对象保留问题见[执行证据](archive/T-072.md#t-072)。替换规则、映射和扫描记录位于仓库外history-cleanup-20261116，记录不复述已移除原文。



<a id="t-070"></a>
### T-070 · GitHub 研究仓库展示与协作完善

```tracking-task
{
  "id": "T-070",
  "name": "GitHub 研究仓库展示与协作完善",
  "version": "v1",
  "mode": "lightweight",
  "status": "blocked",
  "goal": "完善private GitHub仓库的双语介绍、协作入口、自动检查及研究材料导航，并核对远端。",
  "scope": "英文主README与完整中文README、About/Topics、贡献/支持/安全/行为规范、Issue/PR模板、软件引用及CI；保留private、现有许可和tag，不改论文主张/正文/作者、不承诺发表信息、不设置强制审批或公开发布。",
  "acceptance": "两种语言的能力/命令/数字和局限一致，引用不虚构论文信息，协作文件/YAML/CFF/文档检查通过，CI实际运行结果可核对；GitHub默认分支和About更新、private保持。",
  "execution_ref": "TODO.md#t-070",
  "acceptance_evidence": [
    "双语项目介绍、About/11项Topics、论文导航、CFF软件引用、贡献/安全/支持/行为规范、Issue/PR模板、Linguist分类、5个领域标签、Dependabot与两套CI已发布默认main，仓库PRIVATE回读确认；GitHub社区文件完整度100%。",
    "本地make check、GitHub YAML/CFF官方schema、actionlint 1.7.12、GitHub GFM双语渲染与独立目录make paper均通过；不改变论文科研主张或macOS汇总口径。",
    "云端CI未产生测试作业：GitHub UI明确显示账户Actions启动限制（计费/额度），故不能标为CI通过。待账户所有者处理后重跑，Task保留阻塞；其余仓库配置已交付。"
  ],
  "unplanned_reason": "2026-11-16用户要求审阅最新提交、准备论文并全面完善private GitHub；另确认引用信息准备中。"
}
```

上下文r3：T-071已接收并整合两路已提交成果；T-070后续状态以main本文件为唯一权威，原codex/github-research-presentation保留已接收快照，不独立更新同一状态。T-069英文稿及作者信息保留；T-070云端Actions仍受既有账户级限制，未改计费设置。

```tracking-execution
{
  "id": "T-070/E-001",
  "name": "完善私有仓库的双语介绍、协作入口与自动检查",
  "task_id": "T-070",
  "task_version": "v1",
  "status": "paused",
  "authorization": "用户明确要求GitHub上所有相关入口完善，不仅README，保持private；署名与论文信息准备中。",
  "scope": "英文主README与完整中文README、About/Topics、贡献/支持/安全/行为规范、Issue/PR模板、软件引用及CI；保留private、现有许可和tag，不改论文主张/正文/作者、不承诺发表信息、不设置强制审批或公开发布。",
  "steps": [],
  "evidence": [
    "只读核对GitHub为PRIVATE且有admin权限；近期提交至0cfd758主要为论文写作、图表及文献构建。",
    "主工作区存在T069 DeepL英文稿未提交改动；本任务在已附加worktree的codex/github-research-presentation分支独立写入，基线0cfd758，不提交/覆盖主工作区WIP。",
    "主工作区T069未提交翻译/作者/构建改动保留；本分支基于0cfd758独立修改并非强制快进推送main，不提交对方WIP。",
    "检查新增根Markdown与.github导航，修正2处跨私有相邻仓库链接为保留原定位信息的外部工件说明；没有放宽仓库内链接校验。",
    "About/Topics/private通过API核对；GitHub GFM实际渲染两语标题/表格/Mermaid入口；CFF通过官方1.2 schema、工作流经actionlint校验。本地make check和独立cache make paper通过。",
    "远端默认main eea322e已包含展示/协作/工作流；社区文件完整度100%，CFF和中文README均在默认分支；已有license/tag/权限不动。",
    "初次job级runner上下文错误已修正。后续运行43750655874启动失败，浏览器仅只读查看到GitHub账户Actions计费/额度阻塞；未操作计费或支付，不伪报云端测试通过。"
  ],
  "stop_reason": "仓库配置及默认分支发布完成；云端CI因账户Actions启动限制无法开始测试，等待账户所有者处理后继续验证。"
}
```

<a id="t-044"></a>
### T-044 · Windows 未通过入口泛化评估

```tracking-task
{
  "id": "T-044",
  "name": "Windows 未通过入口泛化评估",
  "version": "v2",
  "mode": "lightweight",
  "status": "in_progress",
  "goal": "按Windows实际引擎与入口继续九款未通过项的通用注入验证，取得页面执行证据或可复现入口缺口。",
  "scope": "复用协议、宿主和资源格式策略；允许自有派生副本与已确认测试进程操作，不新增品牌执行分支、不改原安装和系统安全策略、不终止原有用户实例。",
  "acceptance": "九款均按实际进程/引擎/入口完成新验证；页面成功须覆盖注入、更新和清理；无法通过保留原始证据及缺口，通用工具完成相应回归。",
  "execution_ref": "TODO.md#t-044",
  "acceptance_evidence": [
    "E001完成只读Windows宿主分类，旧v1定义与run保留。",
    "E002按Windows实际入口新增QQ、WorkBuddy、Figma、抖音、Cocos Creator五款页面通过，累计34/38；其余4款的启动/原生窗口/CEF入口缺口见validation/windows-retries.md，Task继续保留。",
    "E003网易云音乐3.1.38：用户正常退出后，标准CEF开关在新主进程开放回环CDP；现有Windows Rust CLI完成JS/CSS/HTML、交互、更新、清理，累计35/38，剩3项。"
  ],
  "unplanned_reason": "T043全清单测试完成，但9项尚无页面成功，需要保留后续跟进入口。",
  "previous_versions": [
    "v1"
  ]
}
```




[宿主核查](validation/windows-host-technology.md) · [v1执行与定义](archive/T-044-hosts.md#t-044) · [v2复验报告](validation/windows-retries.md)。

恢复上下文 r3：本窗口为Parent，权威写入在本地main；初次起始a586804；E003续接f96dfbb后的本地main。T-044@v2本轮E-002为九项复验，不等于九项全部兼容。剩余4项从复验报告及仓库外原始run恢复；不重复旧成功、不转为品牌适配、不改原安装/安全策略，不自动登录。E003已获正常重启授权，用户手动退出后，标准CEF参数启动的新实例通过完整Windows CLI/CDP页面合同；累计35/38，剩余优酷/百度网盘/企业微信。当前原数据实例保持运行，证据见windows-retries的E003收口。Windows验证checkout按Git接收源码；其他旧平台工作树未接收或改写。

## E-002 · Windows 通用入口复验

```tracking-execution
{
  "id": "T-044/E-002",
  "name": "九款 Windows 通用入口复验",
  "task_id": "T-044",
  "task_version": "v2",
  "status": "succeeded",
  "authorization": "2026-11-13用户明确要求继续九款，按Windows实际引擎/入口且不得每App独立适配；既有授权允许仅结束核验过的本轮测试进程。",
  "scope": "复用协议、宿主和资源格式策略；允许自有派生副本与已确认测试进程操作，不新增品牌执行分支、不改原安装和系统安全策略、不终止原有用户实例。",
  "steps": [],
  "evidence": [
    "完成九项Windows新尝试；共享x64 V8/Bootstrap取得QQ主页面、WorkBuddy页面和Figma登录页证据；同一ASAR引导抖音通过，Cocos正确空项目配置走现有CLI/CDP通过。",
    "其余4项未计页面成功：优酷Widevine404（包内CDM配置仍失败）；企业微信原生登录/百度原生欢迎且本轮未加载CEF；网易云新进程在关闭前已退出、退出码时间未知。原始失败与Unknown不改写/不自动重放。",
    "make check、独立Electron及7项Windows格式测试通过；Win x64/ia32 Node ABI夹具通过；后端/共享runtime未按品牌复制，代码检索未发现测试实现中的应用名分支。报告validation/windows-retries.md。",
    "按既有授权核对PID、exe及创建世代结束4个已确认测试进程；挂起的自有CEF测试控制进程另按精确启动记录收尾，原有QQ/WorkBuddy/Figma实例保留。Git拆分提交6c3b09c至本条所在提交；运行数据与密钥位于仓库外。"
  ],
  "stop_reason": ""
}
```

## E-003 · 网易云音乐复验

```tracking-execution
{
  "id": "T-044/E-003",
  "name": "网易云音乐启动与页面入口复验",
  "task_id": "T-044",
  "task_version": "v2",
  "status": "succeeded",
  "authorization": "2026-11-13用户明确要求网易云音乐再次执行；沿用T044不改系统安全策略/不强停已有会话/不按品牌写执行分支边界。 用户随后明确允许正常退出并重启网易云；仅此App的正常重启获批，仍不强制结束现有用户会话。",
  "scope": "核对当前Windows网易云运行状态与实际启动入口，重试通用Web接入并验证页面执行；保留旧失败记录。",
  "steps": [],
  "evidence": [
    "当前安装3.1.38.205386；初次核查有原始基线内自动更新安装器47408/47756，未终止它们。后续安装器已不在运行，观测到新的活动主实例及GPU/renderer。",
    "正常Shell启动取得退出码0；活动主进程62312、renderer60828实际加载CEF91.2.2/Chromium91.0.4472.169，均存活；当前没有调试监听。只凭原先快速退出不能判为Web不支持。",
    "只读CEF上下文观察请求超时，未取得结果，未执行页面JS/HTML/CSS载荷；后续核查App/renderer仍存活，无自有观察控制进程。",
    "原始新证据windows-validation-20261112/t044-cloud-retry-inventory-2602d7ab.json、t044-cloud-running-engine-1433212d.json、cloudmusic-e003/cloud-shell-launch-86536960b4.json等；旧run不覆盖。",
    "用户批准正常退出重启；远程普通关闭只缩到托盘，未强制终止。用户随后明确回复已退出，确认旧主实例结束后才启动新实例。",
    "以原数据和正确cwd经ShellExecute启动，仅添加标准CEF remote-debugging-port/address；主进程45412在127.0.0.1:58887提供真实orpheus://orpheus/pub/app.html页面，无需Frida或应用专用后端。",
    "Windows本机Rust CLI完整html-string合同通过：applied、按钮0→1、updated且节点不重复、removed后节点0；cleaned=true。新证据cloudmusic-e003/result-final.json和t044-cloud-verify-native-5198300e.json。",
    "App保持运行，回环地址已核对；原exe SHA256与接入前一致。没有修改产品源码、安装包、沙箱或系统安全策略；只同步文档并检查链接/任务/diff，旧失败run保留。"
  ],
  "stop_reason": ""
}
```

<a id="t-034"></a>
### T-034 · 阿里云盘 pre-runtime 入口核查

```tracking-task
{
  "id": "T-034",
  "name": "阿里云盘 pre-runtime 入口核查",
  "version": "v1",
  "mode": "lightweight",
  "status": "blocked",
  "goal": "承接用户经侧聊转交的要求，将pre-runtime纳入阿里云盘注入候选，核查原包实际提供的早期扩展接口及其可执行条件。",
  "scope": "只读核对安装包入口/扩展元数据与厂商文档；仅在明确提供受支持入口时执行验证。已有失败/保护条件保留，不修改签名、fuse、完整性校验或系统保护，不访问内部私有仓库或账号凭据。",
  "acceptance": "候选按实际入口/依赖/证据分类；找到受支持入口则验证正确上下文和可观察结果，否则明确缺少的接口或调试构建，不将自有fixture、云API或内部preload当原客户端注入成功。",
  "execution_ref": "TODO.md#t-034",
  "acceptance_evidence": [
    "已核查当前6.9.3的package入口、三个内部preload封装、内置syncapp清单、官方三方应用/Beta/PDS资料及公开菜单；未取得外部早期代码加载合同，不计新实机注入成功。",
    "用户已回复暂时没有官方开发/调试构建或桌面扩展文档；当前缺少可执行的目标侧入口，实机验证未完成。",
    "继续核查发现旧启动观察缺口，新增只读观察器与7项边界/交接测试；3次阿里6.9.3新观察取得监听、原始HTTP及线程栈证据，但仍无可注入页面。当时窗口核查被Mac锁定阻止。",
    "用户手动解锁后补做实际菜单/偏好设置检查及第4次无载荷观察；CDP启动约0.706秒退出0，完整45秒未取得页面。普通首页已恢复；阻塞仍为缺少可执行的目标侧入口，退出根因未确认，不再以桌面锁定作为当前阻塞。"
  ],
  "unplanned_reason": "用户在侧聊要求继续寻找阿里云盘方案，将pre-runtime也纳入候选，并明确由主窗口推进。"
}
```

<a id="t-034-execution"></a>
```tracking-execution
{
  "id": "T-034/E-001",
  "name": "早期入口与适用条件核对",
  "task_id": "T-034",
  "task_version": "v1",
  "status": "paused",
  "authorization": "侧聊转交用户原话：继续找寻阿里云的注入方案，当前runtime也可考虑pre-runtime，并让主窗口推进。此前正常退出测试授权保留；本轮先只读查找明确扩展入口。 用户再次明确要求继续深入找寻阿里云盘方案。",
  "scope": "只读核对安装包入口/扩展元数据与厂商文档；仅在明确提供受支持入口时执行验证。已有失败/保护条件保留，不修改签名、fuse、完整性校验或系统保护，不访问内部私有仓库或账号凭据。",
  "steps": [],
  "evidence": [
    "基线abbf9da，工作区干净；当前aDrive6.9.3，包main为dist/main/index.js，URL scheme smartdrive；旧runtime/Gadget/attach失败保持。",
    "包内preload封装分别引用mainWindow/authWindow/transferWindow.compiled.jsc及bytenode；主入口引用index.compiled.jsc。仅文件/引用证据，未执行、解码或替换这些载荷。",
    "plugin.json为内置syncapp0.2.16生命周期清单，不视为任意第三方页面代码接口，未执行其中命令。官方三方应用介绍的是Open接口客户端；Beta和PDS开发者版不冒充个人客户端调试构建。",
    "用户明确回复暂时没有官方开发/调试构建或客户端扩展文档；没有进行新注入试验。",
    "CUA核对帮助菜单及应用菜单；未见明确调试入口。偏好设置点击后未出现设置页，不将未读取内容伪报为已排除。最终仍为普通主页，未改设置或发送咨询。",
    "本轮只读核查及文档更新；pre-runtime进入候选范围但不自动绕过已观察的加载/附加/完整性保护。未修改应用包、签名、fuse、系统保护或产品代码。",
    "补充只读核对macOS外部接口元数据：未声明文档类型/脚本字典或AppleScript开关，未见sdef资源；smartdrive URL scheme存在但无早期代码注册合同。",
    "自审保持静态证据/实机执行分开；doc-check、tracking-check、diff-check通过，execution_ref按Task锚点规范修正。任务仍受阻于实际外部入口，没有修改目标保护来制造成功。",
    "续接82018ad，工作区干净。新核查重点为既有CDP监听后退出的启动工具/环境证据，以及已安装包完整性；只读子Agent adrive_harness_audit审查缓存工具与旧run，Parent唯一写入。当前进程环境未设置所检查的代理/Node/DYLD变量，不能回填旧run环境。",
    "并行只读审查确认旧主PID退出0早于清理，但旧工具会马上清子树且丢弃原始HTTP/过滤理由，不能排除交接。新增观察器不提交载荷、不自动清子树，记录进程世代/当前父子关系/原始回执及时间。",
    "review修复当前父PID/组快照、HTTP总截止与HTTPError保存、响应归属时序及僵尸计数；新工具7项边界和真实HTTP进程交接fixture测试通过。实际App兼容性不由fixture替代。",
    "startup-observe-hhw0kuu3：隔离HOME，主PID41886及监听49303保持45秒，14次HTTP总截止。约150秒后的sample证明该PID当时主线程在SecKeychainAddGenericPassword/AuthorizationCopyRights同步等待，不推定全过程或密码写入成功。",
    "startup-observe-s_gnv4xu：系统HOME＋临时Chromium profile（部分隔离）取得一次HTTP200/空列表，随后约1.09秒主PID43244退出0；归属复核未确认，无载荷。startup-observe-ci2dr51u无调试参数持续30秒，PID44943与renderer存在，后续sample见正常NSApplication事件循环。",
    "当前190条封存资源（141hash2、10nested cdhash、39symlink）未发现差异；codesign明确列出4个额外同步运行文件，未读取内容、移动或删除；不将其直接当CDP退出根因。环境当前无代理env，系统代理存在但127.0.0.1绕过true，不回填旧run。",
    "主入口编译资源仅作指定字面计数，openDevTools/toggleDevTools各1次；无控制流解码或调用，不当作可用接口。未知wss9227只作未识别服务线索，没有盲发操作。",
    "CUA核对界面时报告Mac已锁定且自动解锁失败，已请用户手动解锁；此前钥匙串窗口状态问题仍未得到确认。未用其他渠道绕过锁屏或代替用户操作系统授权。",
    "PID44943经独立profile/启动世代复核后仅SIGTERM结束主进程；最终同世代测试进程无残留，未自动清整树或结束原同步服务。原普通窗口恢复等待解锁，不能称已恢复。",
    "make check通过18 Rust/5 Web/8 WK/3 Gecko HTML；make test-frida共38项通过。两位只读子Agent与Parent完成诊断/review，Source/文档同步；代码仍只是可选观察工具，没有新增正式注入后端或成功载荷。",
    "用户回复钥匙串窗口没注意到（保留未知），并明确已手动解锁继续。续接d210ec9，工作区干净，当前aDrive6.9.3无主进程；先恢复普通窗口和核对实际公开菜单入口。",
    "解锁后CUA恢复普通首页；修改/Window菜单未见开发者工具，首页标题右键未见上下文菜单。此次实际打开偏好设置，所见普通锁定/隐私/传输/更新/账号项无调试或外部扩展入口；未改选项，返回首页。仅覆盖所查界面。",
    "按已有授权正常退出普通实例后，startup-observe-yudc69f4以system HOME/新Chromium profile/CDP运行45秒；PID74757约0.706秒被观察到退出0，约1.055秒跟踪集合为空。日志有DevTools listening但未捕获可探测监听，HTTP回执0，未提交载荷；不能写成超时、空列表或从未监听。",
    "只读子Agent adrive_harness_audit复核新旧run主程序SHA/启动逻辑一致，观察器整体源码不同；旧桌面状态及共享系统状态未控制，不作严格锁屏对照。新run无sample，不能套用旧钥匙串等待栈。匹配request哈希的源码已保存source快照。",
    "最终正常恢复普通实例PID75682，CUA确认首页/最近看过，进程无本次profile或调试参数；新run跟踪过的4个PID同世代无残留，未发送终止信号或清同步服务，restoration-check.json已保存。没有确认新的系统授权提示。",
    "本次只同步实测记录与任务上下文，无产品/观察器代码变更。Parent自审与只读子Agent文档review完成，修正矩阵中初次静态阶段的时态歧义；doc-check、tracking-check及diff-check通过，不重复外推既有测试为注入成功。"
  ],
  "stop_reason": "已排除当前桌面锁定这一操作阻塞，但仍没有可执行的外部早期接口或稳定CDP页面；根因证据不足。获得新的明确目标侧入口/调试构建或能解释启动退出的诊断证据后恢复，不重复请求用户已表示没有的资料，也不改保护制造成功。"
}
```

上下文r6：Parent/main，single-writer，续接d210ec9。用户已解锁，菜单/偏好设置及新run yudc69f4完成，普通首页已恢复；钥匙串提示状态与快速退出根因仍未知。当前缺口是可执行的目标侧入口，任务保持受阻，不计注入成功。证据见[启动条件复核](compatibility/adrive-startup.md)；仅有新的入口或诊断证据时继续，不调用未确认服务、修改保护或重放Unknown。

## 最近完成的验证

<a id="t-081"></a>
### T-081 · GitHub 预印本引用与读者入口更新

```tracking-task
{
  "id": "T-081",
  "name": "GitHub 预印本引用与读者入口更新",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "从代码仓库首页可阅读与引用 arXiv 已公开的 Injectra 论文。",
  "scope": "双语 README、CITATION.cff、GitHub About 网站与说明、当前协作指引、文档导航和本地及远端核验。",
  "acceptance": "论文元数据与 arXiv 匹配，软件引用保留；中英文读者入口、CFF 校验与 GitHub 默认分支及 About 回读通过。",
  "execution_ref": "archive/T-081.md#t-081",
  "acceptance_evidence": [
    "6fc022c 已推送至 main。GitHub 渲染的双语 README 均有论文页、PDF、BibTeX 与 DOI。GitHub About Website 已回读。",
    "首选论文引文通过 CFF 1.2 schema。GitHub 页面显示 Cite this repository 按钮。"
  ],
  "unplanned_reason": "2026-11-22 用户提供 arXiv:2611.20713，要求更新 GitHub。"
}
```

[执行记录](archive/T-081.md#t-081)

<a id="t-076"></a>
### T-076 · 论文迁移与代码仓库历史净化

[上下文](agent-context/tasks/T-076.md) · [执行归档](archive/T-076.md#t-076) · [v1执行](archive/T-076-v1.md#t-076)

```tracking-task
{
  "id": "T-076",
  "name": "论文迁移与代码仓库历史净化",
  "version": "v2",
  "mode": "lightweight",
  "status": "done",
  "goal": "将论文资料迁入专用工作区，清理Injectra当前目录及受控Git可达历史，交付核验结果；公开由用户自行操作。",
  "scope": "保留同一GitHub仓库及private状态，不换仓库身份、不执行公开。交付已完成迁移与受控历史净化，保全原投稿快照、WIP和旧私有恢复资料。明确保留GitHub旧SHA对象尚可读的边界，不承诺服务端物理抹除。",
  "acceptance": "新位置稿件可编辑/编译；Injectra主工作区无paper/paper-en，本地及远端新克隆无对应路径历史与已知稿件blob；代码/WIP及旧版本私有保全，仓库保持private，用户掌握后续公开选择。",
  "execution_ref": "archive/T-076.md#t-076",
  "acceptance_evidence": [
    "84份工作文件迁入私有论文工作区works/injectra，PAPER-001/DIR-119登记，原正文/图稿保留，新位置中英文编译通过。",
    "Injectra主工作区无paper/paper-en；本地2231个对象及远端新克隆1945个对象中，目录历史和已知非短稿件blob匹配均为0；38个受控引用及5个远端分支/标签已净化。",
    "原Git完整历史及提交快照私有保留；7个旧工作树和31项WIP保全并隔离默认发布；论文管理仓库231项原研究WIP未改。",
    "用户明确保留仓库身份、由自己操作公开；当前仍private。GitHub旧SHA对象仍可读取的边界已说明，未冒称服务端物理删除。",
    "代码make check通过，论文编译及父工作区链接4185项通过；父工作区完整检查受已有临床贡献CSV尾空白阻塞，未修改无关文件。"
  ],
  "unplanned_reason": "用户明确要求稿件迁移、历史净化并以清理完成作为重新公开条件。",
  "previous_versions": [
    "v1"
  ]
}
```

<a id="t-071"></a>
### T-071 · Git 分叉成果整合

```tracking-task
{
  "id": "T-071",
  "name": "Git 分叉成果整合",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将英文论文和GitHub展示/CI两路已提交成果整合到统一main，并同步远端和当前工作树。",
  "scope": "保留原提交与恢复分支，非破坏性合并共享README/导航/检查入口；不重写论文正文或历史、不重置/强推、不删除工作树或分支，保持GitHub private。",
  "acceptance": "main包含两路原提交且与origin/main同步，工作区无冲突；中英文稿/作者与原证据保留，双语项目介绍和CI能力保留；文档/任务/元数据检查及双语构建通过。",
  "execution_ref": "archive/T-071.md#t-071",
  "acceptance_evidence": [
    "非破坏性合并提交c531566，父提交efe50c2与92abfee均保留为祖先；两个恢复分支保留，未reset/rebase/强推或删除分支。",
    "main、origin/main及GitHub功能分支完成统一；本地与远端均无ahead/behind，GitHub仍PRIVATE。",
    "75个论文/作者/图稿/构建文件Git对象哈希与英文稿提交一致，14个GitHub配置对象原样保留；README手动整合双语项目介绍与中英文稿导航，论文CI覆盖双语构建。",
    "make check、文档/任务、GitHub YAML/CFF schema、actionlint和中英文make paper/paper-en均通过；仓库外branch-integration-20261116保存前状态和构建日志。"
  ],
  "unplanned_reason": "2026-11-16用户提供两agent分叉图并要求处理；本地main独有英文稿，远端独有5个GitHub完善提交。"
}
```

[合并、恢复点与验证](archive/T-071.md#t-071)。

<a id="t-046"></a>
### T-046 · 通用 CLI 与 Windows 验证里程碑发布

```tracking-task
{
  "id": "T-046",
  "name": "通用 CLI 与 Windows 验证里程碑发布",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "为当前通用CLI与Windows验证进展创建可追溯注解式里程碑tag，并推送和核对远端。",
  "scope": "新增milestone/generic-cli-windows-validation，发布覆盖CLI prepare/dev、Windows35/38及剩余3项边界；仅推送新tag，不移动旧tag、不改CLI版本、不创建安装包或GitHub Release。",
  "acceptance": "注解tag指向含交付映射的本轮里程碑提交；远端tag对象与解引用SHA均与本地一致，已有tag保持不变。",
  "execution_ref": "archive/T-046.md#t-046",
  "acceptance_evidence": [
    "注解tag milestone/generic-cli-windows-validation，对象b4e82e3955c1d947cf583f903fc1881221c8033e，精确指向aaa254a3ddc0d48ff61bc3109cd2b736b45eb36e；含当前CLI/Windows35/38边界与发布映射。",
    "显式推送此tag成功；ls-remote回读注解对象和解引用SHA均与本地相同，原两个tag对象未改变。",
    "Parent核对本地工作区干净、能力/证据基线134cf12、CLI/Windows正式与实验范围及剩余3项；本轮仅元数据变更，doc-check/tracking-check/diff-check通过。"
  ],
  "unplanned_reason": "2026-11-13用户明确要求给当前通用CLI和Windows验证进展打里程碑tag并推远端。"
}
```

[执行与远端核对](archive/T-046.md#t-046)。

<a id="t-045"></a>
### T-045 · Windows 豆包双插件应用

```tracking-task
{
  "id": "T-045",
  "name": "Windows 豆包双插件应用",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将独立插件库的豆包快捷窗口多主题及论文阅读悬浮聊天应用到win-lenovo豆包，保留可用效果。",
  "scope": "使用现有外部Bundle和CLI，分别定位launcher/chat页面；不复制插件进入Injectra源码、不发消息/读聊天、不改安装包；需要退出已有用户实例时另确认。",
  "acceptance": "两个Bundle在正确Windows页面完成注入并检查插件状态；论文未打开时明确区分等待PDF与实际阅读效果；目标会话保持可供用户查看。",
  "execution_ref": "archive/T-045.md#t-045",
  "acceptance_evidence": [
    "外部插件库eeaca6a的两个发布Bundle已部署且SHA256一致；用户授权后通过托盘退出菜单正常结束旧豆包，原数据目录重启，调试监听仅127.0.0.1。",
    "Windows本机Rust CLI分别向launcher/chat精确目标返回applied；主题0.1.1为sakura，背景rgb(255,241,246)/正文rgb(74,36,53)；论文0.3.0为waiting-for-pdf，未验证PDF实际布局。",
    "插件与豆包会话保留供用户查看；未改注入器/插件源码、不读聊天/凭据、不发送消息。单项证据compatibility/doubao.md，原始结果doubao-windows/apply-53d21ba01182/verification-final.json。"
  ],
  "unplanned_reason": "用户在Windows复验后要求实际应用已有豆包两插件。"
}
```

[执行与恢复记录](archive/T-045.md#t-045)。

<a id="t-043"></a>
### T-043 · Windows 全应用注入复验

[恢复上下文 r1](tasks/T-043-context.md) · [逐应用证据](validation/windows-apps.md)。

```tracking-task
{
  "id": "T-043",
  "name": "Windows 全应用注入复验",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "对照Mac已尝试的全部应用，在Windows逐款复验接入、共享Web注入合同及适用的后续路线；FlowUs、Manus跳过。",
  "scope": "Windows已安装应用盘点、runtime/CDP及后续Gadget/pre-runtime/Gecko候选；Mac编写工具，远端构建/运行，独立测试实例，既有用户进程保留；控制端与目标平台分别标明。",
  "acceptance": "Mac应用清单逐项有Windows结果/缺项，区分安装/入口/真实注入；支持页面覆盖JS/CSS/HTML、交互、更新、清理；其他路线条件/失败及剩余工作明确，不能只测CDP就宣称全部路线完成。",
  "execution_ref": "archive/T-043.md#t-043",
  "acceptance_evidence": [
    "38安装项全清单尝试完成，29页面正向、9本轮未取得页面；2用户跳过、4原Mac静态候选另列。完整方法、限制及raw run在validation/windows-apps.md。",
    "Windows原生CLI编译及选定合同单测/doc tests通过；Gecko/Hook/pre-runtime相互区分，不外推全平台全App兼容。安装与入口错误纠正，旧run和源应用保留。"
  ],
  "unplanned_reason": "用户明确要求Windows重走Mac全部应用注入流程。"
}
```

[关闭执行与证据](archive/T-043.md#t-043)。


<a id="t-042"></a>
### T-042 · 嵌套归档与不透明入口接入

```tracking-task
{
  "id": "T-042",
  "name": "嵌套归档与不透明入口接入",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "修复通用准备器将Electron嵌套ASAR入口当磁盘文件的覆盖缺口，以通用包入口委托策略接入QQ并验证CLI dev。",
  "scope": "只改通用入口解析/策略及测试文档；保留原入口字节及原加载器，验证主模块身份/解析；派生副本、QQ已批准shared数据模式，不动原实例/原包。",
  "acceptance": "普通目录/ASAR回归、嵌套归档与委托夹具保持main身份/相对解析；QQ真实主页面至少两版JS/CSS/HTML动态更新并验证包摘要；不增加品牌判断。",
  "execution_ref": "archive/T-042.md#t-042",
  "acceptance_evidence": [
    "5846000通用入口/框架元数据覆盖修复；QQ实际主页面三条Executed、两版增量与清理通过，原归档字节不改。",
    "make check、3项入口单测、三布局真实Electron回归及文档/任务/差异检查通过；没有品牌分支，旧失败结果保留。"
  ],
  "unplanned_reason": "用户指出QQ已有成功路线，新准备器方法覆盖不完整，要求继续纠正。"
}
```

[执行与验收](archive/T-042.md#t-042)。


<a id="t-040"></a>
### T-040 · 通用注入核心与 pre-runtime dev 模式

```tracking-task
{
  "id": "T-040",
  "name": "通用注入核心与 pre-runtime dev 模式",
  "version": "v3",
  "mode": "lightweight",
  "status": "done",
  "goal": "选择性撤回平台化代码，保留通用runtime并交付CLI prepare/dev页面增量闭环。",
  "scope": "删除工作台、Studio、完整workspace及启动增量/导出；提取Bootstrap、最小来源及执行正确性；精简准备器，只改派生副本，保留历史和运行数据。",
  "acceptance": "runtime合同回归；目录/ASAR准备、CLI动态更新、多目标/Unknown正确性；QQ/Claude优先实机验证并如实限定证据；无平台依赖。",
  "execution_ref": "archive/T-040-cli.md#t-040",
  "acceptance_evidence": [
    "CLI平台删减与prepare/dev闭环完成，代码提交a403982、323db43；源代码与历史WIP有仓库外恢复快照。",
    "make check、Electron、双布局dev、多窗口/错误/Unknown合同、core/native独立构建及Frida回归通过。Claude本地页面实机通过，QQ Unsupported及console限制如实记录。"
  ],
  "unplanned_reason": "用户纠正查看平台含义：先注入少量dev代码，在原App看实时更新，先更新文档。",
  "previous_versions": [
    "v1",
    "v2"
  ]
}
```



[当前范围](architecture/dev-mode.md) · [v1历史与退役执行](archive/T-040.md#t-040)。v3已按用户批准的CLI收敛计划完成；[v2定义](archive/T-040-v2.md)保留。

[CLI收敛执行与证据](archive/T-040-cli.md#t-040)。


<a id="t-041"></a>
### T-041 · 通用注入 dev 模式文档校准

```tracking-task
{
  "id": "T-041",
  "name": "通用注入 dev 模式文档校准",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将文档和任务导航统一到用户澄清的通用注入核心与轻量dev模式，消除工作台仍在推进的误导。",
  "scope": "仅更新项目文档、任务/决策及当前工作树的只读同步；保留旧方案与代码事实，不删除/回退代码，不恢复实现，不操作应用进程。",
  "acceptance": "README/项目约束/需求/架构/开发/代码地图/实施专题/任务索引一致；T040版本迁移有历史映射；文档与任务校验、只读review通过。",
  "execution_ref": "archive/T-041.md#t-041",
  "acceptance_evidence": [
    "当前范围、入口导航与旧版实现状态已统一；T-040 v1定义/证据保留，v2待启动；未修改源码或应用。",
    "只读review发现的早期runtime措辞及旧Parent执行指令已修正；main与server文档检查、tracking-check、diff-check通过。"
  ],
  "unplanned_reason": "用户明确要求先更新之前的相关文档。"
}
```

[执行与文档校验证据](archive/T-041.md#t-041)。

<a id="t-039"></a>
### T-039 · QQ粉紫主题资源补丁预览

```tracking-task
{
  "id": "T-039",
  "name": "QQ粉紫主题资源补丁预览",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "通过已验证QQ资源启动加载方案，在真实窗口预览粉色与紫色主题并保留用户查看。",
  "scope": "按用户明确选择共享原QQ数据；仅新副本资源/签名与插件装配，不修改原安装包，不登录/发送消息；主题源码归独立插件库。",
  "acceptance": "两套主题在真实QQ窗口可见且可切换，原生输入/DOM保持，恢复入口有效；测试/review/文档与提交完成。",
  "execution_ref": "archive/T-039.md#t-039",
  "acceptance_evidence": [
    "User-approved shared-data QQ preview loaded qq.pastel-themes from the separate plugin library. Native UI switching through pink, purple, original and pink passed, computed colors matched, editorSame=true. Preview PID90625 retained.",
    "Plugin commit eeaca6a contains the implementation and bundle. Plugin make check: 47 passed, including 5 QQ tests. Injectra make check and 10 resource-patch tests passed; documentation, tracking and diff reviewed."
  ],
  "unplanned_reason": "用户明确共享QQ原数据无问题，要求直接实现QQ粉色、紫色主题。"
}
```

[Live validation](compatibility/qq-pastel-preview.md) - [Execution](archive/T-039.md#t-039)

<a id="t-038"></a>
### T-038 · QQ腾讯视频Claude资源补丁顺序验证

```tracking-task
{
  "id": "T-038",
  "name": "QQ腾讯视频Claude资源补丁顺序验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "按QQ、腾讯视频、Claude顺序在独立测试副本验证资源补丁代码执行。",
  "scope": "仅测试副本资源/入口/完整性和本地签名修改；保留原安装包、原会话与账号数据；不登录或发送消息，不修改系统保护；不注册正式后端。",
  "acceptance": "按指定顺序三款均有真实页面执行与交互证据，或准确保存实际失败阶段；保留原会话，核对原关键文件及测试副本进程。",
  "execution_ref": "archive/T-038.md#t-038",
  "acceptance_evidence": [
    "按QQ、腾讯视频、Claude串行实际启动：QQ旧共享账号条件下取得标记/回执，不能计隔离通过；新身份去共享组后Mach注册拒绝。腾讯动画HTML候选首页未见执行。Claude重建完整性摘要后本地壳页面代码、可读中文及交互回执通过。",
    "原QQ69729、Claude680原世代保留，所有已测副本路径无进程；各run原关键文件哈希一致，不代表整个原包逐字节核对。Claude远端内容与登录业务未测试；没有操作账号/消息。",
    "make check及9项资源工具测试通过，Parent自审源/证据/范围，文档/代码地图同步；失败及旧原始结果保留。"
  ],
  "unplanned_reason": "用户明确要求推送里程碑tag，再依次尝试三款应用。"
}
```

[执行与证据](archive/T-038.md#t-038)

<a id="t-037"></a>
### T-037 · pre-runtime 里程碑远端同步

```tracking-task
{
  "id": "T-037",
  "name": "pre-runtime 里程碑远端同步",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "推送并核验已创建的里程碑tag。",
  "scope": "仅推送milestone/pre-runtime-web-injection并核对远端对象；不移动tag。",
  "acceptance": "远端注解tag对象及解引用提交与本地一致。",
  "execution_ref": "archive/T-037.md#t-037",
  "acceptance_evidence": [
    "git push成功；远端tag对象75a2b12a867866c2f07db648e5337127cd3fe732，解引用04a7013e2b3838db635850daf12edb810f064b36，与本地一致。"
  ],
  "unplanned_reason": "用户明确要求推送里程碑tag，再依次尝试三款应用。"
}
```

[执行与证据](archive/T-037.md#t-037)

<a id="t-036"></a>
### T-036 · pre-runtime 里程碑标记

```tracking-task
{
  "id": "T-036",
  "name": "pre-runtime 里程碑标记",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "为已验证的pre-runtime真实页面资源补丁进展创建可追溯的Git里程碑tag。",
  "scope": "仅创建本地注解tag并同步映射和执行记录；标记已验证提交04a7013，不改变版本号、历史tag或远端。",
  "acceptance": "tag对象为annotated tag，解引用精确指向04a7013e2b3838db635850daf12edb810f064b36，说明载明实机证据及适用条件。",
  "execution_ref": "archive/T-036.md#t-036",
  "acceptance_evidence": [
    "milestone/pre-runtime-web-injection已创建，tag对象75a2b12a867866c2f07db648e5337127cd3fe732，类型tag；解引用04a7013e2b3838db635850daf12edb810f064b36。",
    "注解说明真实本地登录壳页面loaded/applied/clicked证据、资源补丁/测试签名及隔离条件；本地标记，不外推生产后端或登录后业务。"
  ],
  "unplanned_reason": "用户明确将此进展认定为pre-runtime里程碑并要求打tag。"
}
```

[里程碑映射](releases.md) · [执行记录](archive/T-036.md#t-036)

<a id="t-035"></a>
### T-035 · 阿里云盘测试副本资源补丁验证

```tracking-task
{
  "id": "T-035",
  "name": "阿里云盘测试副本资源补丁验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "在阿里云盘独立测试副本中修改真实Web资源入口，验证最小bootstrap能否在原应用页面执行。",
  "scope": "仅修改仓库外新建测试副本的Web资源、ASAR完整性信息和测试签名；独立HOME/profile，保留原安装包与账号数据；不修改fuse或系统保护，不注册正式产品后端，不加载实际插件。",
  "acceptance": "真实副本页面正常打开，页面脚本返回本次随机标识并出现匹配的可见标记；或明确保存失败阶段及诊断。记录副本/原包身份、修改差异、签名与资源完整性条件；原普通窗口恢复，历史CDP/Frida结果不覆盖。",
  "execution_ref": "archive/T-035.md#t-035",
  "acceptance_evidence": [
    "独立测试副本adrive-resource-ZEAQtJ在真实dist/index.html#/login执行共享runtime，nonce bfde8ea5e8；loaded/applied/clicked回执及CUA可见标记、按钮交互通过；范围限本地登录壳页面。",
    "保留ASAR/fuses/runtime，副本采用ad-hoc签名并显式允许本地库加载；独立目录与测试钥匙串。失败run及原始回执保留，新增严格顺序/颜色检查复核通过。原普通首页80119恢复，副本进程无残留，4个原关键文件哈希一致。",
    "make check及5项可选资源补丁单测通过，原包保护/归档写入完成/回执误报review问题已修正，文档与代码地图同步；无正式产品后端或插件变更。"
  ],
  "unplanned_reason": "用户明确要求直接在阿里云盘测试副本实施资源补丁，先验证代码在真实页面执行；与T-034只读外部入口核查分开。"
}
```

[真实页面结果与构建条件](compatibility/adrive-resource-patch.md) · [执行与review](archive/T-035.md#t-035)

<a id="t-033"></a>
### T-033 · 阿里云盘 Frida Gadget 与原生 Hook 验证

```tracking-task
{
  "id": "T-033",
  "name": "阿里云盘 Frida Gadget 与原生 Hook 验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "按用户要求改走Frida Gadget/原生Hook，验证阿里云盘原包的接入、原生方法和页面注入，或定位阻止后续阶段的实际条件。",
  "scope": "当前6.9.3、受控新HOME/profile、Gadget required及文档化原生接入；沿用正常退出原实例授权，结束后恢复普通窗口；不修改原包签名、fuse或系统保护。",
  "acceptance": "取得真实身份及原生Hook/页面效果证据，或明确加载/附加前置失败；保留新run与包状态，清理自有实例并恢复普通窗口，不将CDP失败外推到Frida，也不把配置当实际加载成功。",
  "execution_ref": "archive/T-033.md#t-033",
  "acceptance_evidence": [
    "阿里6.9.3真实Gadget required启动未建立监听或身份回执；同一核验测试PID直接Frida attach返回PermissionDeniedError。未进入原生Hook/页面执行，前置失败与静态权限条件分开记录。",
    "临时控制器清理抛错导致初次附加回执未落盘，保留未知；后续单独保存附加结果。核验身份后结束未响应终止的自有测试PID31707，无该profile残留，普通窗口恢复并确认首页导航；文档与任务检查通过。"
  ],
  "unplanned_reason": "用户明确要求阿里云盘尝试Frida Gadget或Hook，不继续只测CDP。"
}
```

[Frida实测](compatibility/adrive-frida.md) · [执行与review](archive/T-033.md#t-033)

<a id="t-032"></a>
### T-032 · macOS 十款应用顺序注入验证

```tracking-task
{
  "id": "T-032",
  "name": "macOS 十款应用顺序注入验证",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "goal": "按用户指定顺序对10款macOS应用逐一尝试接入与实际runtime注入，获得可复现成功证据或准确的实测阻塞及下一条件。",
  "scope": "当前Apple Silicon本机应用；依次尝试CDP/已有原生页面后端，检查独立目录与已有实例；只用自有临时UI载荷验证并清理，保留账号/同步任务/文档；不改签名/系统保护或未授权结束已有进程。",
  "acceptance": "10款均有当前版本/路径/运行条件及明确尝试结果；取得页面时验证JS/CSS/HTML或如实记录HTML限制、交互、更新与清理；失败保留阶段与证据，不以肯定可行为结论，不以仅识别宿主作为注入成功。",
  "execution_ref": "archive/T-032.md#t-032",
  "acceptance_evidence": [
    "10款已按顺序实际尝试；百度网盘、千问、Anytype、Xmind、网易云在已测页面上通过；阿里、企业微信、Claude、腾讯视频、QQ接入未完成，逐项限制及证据见报告。",
    "用户QQ/阿里退出授权已落实并恢复普通窗口；阿里恢复时为6.9.3，新增Node/CDP补测未取得页面，Node调试开关关闭有只读证据；旧6.8.0结果保留。",
    "18次新进程实验及原实例接入观察完成，成功项面板清理、测试进程退出、日志备份与签名状态分别核验；任务/文档/差异检查和自审通过，没有将批次完成误报为全部应用支持。"
  ],
  "unplanned_reason": "用户明确要求对旧列表中的10款应用依次实际尝试。"
}
```

[逐应用结果](validation/macos-ten-apps.md) · [执行与review](archive/T-032.md#t-032)

<a id="t-031"></a>
### T-031 · macOS 应用未验清单与硬件范围确认

```tracking-task
{
  "id": "T-031",
  "name": "macOS 应用未验清单与硬件范围确认",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "从原应用列表提取未完成验证的真实应用，并记录用户排除Intel Mac的硬件范围。",
  "scope": "只读核对兼容性表及后续WebKit记录，更新macOS硬件范围与任务/决策；不启动或重试应用，不改变保留的抖音窗口。",
  "acceptance": "14款未进入完整注入验证、2款尝试未取得页面、部分/版本未复验分别列明；后续Easydict单列；Intel硬件从后续范围移除，历史证据不改。",
  "execution_ref": "archive/T-031.md#t-031",
  "acceptance_evidence": [
    "按兼容性表状态列提取14款未验证；微信开发者工具和CocosCreator为尝试未取得页面，Figma部分通过、豆包2.34.6仅入口；后来Easydict接入未完成单列。D-011与README/需求/矩阵记录Apple Silicon硬件范围，Intel不继续列作缺口；无代码或应用操作。"
  ],
  "unplanned_reason": "用户要求回到先前macOS应用列表查看未验证项，并明确不考虑Intel芯片。"
}
```

[清单核对与范围记录](archive/T-031.md#t-031) · [D-011](DECISIONS.md#d-011)

<a id="t-030"></a>
### T-030 · 注入适配复用边界与插件化阈值确认

```tracking-task
{
  "id": "T-030",
  "name": "注入适配复用边界与插件化阈值确认",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "说明当前正式注入实现的复用范围、应用专用部分和Hook预览的实际链路，并记录用户确定的32个适配方案插件化阈值。",
  "scope": "定向只读检查正式后端/Hook测试/预览证据，更新架构与需求决策；不新增插件加载器或改运行代码，不操作保留的抖音窗口。",
  "acceptance": "代码证据支持通用/专用结论；明确方案计数与应用数量区别、第33个方案前插件化要求和当前静态装配状态；文档/任务校验及review通过。",
  "execution_ref": "archive/T-030.md#t-030",
  "acceptance_evidence": [
    "代码核对确认正式核心与后端没有抖音品牌特判，Electron桥接依赖宿主ABI；Hook动态查NSApp类而非硬编码AtomApplication，T-029应用专用协调不作为通用后端。D-010记录用户32方案阈值及第33个方案前插件化要求、计数与验收；文档/任务检查通过。"
  ],
  "unplanned_reason": "用户担忧按应用适配不可持续，并明确将适配方案的插件化阈值设为32。"
}
```

[复用与32方案约束](architecture/boundaries.md) · [执行与review](archive/T-030.md#t-030)

<a id="t-029"></a>
### T-029 · 抖音 Hook 触发主题插件预览

```tracking-task
{
  "id": "T-029",
  "name": "抖音 Hook 触发主题插件预览",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "让实际宿主Hook捕获调用后，通过已有Web桥接向抖音真实页面加载原图片/紫雾主题插件，并保留可见窗口供用户查看。",
  "scope": "显式启动独立实例、读取独立插件库原bundle、Hook触发后CLI apply及页面主题切换/读回；不复制插件到Injectra，不改原包或系统设置，完成后保留窗口。",
  "acceptance": "真实Hook调用非零后才apply，原插件和目标身份可定位；页面读回主题生效并提供可见窗口或截图；明确Hook/页面桥接分工与会话保留。",
  "execution_ref": "archive/T-029.md#t-029",
  "acceptance_evidence": [
    "真实宿主Hook捕获5次调用后触发原主题加载（恢复时6/6完成）。独立实例PID53083的真实精选页面读回0.2.0/purple/enabled/control，原生截图确认紫雾外观及控件，窗口保留用户查看。CLI回执曾Unknown，停止悬挂主导航后原排队注入完成，未重放。"
  ],
  "unplanned_reason": "用户要求用当前Hook方案实际注入之前的抖音主题插件并查看效果。"
}
```

[预览、保留窗口与执行证据](archive/T-029.md#t-029)

<a id="t-028"></a>
### T-028 · 抖音实际宿主方法 Hook 验证

```tracking-task
{
  "id": "T-028",
  "name": "抖音实际宿主方法 Hook 验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "验证在抖音原包受控实例内，对真实宿主的Objective-C方法实施保持原行为的分派Hook，并取得应用自然调用及恢复证据。",
  "scope": "Gadget required接入，真实宿主方法的文档化分派API；独立HOME/profile和自有进程，不改原包/系统保护，不读账号或业务载荷；并行只读分析旧optional崩溃，不重跑已知失败。",
  "acceptance": "核对实际接收对象、方法定义类、原IMP所属映像；捕获非探针主动调用的宿主调用，确认原方法继续执行及恢复/卸载；或保存明确新阻塞。禁止把测试对象/主动调用计作自然业务调用，禁止外推Interceptor支持。",
  "execution_ref": "archive/T-028.md#t-028",
  "acceptance_evidence": [
    "抖音8.7原包真实NSApp的AtomApplication.sendEvent:方法分派Hook通过：两次无窗口操作30秒复测为360/360和最终默认命令147/147原调用完成，实际类/原实现Electron Framework/主线程核验一致；恢复、卸载及4个自有进程退出确认，主文件哈希/签名通过。保留初次8秒0调用失败；不外推业务逻辑或Interceptor。make check、31项Frida测试和review通过。"
  ],
  "unplanned_reason": "用户明确要求继续尝试抖音Hook；在原包和系统保护不变的边界内，把已通过的自有对象方法分派验证推进到真实宿主。"
}
```

[真实宿主Hook实测](compatibility/douyin-host-hook.md) · [执行与review](archive/T-028.md#t-028)

<a id="t-027"></a>
### T-027 · 抖音 Frida Interceptor 授权重试

```tracking-task
{
  "id": "T-027",
  "name": "抖音 Frida Interceptor 授权重试",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "在用户可完成系统密码授权的条件下，重试原包外部Frida attach与Gadget optional两条Interceptor路线，区分授权未完成与目标代码签名限制。",
  "scope": "独立home/profile、自有实例，观察系统授权由用户输入密码，纯abs函数Hook不改返回；原包、系统保护与旧证据不变，不接入账号或用户实例。",
  "acceptance": "两条路线有新run及准确阶段结果；若出现授权窗口等待用户完成，记录授权是否实际发生；记录Hook回调/卸载或阻塞、签名/哈希与进程退出，不把缺少授权的失败外推成最终不兼容。",
  "execution_ref": "archive/T-027.md#t-027",
  "acceptance_evidence": [
    "按用户要求重试：抖音外部attach两次PermissionDenied（截止180秒但立即拒绝），首次用户确认没有授权窗口；optional新PID44878在listener前CODESIGNING/Invalid Page。新增自有get-task-allow空进程外部attach及同agent Hook通过，补齐对照证据；4个测试PID退出，3次原包哈希/签名通过。旧run与未唯一定位的历史超时原因保留。"
  ],
  "unplanned_reason": "用户明确要求重试之前失败的两条Hook路线，并指出上次离开时未输入系统授权密码。"
}
```

[复测与授权事实](compatibility/douyin-hook-auth-retry.md) · [执行与review](archive/T-027.md#t-027)

<a id="t-026"></a>
### T-026 · 抖音 Frida Objective-C 分派 Hook 验证

```tracking-task
{
  "id": "T-026",
  "name": "抖音 Frida Objective-C 分派 Hook 验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "验证抖音原包在Gadget required模式下能否对专用Objective-C对象实施方法分派Hook，并保持原结果及恢复方法。",
  "scope": "独立home/profile、自有测试对象与实例；复用Gadget接入，新增方法指针Hook；不改应用包、签名、系统保护或业务对象，不重跑旧页面套件。",
  "acceptance": "记录真实进程身份、原方法/Hook调用/恢复证据或明确阻塞阶段；核验主文件哈希、签名与自有进程退出。不得外推为Interceptor、任意业务方法或正式CLI支持。",
  "execution_ref": "archive/T-026.md#t-026",
  "acceptance_evidence": [
    "抖音8.7.0原包内自有NSObject子类hash的IMP Hook实测通过：两次回调，原结果一致，恢复后计数不再增长，agent成功卸载；运行r2hmbl3w和补强清理判定后的eo1jroii保留。主程序哈希/签名通过，自有进程退出；不外推业务方法或Interceptor。make check及26项Frida测试通过。"
  ],
  "unplanned_reason": "用户要求继续推进抖音新Frida Hook方案，前序Interceptor路线受限，测试同保护边界内的方法分派路线。"
}
```

[实机机制验证](compatibility/douyin-objc-hook.md) · [执行与review](archive/T-026.md#t-026)

<a id="t-025"></a>
### T-025 · 抖音 Frida 原生函数 Hook 可行性验证

```tracking-task
{
  "id": "T-025",
  "name": "抖音 Frida 原生函数 Hook 可行性验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "验证抖音8.7.0原包的外部Frida attach及Interceptor函数Hook前提、回调和卸载，区别于已验证的Gadget页面桥接。",
  "scope": "签名/进程/可选Frida环境核对，独立home/profile受控实例的无返回值改写Hook测试，证据/文档；不重签名、改系统保护或用户实例，不访问账号和业务数据。",
  "acceptance": "取得真实函数Hook回调和卸载证据，或明确记录阻止进入Hook的实际阶段与错误；身份/签名/自有进程退出确认，不将旧页面注入成功或配置检查当新Hook成功。",
  "execution_ref": "archive/T-025.md#t-025",
  "acceptance_evidence": [
    "新原生Hook可行性验证已执行并得到受限结论：抖音8.7外部attach PermissionDenied；Gadget optional在listener前被CODESIGNING/Invalid Page终止，均未进入Interceptor。自有空进程同agent真实Hook/卸载通过；本轮不交付抖音Hook能力。哈希/签名、退出、证据与回归已核验。"
  ],
  "unplanned_reason": "用户要求抖音测试Frida Hook，并纠正不重复已有方案，要验证新方案。"
}
```

[新方案实测](compatibility/douyin-native-hook.md) · [执行与review](archive/T-025.md#t-025)

<a id="t-024"></a>
### T-024 · Thunderbird HTML 注入实机验证收口

```tracking-task
{
  "id": "T-024",
  "name": "Thunderbird HTML 注入实机验证收口",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "继续验证Thunderbird159.0主界面HTML注入缺口，以真实页面效果与清理回读闭合可行路线或明确不可行边界。",
  "scope": "独立空配置实例、HTML构造路径诊断与测试适配、原合同回归及证据文档；不新增正式CLI后端、不改安装包/安全设置、不接入邮箱账号。",
  "acceptance": "主界面HTML字符串载荷路线有真实效果与更新/清理证据，或保留无法支持的具体阻塞；旧innerHTML失败与BiDi限制独立保留，不改历史run/冒充全协议支持；自有进程退出，回归/review完成。",
  "execution_ref": "archive/T-024.md#t-024",
  "acceptance_evidence": [
    "测试用DOMParser→importNode装配路线在Thunderbird159.0主界面通过37项检查，gHjeHb及最终DxFYST两次成功；默认合同fjBUxN仍27项成功/原HTML失败/partial。原失败、BiDi限制和正式CLI未适配均保留；5次自有实例已退出，截图已核对；make check和review通过。仅验证阶段收口。"
  ],
  "unplanned_reason": "用户指出截图中的Thunderbird验证未收口，选择先补齐实机验证、正式CLI另行推进。"
}
```

[验收报告](validation/thunderbird-html.md) · [执行与review证据](archive/T-024.md#t-024)

## 最近完成的集成

<a id="t-023"></a>
### T-023 · Gecko 验证成果合入 main

```tracking-task
{
  "id": "T-023",
  "name": "Gecko 验证成果合入 main",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将Firefox和Thunderbird已记录的实机验证成果快进合入本地main，保持支持边界和原始证据。",
  "scope": "本地Git快进、主分支回归、当前集成状态文档；不推送、不重新启动应用、不改正式产品功能或历史验收结论。",
  "acceptance": "main包含9531cad及前置2c0117c；make check/test-frida、脚本语法与文档任务检查通过；Thunderbird partial和正式Gecko后端未交付的边界保持；来源标记核验、两工作树干净。",
  "execution_ref": "archive/T-023.md#t-023",
  "acceptance_evidence": [
    "main从885b8b5快进至9531cad，包含Firefox2c0117c和Thunderbird9531cad；无冲突，两边原未提交内容为空。",
    "main上make check/test-frida通过：18 Rust、5 Web、8 WK host、23 Python；新增脚本语法与JSON、已测源码无差异核验通过。",
    "Firefox验证通过、Thunderbird严格合同partial及HTML/BiDi限制原样保留；正式CLI未新增Gecko后端，未重启应用或重跑实机验证。",
    "T-021/T-022提交来源标记核验；本条所在集成记录提交也带来源标记，随后快进main并核验两工作树干净；未推送。"
  ],
  "unplanned_reason": "用户明确要求合并到main。"
}
```

本窗口/root、single-writer；输入9531cad，main输入885b8b5，均已核对干净。main已接收验证成果；当前记录随本次提交移交main，本窗口分支作为接收快照。[执行与核验](archive/T-023.md#t-023)。


## 本工作树最近完成

<a id="t-022"></a>
### T-022 · macOS Thunderbird 安装与实机验证

```tracking-task
{
  "id": "T-022",
  "name": "macOS Thunderbird 安装与实机验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "在Mac安装官方Thunderbird，在独立空配置验证宿主接入、共享runtime执行与清理。",
  "scope": "官方正式版下载校验、用户Applications安装；独立HOME/profile下应用窗口及自有内容页的接入、JS/CSS/HTML、交互、更新移除、Promise/异常与隔离；脚本、文档和提交。不登录邮箱、不导入账号、不发送邮件、不改默认客户端，不新增公开产品后端。",
  "acceptance": "精确版本/来源/hash/签名可追溯；真实Thunderbird实例有目标识别和逐项结果；失败及未测如实保留；只退出本次实例，保留安装；自审和项目检查通过。",
  "execution_ref": "archive/T-022.md#t-022",
  "acceptance_evidence": [
    "Thunderbird159.0官方安装完成，用户Applications保留；SHA512、Mozilla签名与spctl验签通过，精确来源和下载参数锁定。",
    "最终thunderbird-gecko-Ta3rSb有27项成功检查：内容页JS/CSS/HTML、主界面JS/CSS+DOM控件、更新移除、异常、隔离及失效目标拒绝通过；主界面HTML按钮字符串被清空，严格整组为partial/退出1，未伪报全通过。",
    "已确认标准BiDi getTree不枚举Thunderbird标签页；原环境执行依赖显式系统访问、Thunderbird宿主枚举与Gecko调试接口，未修改正式后端或共享runtime。",
    "两张实际截图已查看；10次检查/尝试的自有PID全部退出，路径复查无残留。测试账号均为空，安装及初始化默认配置保留；未导入账号、发送邮件或设置默认客户端。",
    "make check、Firefox默认安装准备回归及脚本语法检查通过；原失败run、项目检查和自审留档；本条所在提交含来源标记并核验。成果在本工作分支，未合入main/推送。"
  ],
  "unplanned_reason": "用户要求Thunderbird在Mac安装并验证，并要求继续。"
}
```

本窗口/root、single-writer，输入2c0117c；交付记录在本工作分支。已完成安装及范围内验证，严格整组为partial；该结果不冒充全量支持。[验证说明](thunderbird-validation.md) · [执行与关闭上下文](archive/T-022.md#t-022)。


## 本工作树最新完成

<a id="t-021"></a>
### T-021 · macOS Gecko 实机接入验证

```tracking-task
{
  "id": "T-021",
  "name": "macOS Gecko 实机接入验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "下载官方Firefox，在Mac独立配置实例上验证Gecko页面接入与共享Web runtime执行，明确正式产品适配缺口。",
  "scope": "官方macOS Firefox下载、校验及仓库外保存；新增可复用验证脚本；独立配置/本地测试页上的BiDi发现、JS/CSS/HTML、Promise/异常、更新清理及目标隔离测试；文档和提交。不新增公开后端/crate，不改已有架构，不操作原账号和默认浏览器设置。",
  "acceptance": "记录精确版本/来源/hash和Mac架构；实际页面验证有逐项结果，失败与未测如实保留；只退出本次实例；说明能否复用共享runtime及正式CLI是否支持；文档、review和检查通过。",
  "execution_ref": "archive/T-021.md#t-021",
  "acceptance_evidence": [
    "官方Firefox160.0已下载到Mac仓库外缓存，SHA512、Mozilla签名及spctl验签通过；实际会话PID/profile与自有启动实例一致。",
    "firefox-bidi-Js5cnC的15项真实页面检查通过，包括共享runtime的JS/CSS/HTML、交互/Promise/异常、更新清理、页面隔离与失效目标拒绝；截图已查看，测试进程退出并复查无残留。",
    "初次初始化超时和旧realm错误码断言失误的run均保留；当前CDP CLI接入该Firefox为404，正式BiDi后端尚未实现，不外推Thunderbird。",
    "make check及脚本语法通过；文档/任务检查、自审和带来源标记提交完成。本工作分支保存验证脚本和记录，未合入main/推送。"
  ],
  "unplanned_reason": "用户明确要求下载Mac上的Gecko桌面软件并实际测试。"
}
```

本窗口/root、single-writer；基线885b8b5，交付记录在本工作分支。下载副本和运行证据保留在Mac外部缓存，正式后端未变。[验证说明](gecko-validation.md) · [执行与关闭上下文](archive/T-021.md#t-021)。


## 最近完成的集成

<a id="t-020"></a>
### T-020 · 设备边界解耦成果合入 main

```tracking-task
{
  "id": "T-020",
  "name": "设备边界解耦成果合入 main",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将T-019已验证成果快进合入本地main并确认主分支状态。",
  "scope": "本地Git快进、集成回归及当前状态文档；不推送、不重新操作用户真实应用、不修改功能。",
  "acceptance": "main包含c6d0cf3和全部T-019实现；make check/test-frida及文档任务检查通过；来源标记核验；两工作树干净。",
  "execution_ref": "archive/T-020.md#t-020",
  "acceptance_evidence": [
    "main从74844e7快进至c6d0cf3，完整包含24ca687、01cbf7f和T-019关闭记录；无冲突，无未提交内容覆盖。",
    "main上make check/test-frida通过：18 Rust、5 Web、8 WK host、23 Python；功能源码与c6d0cf3无差异；未重新启动真实应用。",
    "三个T-019提交来源标记核验；本条所在集成记录提交也带来源标记，随后快进main并核验两工作树干净；未推送。"
  ],
  "unplanned_reason": "用户明确要求合并到main。"
}
```

本窗口/root、single-writer；输入c6d0cf3，main输入74844e7，均已核对干净。main已接收全部实现；当前状态与集成记录随本次提交移交main，本窗口分支只作接收快照。[执行与核验](archive/T-020.md#t-020)。


## 本工作树最近完成

<a id="t-019"></a>
### T-019 · 控制端与目标设备边界解耦

```tracking-task
{
  "id": "T-019",
  "name": "控制端与目标设备边界解耦",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "goal": "消除控制端本机与目标设备混用，建立设备扩展接口，保持现有Mac行为。",
  "scope": "Frida内部控制端/会话/目标provider/连接器分离；v2会话并兼容v1；页面ID加入设备进程作用域；Mac宿主发现与WK执行分离；测试和文档。不新增crate、不改core/Web公开契约、CLI命令，不实现手机/USB/ADB或自动恢复。",
  "acceptance": "未知设备在本机核验/连接前拒绝；不同设备/进程的相同局部ID不互认；旧会话无损读取；Mac目标身份核验及既有独立宿主回归通过；文档、自审及带来源标记提交完成。",
  "execution_ref": "archive/T-019.md#t-019",
  "acceptance_evidence": [
    "24ca687分离控制端执行、目标身份provider、连接器及v2会话；01cbf7f分离WK宿主并完成回调、输入与诊断补强。core/Web及CDP源码、crate依赖和CLI命令保持。",
    "18 Rust、5 Web、8 WK host、23 Python及独立CDP/Gadget/WK宿主验证通过；旧v1抖音会话发现7页且源SHA未变。原targets超时与后续通过分别保留，见validation/device-boundaries.md。",
    "自审、文档/任务检查和来源标记核验完成；当前只有Mac实现，手机入口是可替换接口而非兼容声明；旧页面ID需重新发现。本工作分支交付，未合入main或推送。"
  ],
  "priority": "P1",
  "unplanned_reason": "用户明确要求review并解决控制端/目标设备及扩展入口问题，同时不实现手机端。"
}
```

[审查与设计](architecture/device-boundaries.md) · [关闭上下文](archive/T-019-context.md) · [执行](archive/T-019.md#t-019)

## 最近完成的集成

<a id="t-018"></a>
### T-018 · macOS 多引擎成果合入 main

```tracking-task
{
  "id": "T-018",
  "name": "macOS 多引擎成果合入 main",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将T-017已验证成果快进合入本地main，同步当前交付状态并核验主分支。",
  "scope": "仅本地Git集成、当前状态文档及集成回归；不推送，不批量改写历史，不重新操作用户真实应用，不改变架构和功能。",
  "acceptance": "main包含c2f090f及其全部功能提交；make check/test-frida通过；当前说明不再误称未合入；新提交具有来源trailer；main和本窗口工作树干净。",
  "execution_ref": "archive/T-018.md#t-018",
  "acceptance_evidence": [
    "本地main快进接收c2f090f及完整实现链，无冲突、无覆盖；功能源码与eb42869一致。",
    "main上的make check/test-frida通过（18 Rust、5 Web、6 Python），文档/任务校验通过；当前交付状态已同步。",
    "所有本次新建提交均含Commit-Origin: chinami-mac-work并核验；main及本窗口分支收口至同一提交，未推送。"
  ],
  "unplanned_reason": "用户明确要求合入main；T-017原交付不包含主分支集成。"
}
```



本窗口/root为唯一Parent，single-writer；main已快进接收2bc763d（包含c2f090f及全部功能提交），当前权威写入位置为main。本窗口分支跟随接收结果，作为main的已采用快照。原主树基线62c1676，无未提交内容被覆盖。 [执行与核验](archive/T-018.md#t-018)。

## 本工作树已关闭任务

<a id="t-017"></a>
### T-017 · macOS 多引擎接入与正式工具整合

```tracking-task
{
  "id": "T-017",
  "name": "macOS 多引擎接入与正式工具整合",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "goal": "在macOS arm64统一交付Chromium/CDP、Electron Gadget与WebKit主页面注入，按引擎/宿主/路线分别验收。",
  "scope": "保留现有核心契约与共享runtime；新增并列后端、共享Frida桥接、CLI选择、锁定可选环境、CEF/NW.js/WKWebView验证；不推进Windows/Gecko/iframe/自动重注入，不改第三方安装包/系统保护，不自动重启用户应用。",
  "acceptance": "既有CDP回归通过；Gadget正式CLI在独立Electron及抖音真实页面通过；CEF/NW.js独立宿主通过；WebKit独立宿主与至少一个真实应用通过；结果/异常/Unknown/资源生命周期明确；文档、review和可恢复提交完成。",
  "execution_ref": "archive/T-017.md#t-017",
  "acceptance_evidence": [
    "正式CLI默认CDP兼容，新增Electron Gadget/WKWebView并列后端；core/Web契约与唯一runtime保持。",
    "macOS arm64：抖音8.7.0、独立Electron36、CEF156/NW.js0.119.2、独立双WKWebView及用户批准的真实Codex Switcher0.2.11通过对应合同/CLI检查；原CDP Electron45回归通过。",
    "最终18 Rust/5 Web/6 Python测试、原生清理/控制端退出、可移出源码运行、文档/任务检查与自审通过；实现eb42869及前置提交可恢复，运行证据仓库外保存。",
    "已按授权退出本次真实测试新实例，未导入原账号或执行账号切换；Gadget ABI/加载条件、未验证平台及极端阻塞边界如实记录；未合入main/推送，不声称所有Mac软件可注入。"
  ],
  "priority": "P1",
  "unplanned_reason": "2026-11-10用户确认Mac优先、Chromium+WebKit、正式工具交付、并列后端扩展、仅主页面、复用Python/Frida，并明确Implement the plan。"
}
```

[关闭上下文](archive/T-017-context.md) · [实施与验收](macos-delivery.md) · [执行](archive/T-017.md#t-017)

## 已关闭任务

<a id="t-016"></a>
### T-016 · 插件集中迁移与注入核心职责隔离

```tracking-task
{
  "id": "T-016",
  "name": "插件集中迁移与注入核心职责隔离",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将全部已识别的Injectra用户插件和可复用插件载荷集中到独立web-ui-plugins库，移除旧位置并禁止核心仓库保存插件。",
  "scope": "Injectra与统一插件库的插件迁移、论文旧项目删除和Git元数据备份、两组临时定制脚本、测试解耦、引用与边界文档；不操作运行应用，不迁移注入桥接或删除历史run证据。",
  "acceptance": "迁入文件hash一致且无覆盖；插件目录集中、旧活跃源码位置删除；Injectra无可交付插件包、测试不依赖插件库；两库构建/测试及文档任务检查通过；review、迁移清单和可恢复提交完成。",
  "execution_ref": "archive/T-016.md#t-016",
  "acceptance_evidence": [
    "7项插件集中到指定web-ui-plugins库，53文件迁入前SHA核对，5个旧活跃目录删除且论文Git备份可恢复；统一库67908ba，22插件测试通过；核心无可交付插件Bundle，16 Rust/5 Web、Electron10项及参考离线检查通过；review及文档/任务检查完成。"
  ],
  "unplanned_reason": "用户明确要求插件全部集中并在旧位置删除，核心项目不得含插件。"
}
```

[迁移与验收](migrations/plugin-boundary.md) · [执行与review证据](archive/T-016.md#t-016)

<a id="t-015"></a>
### T-015 · 当前文档精简与历史下沉

```tracking-task
{
  "id": "T-015",
  "name": "当前文档精简与历史下沉",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "按用户批准清单减少默认阅读与重复维护，保留独有契约、已关闭任务定义及历史实测证据。",
  "scope": "任务入口及历史任务目录；架构/契约合并；旧评估和验收正文归档；T-002/T-008关闭上下文合并删除；修复导航与引用。",
  "acceptance": "已关闭任务及Execution/Step/Decision完整且唯一；契约独有条款保留；历史验收/评估正文可追溯；默认首读明显缩短；删除仅限批准文件；review及文档/任务校验通过。",
  "execution_ref": "archive/T-015.md#t-015",
  "acceptance_evidence": [
    "重复契约/关闭上下文3份已合并删除；旧评估与原验收正文移入归档；默认任务入口改为轻量tasks.md，TODO保留校验器要求的权威状态；40条历史tracking记录逐字段一致，原历史正文/上下文/契约条款保全检查通过；文档和任务校验通过。"
  ],
  "unplanned_reason": "用户明确批准文档清理清单，并要求慎重清理。"
}
```

[执行证据](archive/T-015.md#t-015)

<a id="t-014"></a>
### T-014 · 应用平台与内核兼容性总表

```tracking-task
{
  "id": "T-014",
  "name": "应用平台与内核兼容性总表",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "用一张当前兼容性总表统一应用、平台、版本、宿主/内核、接入路线与验证状态，替代碎片化状态入口。",
  "scope": "兼容性矩阵、README/文档导航、旧报告入口及外部REPORT.txt指向；原始历史正文留底，不改尝试/源码/应用状态。",
  "acceptance": "原40候选无遗漏；合并豆包历史成功、抖音新路线、Figma/双宿主后续证据与分类勘误；不同版本/平台/路线不混算；总表成为默认入口；原REPORT正文可恢复；review、文档与任务检查通过。",
  "execution_ref": "archive/T-014.md#t-014",
  "acceptance_evidence": [
    "当前总表收录41应用名/44版本路线组合，原40候选覆盖检查通过；合并豆包、抖音、Figma、双宿主后续成果与勘误；README/docs导航及旧REPORT收敛到总表，旧正文SHA逐字节留底；review和文档/任务检查通过，仅文档和报告入口改动。"
  ],
  "unplanned_reason": "用户明确要求合并每个应用的平台/内核等为一张表，旧碎片入口不再作为当前阅读入口。"
}
```

[当前总表](compatibility/current-matrix.md) · [执行与review](archive/T-014.md#t-014)

<a id="t-013"></a>
### T-013 · 软件注入参考实现归档

```tracking-task
{
  "id": "T-013",
  "name": "软件注入参考实现归档",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将已确认的软件接入参考源码和启动样例归档到主worktree，按软件导航并可靠统计，保持产品边界。",
  "scope": "references中的抖音Gadget源码、共享桥接/生成器、Figma/优酷/WorkBuddy启动样例、独立依赖与离线检查及文档/来源/统计；不集成为产品后端、不启动或附加应用、不迁入运行数据。",
  "acceptance": "四款软件入口、来源版本与验证边界可检索；共享代码只存/计一次；解除旧Probe运行依赖并保持唯一Web runtime；参考目录独立于产品workspace/默认代码检查；静态/离线载荷、产品回归、文档/任务及review通过后提交。",
  "execution_ref": "archive/T-013.md#t-013",
  "acceptance_evidence": [
    "四款软件参考入口及来源/历史范围已归档；抖音共享agent/bridge和Web程序生成器单列，CDP案例只保存各自启动条件，不复制后端或Web runtime。",
    "来源SHA核对、独立Rust生成器、Python/JS/Shell静态检查、3个agent离线编译、DOM载荷smoke通过；生成apply与历史实测产物逐字节一致。",
    "主仓库make check通过：8 crate架构、格式/clippy、16 Rust和5 Web测试；参考目录不在产品workspace，未启动或附加任何目标应用。",
    "分组统计每文件唯一归属，共享173/应用入口163/验证188/维护153行（本提交口径），原Probe历史保留；文档/任务检查、自审与独立main提交完成。"
  ],
  "unplanned_reason": "2026-11-04用户明确确认references参考归档方案，并要求合入主worktree后提交；不额外创建产品发布里程碑。"
}
```

[参考入口](../references/README.md) · [执行与review](archive/T-013.md#t-013)

<a id="t-012"></a>
### T-012 · 抖音非 CDP 阶段性成果归档

```tracking-task
{
  "id": "T-012",
  "name": "抖音非 CDP 阶段性成果归档",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将用户认可的抖音非CDP阶段性成果采纳到main，形成准确、可复核、可检索的结果与代码来源记录。",
  "scope": "非CDP实测报告、脱敏证据、导航/验证/决策与本次归档执行；不整体迁入探针代码、不改产品行为、不重写旧实测或普查统计、不推送。",
  "acceptance": "8.7真实页面成功、7.9失败和后续复验失败分别记录；13项来源及源码差异可复核；阶段性用户认可不扩大为产品交付；review、文档/任务检查通过并独立提交main。",
  "execution_ref": "archive/T-012.md#t-012",
  "acceptance_evidence": [
    "已核对认可run的13项全部通过及8.7运行环境，生成不含凭据/profile/原始日志的证据摘要；完整Probe提交及验证脚本差异可追溯。",
    "报告、导航、验证与D-005统一记录非CDP阶段性成功，保留版本漂移/旧帧/失败边界；main仍只装配CDP产品后端。",
    "自审、文档/任务/证据一致性及差异检查通过；本记录所在提交为独立main归档提交，未推送。"
  ],
  "unplanned_reason": "2026-11-04用户明确认可本轮抖音成功并要求整理提交main；本任务归档阶段性成果，不额外创建产品发布里程碑。"
}
```

[实测报告](compatibility/douyin-gadget.md) · [脱敏证据](compatibility/douyin-gadget-evidence.json) · [执行与review](archive/T-012.md#t-012)

<a id="t-011"></a>
### T-011 · Figma CDP 验证结果归档

```tracking-task
{
  "id": "T-011",
  "name": "Figma CDP 验证结果归档",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将侧会话Figma接入与黑屏排查证据归档，明确仍复用现有CDP注入实现。",
  "scope": "新增Figma兼容性报告与归档执行，补充导航和验证入口；不改产品代码、安装包、历史普查结果或应用进程，不推送。",
  "acceptance": "入口条件、外壳注入、在线页面恢复及未验证范围分开记录；根因推断不过度承诺；历史证据保留；完成review、文档和任务校验并独立本地提交。",
  "execution_ref": "archive/T-011.md#t-011",
  "acceptance_evidence": [
    "已核对三个独立run摘要；明确CDP分类、内部开关副作用、首轮实际点击、重开黑屏和代理加重启后的登录页证据；不回填全组基线通过统计。",
    "自审、make doc-check、project-tracking-check及git diff --check通过；本记录所在独立提交仅含文档，不重跑真实应用或扩大兼容性结论。"
  ],
  "unplanned_reason": "2026-11-03用户要求先提交本侧会话结果；本任务只负责归档，保留SIDE-FIGMA-001各次实测身份。"
}
```

[兼容性报告](compatibility/figma.md) · [执行及review](archive/T-011.md#t-011)

<a id="t-010"></a>
### T-010 · 抖音与双宿主 CDP 接入排查

```tracking-task
{
  "id": "T-010",
  "name": "抖音与双宿主 CDP 接入排查",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "查明抖音、WorkBuddy、优酷此前未完成验证的具体阶段与原因，并在可控条件下复验当前注入核心。",
  "scope": "定向检查三款应用启动代码、既有日志及必要的新建测试实例；复验现有CLI与自有面板；记录CocosCreator观察线索、Figma后续方向及微信开发者工具跳过决定；不改安装包或注入核心。",
  "acceptance": "三款应用各有基于证据的根因或明确未决边界；可达页面完成受控注入/交互/更新/清理，无法验证者准确记录停止原因；历史尝试保留，测试进程有清理审计，文档与任务检查通过。",
  "execution_ref": "archive/T-010.md#t-010",
  "acceptance_evidence": [
    "WorkBuddy与优酷经宿主目录/沙箱路径调整后使用原CLI完成整组基线验证；抖音3次新尝试未取得调试入口，具体参数处理机制仍未确认。新增6条脱敏记录，原31次历史保留；53个记录PID的定向清理复查无残留；自审与文档/任务检查通过。"
  ],
  "unplanned_reason": "2026-11-03用户要求重点排查抖音、WorkBuddy和优酷；微信开发者工具保留历史并跳过。"
}
```

[排查报告](compatibility/macos-cdp-followup.md) · [新增尝试](compatibility/macos-cdp-followup-attempts.csv) · [执行与review](archive/T-010.md#t-010)

<a id="t-009"></a>
### T-009 · 本机应用 CDP 注入普查结果归档

```tracking-task
{
  "id": "T-009",
  "name": "本机应用 CDP 注入普查结果归档",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "将本轮本机应用普查的可复核结果、复验原因与适用边界整理为仓库证据并提交。",
  "scope": "新增兼容性报告与脱敏尝试清单，更新文档导航、验证入口和任务记录；不改源码、不重跑应用、不提交原始运行数据。",
  "acceptance": "222个应用包、40个候选、26个尝试应用和31次尝试口径一致；首次与最终结果分开；失败和未测边界明确；review、文档及任务检查通过，形成独立本地提交。",
  "execution_ref": "archive/T-009.md#t-009",
  "acceptance_evidence": [
    "兼容性报告覆盖40个候选及方法边界；31条脱敏尝试与原始结果逐条核对，首次16个、最终20个完整通过的口径保留；自审、make doc-check、任务结构检查及git diff --check通过。仅文档与证据摘要变更，本条所在提交为独立本地归档提交。"
  ],
  "unplanned_reason": "用户要求将已完成的本机应用CDP注入普查结果整理并提交。"
}
```

[普查报告](compatibility/macos-cdp-survey.md) · [逐次尝试](compatibility/macos-cdp-survey-attempts.csv) · [执行与review证据](archive/T-009.md#t-009)

<a id="t-008"></a>
### T-008 · 长期注入架构基础重构

```tracking-task
{
  "id": "T-008",
  "name": "长期注入架构基础重构",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "goal": "现在建立跨执行域注入基础，迁移现有CDP Web能力，并以原生契约测试证明长期扩展位置。",
  "scope": "core/Web/native/application契约及用例、CDP迁移、平台宿主拆分、兼容回归、架构与任务文档；不实现真实原生后端或跨平台兼容。",
  "acceptance": "公共core无Web/JSON/系统实现依赖；后端实例身份隔离；Web页面与原生内存契约分离；部分操作和执行未知准确；CLI及manifest兼容；make check、Electron及独立构建/依赖检查通过；review与分步提交可追溯。",
  "priority": "P1",
  "unplanned_reason": "用户批准并明确要求实施长期架构基础重构计划。",
  "execution_ref": "archive/T-008.md#t-008",
  "acceptance_evidence": [
    "8 crate长期执行域架构落实；目标身份/能力/错误确定性、独立原生内存契约、平台宿主拆分及兼容迁移完成。16 Rust、5 Web、真实Electron10核心项及兼容断言、独立构建与架构依赖门通过；自审完成，三阶段提交可追溯。原生仅契约与测试缓冲区。"
  ]
}
```

[验收报告](validation/architecture-foundation.md) · [执行与review证据](archive/T-008.md#t-008) · [关闭上下文](archive/T-008.md#t-008-context)

<a id="t-007"></a>
### T-007 · 长期扩展架构适配评估

```tracking-task
{
  "id": "T-007",
  "name": "长期扩展架构适配评估",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "评估当前仓库是否能承接多平台、多Web运行时及未来原生/内存注入，给出有证据的结构调整必要性和时机。",
  "scope": "现有模块、依赖、接口、构建与测试结构的只读审阅；新增评估报告及任务导航，不实施源码重构或新增后端。",
  "acceptance": "给出保留项、扩展障碍、调整优先级/触发条件/代价及验收方法；分清已证实结构与未验证兼容性；报告和任务检查通过。",
  "execution_ref": "archive/T-007.md#t-007",
  "acceptance_evidence": [
    "已完成5个crate、共享Web和构建测试入口审阅；offline Cargo metadata证实依赖方向；报告列出A-01至A-05、条件化调整顺序及验收；review和文档/任务检查通过。仅形成候选评估，无源码重构或新增兼容性结论。"
  ],
  "unplanned_reason": "用户在明确长期发展路线后要求评估当前仓库结构。"
}
```

[评估报告](archive/architecture-evolution-assessment.md) · [执行与review证据](archive/T-007.md#t-007)

<a id="t-006"></a>
### T-006 · Xmind 架构图排版演示

```tracking-task
{
  "id": "T-006",
  "name": "Xmind 架构图排版演示",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "在用户打开的Xmind中，以保留原图的方式演示可读的模块结构与runtime注入路径。",
  "scope": "通过Xmind界面新建或复制演示画布并排版；仅新增副本/演示，不覆盖原图，不改产品代码。",
  "acceptance": "原画布保留；演示画布可见、结构及当前执行路径可读；核对界面结果并记录保存状态。",
  "execution_ref": "archive/T-006.md#t-006",
  "acceptance_evidence": [
    "已通过Xmind界面制作01·模块结构（22主题、六层逻辑图）及02·runtime路径（7主题、5条直线箭头）；原画布40主题保留；另存演示文件，UI无Edited标识且文件存在；review、文档及任务检查通过。"
  ],
  "unplanned_reason": "用户明确要求直接操作当前打开的Xmind进行演示。"
}
```

[界面操作与review证据](archive/T-006.md#t-006)

<a id="t-005"></a>
### T-005 · runtime 注入产品边界校准

```tracking-task
{
  "id": "T-005",
  "name": "runtime 注入产品边界校准",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "按用户批注与定位图片统一当前产品为代码注入工具／核心，仅交付runtime注入能力。",
  "scope": "项目定位、需求、架构职责、使用与验收说明、导航及决策记录；不修改源码、命令行为或历史验收证据。",
  "acceptance": "当前注入合同、使用者责任、后续候选方向明确且跨文档一致；已有清理接口仅记为实现事实；review、文档与任务结构检查通过。",
  "execution_ref": "archive/T-005.md#t-005",
  "acceptance_evidence": [
    "定位、责任及当前验收已统一，D-003记录用户纠正；review、make doc-check、任务结构检查与git diff --check通过；仅Markdown变更。"
  ],
  "unplanned_reason": "用户纠正产品范围并明确要求同步文档与当前产品边界。"
}
```

[产品边界](requirements.md) · [执行与review证据](archive/T-005.md#t-005)

<a id="t-004"></a>
### T-004 · MVP 验收收口与仓库推送

```tracking-task
{
  "id": "T-004",
  "name": "MVP 验收收口与仓库推送",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "记录用户已完成MVP验收，整理可追溯交付提交并推送用户建立的远端仓库。",
  "scope": "验收与版本映射文档、现有工作区和历史审阅、必要检查、提交和Git推送；无产品功能扩展。",
  "acceptance": "用户验收结论已落盘；review与检查通过；提交及MVP版本标识可追溯；远端目标正确且推送成功，确认远端提交与本地一致。",
  "execution_ref": "archive/T-004.md#t-004",
  "acceptance_evidence": [
    "用户验收已记录；review、make check与任务检查通过；main与v0.1.0-mvp已推送sqmw/injectra，ls-remote确认交付提交a763157一致；远端初始化LICENSE历史保留。"
  ],
  "unplanned_reason": "用户确认MVP通过并要求整理提交推送。"
}
```

[交付记录](releases.md) · [执行证据](archive/T-004.md#t-004)

<a id="t-003"></a>
### T-003 · 豆包 Electron 兼容性验证

```tracking-task
{
  "id": "T-003",
  "name": "豆包 Electron 兼容性验证",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "以本机已安装豆包验证Injectra核心链路，并如实识别其宿主和接入边界。",
  "scope": "应用版本/宿主识别、调试入口探测、真实页面CSS/HTML/JS注入与清理、兼容性记录；优先独立profile，不改包或账号操作。",
  "acceptance": "给出有证据的宿主类型和CDP可达性结论；可达则验证发现、注入、交互、重复应用与清理；不可达保留失败证据及具体阻塞；记录运行副作用和恢复状态。",
  "execution_ref": "archive/T-003.md#t-003",
  "acceptance_evidence": [
    "已识别为豆包2.33.5定制Chromium147，非标准Electron；现有CLI真实页面注入、交互、更新与清理通过，原调试端口关闭并恢复正常豆包。详见compatibility/doubao.md及归档执行。"
  ],
  "unplanned_reason": "用户指定真实豆包兼容性验证。"
}
```

名称沿用任务建立时的用户目标；实测宿主已纠正为定制Chromium，不计作标准Electron。
[实测报告](compatibility/doubao.md) · [执行记录](archive/T-003.md#t-003)

<a id="t-002"></a>
### T-002 · macOS Electron 注入核心 MVP

```tracking-task
{
  "id": "T-002",
  "name": "macOS Electron 注入核心 MVP",
  "version": "v1",
  "mode": "staged",
  "status": "done",
  "goal": "提供可运行CLI，向显式开放本地调试端口的Electron页面注入共享CSS/HTML/JS并移除受管理改动。",
  "scope": "Rust CLI；核心契约；共享Web载荷；CDP适配；macOS启动参数规划；独立Electron验证；文档与测试。",
  "acceptance": "页面发现和精确目标选择；CSS/HTML/JS注入与移除实测；重复应用不累积节点；脚本异常可见；拒绝非本地调试地址；核心不依赖具体适配；构建、测试、review与Electron闭环通过。",
  "priority": "P1",
  "unplanned_reason": "首次CLI垂直切片，暂不增加独立Milestone聚合。",
  "execution_ref": "archive/T-002.md#t-002",
  "acceptance_evidence": [
    "CLI核心验收通过：共享CSS/HTML/JS在真实macOS Electron fixture完成发现、注入、交互、更新、清理与失败路径；6项Rust、5项Web、10项Electron检查通过；review及文档完成，见validation.md和归档执行。"
  ]
}
```

[恢复上下文](archive/T-002.md#t-002-context) · [执行与步骤](archive/T-002.md#t-002)

<a id="t-001"></a>
### T-001 · Injectra 项目初始化

```tracking-task
{
  "id": "T-001",
  "name": "Injectra 项目初始化",
  "version": "v1",
  "mode": "lightweight",
  "status": "done",
  "goal": "建立可追踪的项目基础并核对 macOS Electron MVP 的需求与架构输入。",
  "scope": "Git 初始化；项目文档与任务骨架；读取分享需求；确定 MVP 工程初始化边界。",
  "acceptance": "Git、README、docs 入口、AGENTS、gitignore 可用；架构明确共享 Web 与可替换适配边界；已核对分享中的功能与技术栈，工程初始化范围可据此确定；完成适配当前产物的检查与 review。",
  "execution_ref": "archive/T-001.md#t-001",
  "acceptance_evidence": [
    "d55ffa5 保存基础骨架；make check、29条本地链接及tracking检查通过；分享正文已读取并写入requirements，用户确认CLI核心优先，实际实现归属T-002。"
  ],
  "unplanned_reason": "首次项目初始化，需求正文尚未取得，暂不建立无依据的 Milestone。"
}
```

[初始化证据](archive/T-001.md#t-001)
