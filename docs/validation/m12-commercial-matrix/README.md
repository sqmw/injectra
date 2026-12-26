# M-012 · 双端全量商业应用 7 引擎 × 5/6 实测后端与 Wave B 通用修复报告

本报告记录 [M-012](../../TODO.md#m-012)（[规划](../../plans/milestone-12-commercial-matrix-validation.md) · [D-032](../../DECISIONS.md#d-032) · [勘误](#errata)）在 macOS Apple Silicon（`arm64`）与联想 Windows x64（交互式 `Session 1`）上，针对全部 7 大主流桌面 Web-UI 引擎家族与 5/6 套实测 CLI 后端（`cdp`、`gecko-bidi`、`webview2`、`webkit`、`bootstrap`；`electron-gadget` 本批未实测，既有证据见 `T-017`/`make test-gadget`）的冻结基线实测（Wave A，`cb1bd37`）与有界 `O(1)` 通用修复配对复验（Wave B，`30a59eb..f174d24`）。**Wave A 分母与 Wave B 配对转绿严格空气隙分列，历史基线（`m8-v1`、`m10-commercial`、`m11-pre-runtime`）保持原样未改写。**

- 逐项结构化数据：[results.csv](results.csv) · 摘要元数据：[matrix.json](matrix.json) · 使用手册：[使用指南与 AI Agent 调用手册](../../usage-and-agent-guide.md) · [勘误（T-160）](#errata)

## 1. 二进制与基线检验摘要

| 阶段 | 提交 / 范围 | macOS `arm64` CLI SHA-256 | Windows `x64` CLI SHA-256 |
| --- | --- | --- | --- |
| Wave A（冻结基线） | `cb1bd37`（零源码改动） | `c8fb5e8faa756557a086dda6ccdfaba674297ac3c4502337b0c161119bb861a1` | `92be995bc38af90d34e834e6dc49d8acaf62c03283c3cf01f7504497214744a8` |
| Wave B（5 笔原子通用修复） | `30a59eb..f174d24`（双端 `git archive --format=tar.gz` SHA-256 `bd195b7187efac3b61d30f904476a0cafdd0778587e48a6694d6f408d749695a`） | `3622cff9bde916ddeada616cabf171bf6f2ebb8ca2b9f971c34d7a1d9050d035` | `b1ff87acda8413d09cc04f44b5fa03d85174b8310eb94fc107ba65fffc9ba933` |

- 架构不变量复核（双端 `make check` / `node scripts/check-workspace.mjs` `injectra-contracts-L8hJ0C` + `clippy --workspace --lib -W unreachable_pub`）：`19 crate`、`injectra-core` 0 依赖、[D-004](../../DECISIONS.md#d-004) / [D-006](../../DECISIONS.md#d-006) 隔离、[D-010](../../DECISIONS.md#d-010) `10/32`、`crates/preparation/tools` `3/3`、产品代码与测试零应用品牌字词、`0` Clippy 告警。

## 2. 跨 7 大主流引擎家族 × 双端覆盖全景（Wave A 冻结分母 + 边界分型）

| 引擎家族 | CLI 后端 / 通道 | macOS `arm64` 实测样本（Wave A `cb1bd37`） | Windows `x64` 实测样本（Wave A `cb1bd37`） | 关键实证与显式边界 |
| --- | --- | --- | --- | --- |
| **Electron** | `prepare` + `bootstrap`、`cdp`、`windows-v8` | `draw.io`、`Logseq`、`Folo`（Triple Fuse）、`Super Productivity`、`Obsidian`、`Anytype` 全通；`VSCodium` 隔离冷启即退；`Figma`/`抖音` 暴露 macOS ASAR 缺陷（Wave B 修复） | `draw.io`、`Folo`、`Logseq`（`url_prefix`）、`Super Productivity`、**`Claude`**（4-Control `c2_cdp_blocked=true` 独占解锁）、**`Devin`** & **`VS Code`**（Trusted Types `PolicyBlocked(4)` 零残留对比 `dom`+`shadow`+`adopted-stylesheet`）、`CocosDashboard`（RT 通、PRE 关窗）、`QQ`（`windows-v8` 4 窗口全通但未排序，Wave B 修复） | `Folo` 的 `inspect-disabled` Fuse 仅禁 Node `--inspect` 而不禁 CDP；`Claude`（Win）与 `抖音`（Mac Wave B）构成真实 4-Control `pre-runtime-exclusive-unlock` 证据；`Youku`（`pe-x86`）预检超时、`CocosCreator` `.jsc` 返回退出码 `3` 且 0 残留 |
| **CustomChromium** | `cdp` + 零改包 `dev` | `Doubao`（嵌套 Helper `.app`）、`Quark`、`Brave Browser`（含重载 `rebound_ok=true`）全通 | `Chrome`（自有页 RT+`dev` 全通；识别出同目录 `new_chrome.exe` 隐患并在 Wave B 加固） | 零改包 L1 `fast-hit` + 交互 `A0->A1` + 实时 `dev` 均全通 |
| **CEF / JCEF** | `cdp` + 静态 `launch-plan` | `ONLYOFFICE 10.0.0`（保留 `HOME` + `-ApplePersistenceIgnoreState YES` 全通）；`PyCharm` 静态 JCEF `jcef_jvm_debug_property` + `launch-plan`；`Brackets` 命中 2020 旧版 Chromium<55 `async function` 语法边界 | `ONLYOFFICE 10.0.0`（便携版全通，暴露选 `editors.exe`）；`WeCom`（`pe-x86` CEF 静态边界） | CEF 现代版本标准 CDP 零改包直通；旧版 ES5 宿主与仅原生登录壳属真边界 |
| **QtWebEngine** | `cdp`（环境变量激活） | `GoldenDict-ng 26.11.3`（Qt 6.12 全 JS + `rebound_ok=true`）；`Sigil 2.8.7`（XHTML 挂载/样式/Shadow 通，宿主默认禁 JS `A0->A0`）；`Anki`（首启原生语言选择框阻断视图初始化） | `GoldenDict-ng 26.11.3`（全通，暴露 `inspect-app` 误选 `vc_redist.x64.exe`，Wave B 修复） | 无需 `--user-data-dir` argv；Wave B 在 `session launch` 自动注入隔离环境变量 |
| **NW.js** | `cdp` + 零改包 `dev` | `TiddlyDesktop v0.0.22`（NW.js 145.0，2 目标 + L1 `fast-hit` + `A0->A1` + `dev` 全通） | `TiddlyDesktop v0.0.22`（全通，暴露 `inspect-app` 误选 `nwjc.exe`，Wave B 修复） | 零改包 `cdp` + `RuntimeDevTransport` 全通，继续按 [D-031](../../DECISIONS.md#d-031) 不增 NW.js 改包器 |
| **System WebView** | Windows `--backend webview2` / macOS `--backend webkit` | `Tiny RDM 1.2.7`（Go/Wails ad-hoc 签名，Wave A 暴露无 `<?xml?>` plist 解析失败，**Wave B 实机全通**）；5 款公证发行版（`pot`、`Hoppscotch`、`Readest`、`Easydict`、`TickTick`）全部命中 `hardened_runtime_blocks_dyld` OS 安全墙 | **5/5 商业宿主横跨 3 大框架免 CDP 全通**：`Pot`、`Hoppscotch`、`Readest`（Tauri）、`Tiny RDM`（Go/Wails）、`DevToys 2.0`（自包含 `.NET 8 coreclr.dll` Blazor Hybrid/WPF） | 见下方第 3 节 5/5 WebView2 实证表与 D-030 `HOLD` 遥测 |
| **Gecko** | `--backend gecko-bidi` | `Zen 1.27.1b`、`Firefox 160.0`（三元组重载证明 `canaryCleared & timeOriginAdvanced & target-rebound` + 严格 `style-src 'none'` + `guest-view` 快速拒绝 + `SIGINT` 释放会话槽）；`Thunderbird`/`Zotero` 静态对照 | `Zen Browser`（含 `rebound_ok=true`）、`LibreWolf`（均通过 `guest-view` 快速拒绝、严格 CSP 与 `dev`；仅独立 `taskkill /F` 强杀导致未走 `Drop` 释放槽位）；`Thunderbird`/`Zotero` 静态对照 | 单实例限 1 条活动 BiDi 会话槽，正常 `SIGINT` 经 `Drop` 自动发送 `session.end` 释放 |

## 3. Windows WebView2 跨三框架免 CDP 实证与 D-030 门控遥测

5 款 Windows 商业 WebView2 宿主全部在**零调试参数、零重启**条件下通过 `--backend webview2`，并经原生编译的 `frida_shim.exe` 统计附着次数（6 秒空闲增量 `idle_delta` 与编辑保存后增量 `edit_delta`）：

| 应用 | 框架 | 视图数 | `--context sub-frame` 0 附着快速拒绝 | 交互 `A0->A1` | `dev` 附着证明（`n_v1 / 6s 空闲 / 编辑后`） | `dom_iframe_count` / `visible_cross_origin_gt100` |
| --- | --- | ---: | :---: | :---: | --- | :---: |
| `Pot` | Tauri | 3 | 是 | `A0->A1` | `10 / 10 (idle=0) / 11 (edit=+1)` | `0 / 0` |
| `Hoppscotch` | Tauri | 1 | 是 | `A0->A1` | `10 / 10 (idle=0) / 11 (edit=+1)` | `0 / 0` |
| `Readest` | Tauri | 1 | 是 | `A0->A1` | `10 / 10 (idle=0) / 11 (edit=+1)` | `0 / 0` |
| `Tiny RDM` | Go / Wails | 1 | 是 | `A0->A1` | `10 / 10 (idle=0) / 11 (edit=+1)` | `0 / 0` |
| `DevToys 2.0` | `.NET 8` Blazor Hybrid / WPF | 1 | 是 | `A0->A1` | `10 / 10 (idle=0) / 11 (edit=+1)` | `0 / 0` |

- **D-030 遥测门控裁决**：全批 45 行 Wave A 实测（43 独立槽位 + 2 负向对照汇总行 `M22`/`W22`）记录 **0 例** SPA 水合竞态失败；上述 5/5 商业 WebView2 宿主全部测得 `dom_iframe_count = 0` 且 `visible_cross_origin_gt100 = 0`。按 [D-030](../../DECISIONS.md#d-030) 与 [D-032](../../DECISIONS.md#d-032)，`PayloadBinding.ready_when` 与 WebView2 `P-002` 继续保持 **`HOLD`**。

## 4. Wave B 五笔原子 `O(1)` 通用修复与 14 组配对转绿对照（`cb1bd37` → `f174d24`）

| 配对槽位 | 平台与目标 | Wave A（`cb1bd37`）现象 | 修复提交（通用机制） | Wave B（`f174d24`）实测结果 |
| --- | --- | --- | --- | --- |
| `WB-M01` | macOS `Doubao Browser.app`（Finder Alias） | 普通文件穿透识别为 `electron`（P0） | `30a59eb` | **`PASS_FAIL_CLOSED_INVALID_INPUT`**（退出码 `3`，`InvalidInput`） |
| `WB-M02` | macOS `Tiny RDM.app`（Wails WKWebView） | 无 `<?xml?>` `Info.plist` 致 `session launch` 退出 `3` | `4c0101a` | **`PASS_RT_WEBKIT_ADHOC`**（`session launch/verify`、`sub-frame` 0 附着、`A0->A1`、`dev` 6s `idle_delta=0` + `edit_delta=1` 全通） |
| `WB-M03` | macOS `Figma.app`（4-Control PRE） | `asar::rebuild` 拒 `.codesign` 负尺寸（570ms 失败） | `a94a5f7` | **`prepare` 4,797 ms 成功**；运行期命中 Figma 专有签名自检墙（不打应用特判） |
| `WB-M04` | macOS `抖音.app`（4-Control PRE） | `asar::rebuild` 在缺失 `x64` unpacked 记录报 `os error 2` | `a94a5f7` | **`prepare` 13,628 ms 成功**，`dev` v1/v2/v3 + `--backend bootstrap` 全通（证实 `c2_cdp_blocked=true` 下独占解锁）；`recipe` 在闪屏切窗前完成 `2/3`（`Executed` 退出码 `4`） |
| `WB-M05` / `WB-M06` | macOS `draw.io.app` / `Logseq.app` | `will-navigate preventDefault()` 触发 `did-start-navigation` 将活页误置失活 | `f174d24` + `a94a5f7` | **`PASS_PRE_AND_RT`**（取消重载后活页存活；`draw.io` `prepare_ms` 6,938→5,331 ms `-23%`） |
| `WB-M07` | macOS `Folo.app`（锚点） | `PASS_PRE_AND_RT` | 全量回归 | **`PASS_PRE_AND_RT`**（0 回归） |
| `WB-M08` | macOS `GoldenDict-ng.app` | 缺少隔离 `session launch` 环境变量重定向 | `30a59eb` | **`PASS_QT_ISOLATED_LAUNCH`**（2.8s 建隔离目录并返 `targets_count=1`） |
| `WB-W01` | Windows `GoldenDict-ng` | 误选 `vc_redist.x64.exe` | `a7bb1e4` | **`PASS_FIXED_EXE_AND_RT`**（零覆盖原生选 `goldendict.exe`） |
| `WB-W02` / `WB-W02r` | Windows `TiddlyDesktop` | 误选 `nwjc.exe` | `a7bb1e4` | 零覆盖原生选 `nw.exe`；批内首轮冷启 `apply` 遇瞬时 `os error 10060`，单次复核 `WB-W02r` 13.4s 全绿 **`PASS_FIXED_EXE_AND_RT`** |
| `WB-W03` | Windows `Chrome` | 同目录 `new_chrome.exe` 存在抢选隐患 | `a7bb1e4` | **`PASS_FIXED_EXE_AND_RT`**（零覆盖原生选 `chrome.exe`） |
| `WB-W04` | Windows `Tiny RDM`（Go/Wails WebView2） | `inspect-app` 退出 `3`（漏识 UTF-8 静态链接 WebView2） | `a7bb1e4` | **`PASS_FIXED_INSPECT_AND_WV2`**（`inspect-app` `rc=0` + `recipe compile` + 免 CDP 实时注入 + 6s `idle=0` 全通） |
| `WB-W05` | Windows `QQ`（`windows-v8` 4 窗口） | `SessionStore::targets()` 未排序导致 `deterministic_public_id=false` | `f174d24` | **`PASS_RT_V8_BOOTSTRAP_SHELL`**（4 目标确定性排序 + 全套 `bootstrap` CLI & `dev` 全绿） |
| `WB-W06` | Windows `drawio`（锚点） | `PASS_PRE_AND_RT` | 全量回归 | **`PASS_PRE_AND_RT`**（`prepare=5,110 ms`，0 回归） |

## 5. 双端临时便携样本卸载与 `Post − Pre` 零残留对账

- **macOS `arm64`**：卸载前核对 `m012-temp-apps` 下运行进程 `0`，彻底删除 `~/.cache/injectra/m012-temp-apps/`、清理本次新增的 25 个测试 plist（`com.tiddlywiki.plist`、`com.tinycraft.tinyrdm.plist` 及 23 个 `org.injectra.development.*.plist`）与 10 个 `/tmp/m012-*` 目录；复核 `/Applications`（`126/126`）、`~/Applications`（`20/20`）、`~/Applications/Injectra QA`（`42/42`）及全部 3 份凭据金丝雀文件均 100% 未改动。
- **联想 Windows `x64`**：注销全部 8 条定时任务（`InjectraM012_W0..W5`、`WB`、`WB2`，剩余 `0`）、核对临时进程 `0`，通过长路径 `\\?\` 彻底删除 `%LOCALAPPDATA%\Injectra\m012-temp-apps`、`D:\exe\injectra-validation-20261112\m012-win` 及临时 `injectra-contracts-*` 目录，清理本次新增的 2 项临时注册表键（`HKCU:\Software\nwjs`、`HKCU:\Software\ONLYOFFICE`）；`Post − Pre` 复核 `%APPDATA%`/`%LOCALAPPDATA%`/`HKCU:\Software` 无任何剩余差异，`D:\exe` 既有应用 `50/50`（`+0/-0`）100% 未改动。

<a id="errata"></a>
## 6. 勘误（2026-12-26 · [T-160](../../archive/T-160.md#t-160)）

在不改写 `results.csv` 原始实测记录与任何已提交终态 `tracking-*` JSON 块的前提下，对 `5547ff1` 归档中的三处文字/摘要笔误作公开勘误（已由 [tests/validation/m12-matrix.test.mjs](../../../tests/validation/m12-matrix.test.mjs) 固化离线机检）：

1. **后端覆盖数**：原摘要写为“6 套后端”且 `matrix.json` 列入 `electron-gadget`；实际 `results.csv` 活测为 **5/6 后端**（`cdp`、`gecko-bidi`、`webview2`、`webkit`、`bootstrap`），`electron-gadget` 本批为 `0` 行（既有实证见 `T-017`/`make test-gadget`）。
2. **Wave B `git_archive_sha256`**：原 `5547ff1` 因拼接 `windows_cli_sha256` 尾段出现 66 位非法十六进制串 `bd195b7187efac3b61d30f9044b5fa03d85174b8310eb94fc107ba65fffc9ba933`；经 `git archive --format=tar.gz f174d24 | shasum -a 256` 独立复算并核对原始会话日志，真 64 位摘要为 `bd195b7187efac3b61d30f904476a0cafdd0778587e48a6694d6f408d749695a`（原 `windows_cli_sha256` `b1ff87acda8413d09cc04f44b5fa03d85174b8310eb94fc107ba65fffc9ba933` 本身准确无误）。
3. **Wave A 行数**：原正文写作 `44` 组，实际 `results.csv` 含 **45 行 Wave A**（macOS 23 行含 `M13b Brackets` + Windows 22 行，合计 43 独立槽位 + 2 负向对照汇总行 `M22`/`W22`）及 **14 行 Wave B**（共 59 数据行）。已提交终态 `M-012`/`T-157`/`D-032` JSON 块按不可变历史规则保留原文，并以此勘误为准。
