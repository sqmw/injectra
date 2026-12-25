# M-009 · 通用多引擎注入底座与零句柄配方演进

目标：基于跨应用注入生态调研与 T-131..T-138 实测缺口，在不写应用品牌补丁、忽略小众边缘引擎的前提下，将 Injectra 升级为面向主流桌面 Web-UI 引擎的通用注入底座，并在协议层消除日常全生命周期的句柄续传与宿主盲区。

主线聚焦主流桌面 Web-UI 引擎：`Electron`、`QtWebEngine`、`Windows WebView2`、`CEF / JCEF`、`Gecko`、`NW.js` 与受控 `WKWebView`；不覆盖 Sciter/Ultralight/Neutralino 等小众引擎，不倒退共享 `web/runtime.js` 至 ES5，不引入版本强耦合的 CEF C ABI 结构体偏移 Hook（保持 [D-019](../DECISIONS.md#d-019)）。

## 架构边界与不变量

- `injectra-core` 维持零外部依赖，不包含页面、JS、JSON 或宿主假设；`injectra-native` 维持 [D-004](../DECISIONS.md#d-004) 隔离；`references/` 维持 [D-006](../DECISIONS.md#d-006) 独立；历史验证证据不可改写。
- [D-010](../DECISIONS.md#d-010) 正式适配策略计数保持 `10/32`（`W3C WebDriver Classic` 后端留待后续里程碑独立评估）。
- `HostRecipe` v1 与 `PayloadBinding` v1 保持向后兼容，禁止持久化 `pid`/`port`/`target_id` 等瞬态字段；CLI 默认 JSON 形状与 `--machine` 退出码（`0/2/3/4/5`）与 [D-022](../DECISIONS.md#d-022) 进度语义保持不变。
- 核心、宿主识别、发现器与适配器中零应用品牌硬编码分支。

## 四阶段拆解

| 阶段 | 任务 | 核心交付 | 独立验收口径 |
| --- | --- | --- | --- |
| Stage 1 | [T-141](../TODO.md#t-141) | 无状态多操作配方（`apply`/`preload`/`remove`/`list`/`eval`/`state`）、单次 `recipe run` 内 `bind_as`/`target_alias` 目标身份连续性、`TargetSelector` 排除/嵌套帧/大小写控制与失败诊断、`AcquisitionSpec` `extra_env`/`executable_override`、`targets` 过滤参数对齐 | 单元/进度测试全绿 + `recipe-smoke.mjs` 在 Electron 45.2.1 完成零句柄全生命周期闭环 |
| Stage 2 | [T-142](../TODO.md#t-142) | `HostFamily::QtWebEngine` 一等识别与零 `--user-data-dir` 环境变量启动、macOS 多可执行 `.app` 上溯与嵌套框架发现、Windows 零 `unsafe` PE 导入/延迟导入表解析与深层扫描、JCEF/Electron Fuses 识别、通用进程回环监听端口与 BiDi/CDP 协议探活及运行中实例复用 | 合成布局与 PE 导入单测 + macOS/Windows 全量检查与 QtWebEngine/Gecko 实测 |
| Stage 3 | [T-143](../TODO.md#t-143) | Windows WebView2 COM 跨框架泛化：按 `threadId` 发现宿主 UI 窗口（覆盖 Win32/WinForms/WPF/WinUI 3）、修复超时回调 UAF、规范 `AddRef`/`Release` 与取消清理、补齐 `ICoreWebView2::get_DocumentTitle` 真实标题并放宽大堆扫描分块上限 | `test_webview2_route.py` 扩展单测 + 联想 Windows Session 1 Win32/WinForms 自有 WebView2 实机回归 |
| Stage 4 | [T-144](../TODO.md#t-144) | 同步跨引擎机制文档/代码地图/双语 README，在 macOS Apple Silicon 与联想 Windows x64 完成全工作区合同与多引擎真机回归并收口 | 双端 SHA-256 一致、全量检查与实机回归全绿、`tracking_check.py` 与 `make doc-check` 零告警 |

<a id="m9-close"></a>
## 里程碑关闭条件

1. `T-141` 至 `T-144` 均验收关闭，双端实测结果与未验边界分开如实记录。
2. `make check`、`clippy --workspace --lib --offline -- -D warnings -W unreachable_pub`、`make check-workspace`、`make test-electron`、`make test-recipe`、`make test-preparation`、`make test-frida` 及联想 Windows x64 隔离验证全绿。
3. [D-029](../DECISIONS.md#d-029) 与架构文档、代码地图、双语说明完成同步且无新增应用特判。

相关：[任务入口](../TODO.md#m-009) · [D-029](../DECISIONS.md#d-029) · [多架构宿主机制](../architecture/host-mechanisms.md) · [架构边界](../architecture/boundaries.md)。
