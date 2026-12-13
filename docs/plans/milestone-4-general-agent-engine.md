# 第四个里程碑规划：面向 Agent 的通用发现、嵌套帧树与多引擎覆盖扩展（M-004）

权威状态与验收见[M-004](../TODO.md#m-004)，长期边界决策见[D-017](../DECISIONS.md#d-017)、[D-016](../DECISIONS.md#d-016)与[D-010](../DECISIONS.md#d-010)。本文件记录定位校准、三阶段演进目标、通用机制与外部生态边界，不重复维护第二份任务状态。

## 定位校准：通用性（O(1) 机制复用）与 Agent 零胶水调用

- **承接基线**：[M-003](../TODO.md#m-003)（`milestone/empirical-closure-and-rust-asar`）已在双端商业宿主上实证 `html_mode="dom"`（`PolicyBlocked` 分离）、跨平台纯 Rust ASAR `prepare`→`dev` 与 `session attach-v8`→`dev` 的端到端闭环。
- **核心判断校准**：
  1. **以一般性、通用型（O(1) 机制复用）为主线，不以本地“安全防御”借口制造调用摩擦**：Injectra 的真实主要调用方是人类开发者与 LLM/Agent 编排系统。要求调用方自行编写 OS 特定脚本检索 `--pid`、`--exe` 与引擎 DLL 全路径，或仅因“本地路径匹配”拒绝显式传入的模块短名，会把脆弱胶水转嫁给每个调用方。`NotExecuted` / `Executed` / `Unknown` 确定性模型用于保障执行语义真实可信，而非限制合法本地调用方。
  2. **按“机制通用性 O(1) vs 私有加壳 O(N) vs 时机切层”划分边界**：
     - **纳入通用核心（O(1) 原语）**：跨应用可复用的二进制与运行时机制——纯 Rust PE `.edata` 导出表 V8 符号扫描、基于二进制特征标记的自定义 Chromium/Gecko 引擎识别、进程运行态与活动端口只读发现、嵌套帧树（`iframe` / OOPIF / `<webview>`）寻址与独立世代追踪，以及标准协议后端（`gecko-bidi`）。
     - **保持核心外（O(N) 私有适配）**：针对单个商业软件私有壳/定制虚拟机/密钥解密的静态逆向脱壳工具按 [D-010](../DECISIONS.md#d-010) 不进入核心主干。
     - **Timing Layer Switching（静态受限即引导切换运行期）**：面对 V8 `.jsc` 字节码或 Tauri/系统 WebView 的编译期嵌入式前端资源，`inspect-app` 与 `prepare` 在明确拒绝静态改包的同时返回结构化 `reason_codes` 与 `suggested_routes`（如引导切换至 `cdp`、`windows-v8`、`electron-gadget` 或 `webkit`），避免上层 Agent 在单一时机上停滞。
- **非破坏约束**：新增 `session discover` 与 `session launch --route cdp|gecko-bidi` 严格只读发现或仅使用显式隔离的 `--user-data-dir` 启动受控实例；禁止未经用户授权强杀、重签或覆盖正在运行的日常应用实例。

## 三阶段演进路线

| 顺序 | 任务 | 核心产出 | 阶段验收边界 |
| --- | --- | --- | --- |
| 阶段 1 | [T-094](../TODO.md#t-094) | Agent 原生进程/引擎自动发现与零胶水会话附加/启动 | 新增无 `unsafe` PE `.edata` MSVC V8 导出表解析与 `find_v8_modules`；新增 `session discover`（区分主进程与 `--type=*` 辅助进程、识别活动 CDP 端口与 `host_stage`）；升级 `session attach-v8` 支持 `--app` 或 `--pid` 一步自动解析与短模块名匹配（多主实例仅在歧义时以 `NotExecuted` 返回候选 PID）；扩展 `session launch --route cdp` 受控启动与就绪等待；双端实机验证通过。 |
| 阶段 2 | [T-095](../TODO.md#t-095) | 嵌套帧树（`iframe` / OOPIF / `<webview>`）寻址与独立执行 | 扩展 `PageContext` 为 `MainFrame` / `SubFrame` / `GuestView` 并保持单一 `web/runtime.js` 不变；新增 `targets --include-frames` 保持既有默认 `targets` 与单窗 `dev` 100% 兼容；实现 CDP（OOPIF 与同进程 `Page.getFrameTree` + main-world `contextId`）、Bootstrap（`${wcId}_frame_${proc}_${rout}` 独立世代与重装失效）及 ElectronGadget 子帧支持；真实 Electron 45.2.1 双帧端到端验收通过。 |
| 阶段 3 | [T-096](../TODO.md#t-096) | 通用宿主二进制覆盖扩展、切层引导与正式 `crates/gecko-bidi` | 基于二进制特征标记（BMH）识别 `HostFamily::CustomChromium` 与 `HostFamily::Gecko`（无需应用品牌硬编码）；为受阻静态/签名路线输出结构化 `reason_codes` 与 `suggested_routes`；新建仅依赖既有 workspace 协议栈的 `crates/gecko-bidi`（15 crate 架构白名单、`D-010` `9/32` 策略登记、含 `session.end` 释放与 `SubFrame` 支持）；通过真实 Firefox `160.0`、`Quark.app` 只读识别及双端全量回归。 |
