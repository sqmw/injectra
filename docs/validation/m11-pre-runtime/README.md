# M-011 · pre-runtime 通用化与跨引擎 DevTransport 双端实测报告

本报告记录 [M-011](../../TODO.md#m-011)（[规划](../../plans/milestone-11-pre-runtime-generalization.md) · [D-031](../../DECISIONS.md#d-031)）在 macOS Apple Silicon（`arm64`）与联想 Windows x64（`DESKTOP-F4B6E6C`）上的 Anchor 0 基线对比、分阶段回归、跨引擎零改包 `dev` 实测、商业应用隔离验证与零残留核对。历史基线（`m8-v1`、`m10-commercial`、`T-001..T-152`）均保持原样未改写。

## 代码基线与产物校验

| 节点 | 提交 | 范围 |
| --- | --- | --- |
| Anchor 0 基线 | `26397c3` | M-011 执行前 `origin/main` 实测对照 |
| Stage 0（[T-153](../../archive/T-153.md#t-153)） | `9f730df` | `dev` 哈希修复、`Host`/`Origin` 中间件守卫、4 项契约对齐、NTFS `ReadOnly`（Bug #8）、Windows `esm_asar` 5/5 补齐、`preparation/tools <= 3` 机检 |
| Stage 1（[T-154](../../archive/T-154.md#t-154)） | `e610e21` | 纯 Rust 4 阶段 `preparation` 管线、宿主无关 `packaging/{macos,windows}` 与 `platform.py`、惰性 `node_ops.mjs`、数据驱动 `LaunchSpec`、BMH Fuse v2 + `sha2` 优化 |
| Stage 2（[T-155](../../archive/T-155.md#t-155)） | `b6fa8b9` | 独立线程 `BootstrapHost`、确定性 `public_id`、`401`/`503` 快速唤醒、`bootstrap.cjs` 重入/断连硬化、`with_ctrl_c_flag` 修复、`--backend bootstrap`、`recipe run --artifact`、`dev --reapply-on-reload` |
| Stage 3（[T-156](../../archive/T-156.md#t-156)） | `7c9aa8a` + `af68252` | `DevTransport` 跨引擎零改包 `dev` 解耦 + Windows `nested_asar` 路径对称 `canonicalize` 修复 |

- 联想 Windows x64 终验同步归档（`git archive` 自 `af68252`）双端 SHA-256 严格一致：`40f099bf96d746416c9374e375f825f656b6eb4a6816c83a3eb11ff29ea569e7`。

## Anchor 0 vs M-011 商业样本配对实测对比

全部商业样本均在仓库外独立隔离目录执行（`--data-mode isolated`），执行前核对无用户同名进程，执行后逐项核验原包未修改且零残留。

| 平台与样本 | 架构特征 | Anchor 0（`26397c3`） | M-011（`af68252`） | 变化 / 结论 |
| --- | --- | --- | --- | --- |
| macOS `/Applications/draw.io.app`（`32.8.8`） | Electron `asar + esm`（`src/main/electron.js`） | `inspect=324 ms`、`prepare=13,762 ms`、`dev_first=1,794 ms`、`dev_edit=404 ms` | `inspect=319 ms`、**`prepare=5,816 ms`**、`dev_first=2,159 ms`、`dev_edit=507 ms`、无状态 `--backend bootstrap` `targets` `17 ms / 116 ms`、`recipe run --artifact` eval=`drawio-m11-v2` | `prepare_ms` 下降 **57.7%**（**2.37×** 提速）；全链路通过；`MAC_ZERO_LEFTOVERS` |
| Windows `D:\exe\drawio`（`32.6.10.0`） | Electron `asar + esm`、NTFS `ReadOnly, Archive` | **FAIL**（`os error 5` 拒绝访问，Bug #8 暴露） | `inspect=321 ms`、**`prepare=4,084 ms`**（Stage 0 `5,658 ms` 再降 `27.8%`）、`dev_first=2,504 ms`、`dev_edit=433 ms`、无状态 `--backend bootstrap` `targets` `69 ms / 153 ms`、`pending.json` 围栏与 `recipe run --artifact` eval=`win-drawio-v2` 全通 | 根治 NTFS `ReadOnly` 阻断；全链路通过；`WIN_ZERO_LEFTOVERS` |
| Windows `D:\exe\Folo`（`app-1.17.0`） | Electron 多版本子目录 `asar + esm`（`dist/main/index.js`） | `inspect=5,071 ms`、`prepare=12,677 ms`、`dev_first=2,932 ms`、`dev_edit=431 ms` | `inspect=446 ms`、**`prepare=3,650 ms`**、`dev_first=2,726 ms`、`dev_edit=431 ms` | `prepare_ms` 下降 **71.2%**（**3.47×** 提速）；`WIN_FOLO_PASSED`；`WIN_ZERO_LEFTOVERS` |

## 跨引擎与全工作区验收矩阵

### macOS Apple Silicon（`arm64`，Rust `1.93.0` / Node `24.6.0`）

| 验证项 | 范围与关键断言 | 结果 |
| --- | --- | --- |
| `clippy --workspace --lib --offline -- -D warnings -W unreachable_pub` | 全 19 crate 静态检查 | 0 告警通过 |
| `make check` | `check-docs`、`check-architecture`（19 crate、D-010 `10/32`、`preparation/tools` `3/3`）、`strategies.test.mjs`、`fmt`、`clippy --all-targets`、全 Rust 单测/合同测试、`runtime.test.mjs`（15/15）、`evaluation.test.cjs`（3/3）、`host-contract.test.mjs`（8/8）、`parsed-html.test.mjs`（3/3） | 全绿 |
| `make test-windows-format` | `pe-integrity`、`append-asar`、`copy-tree`（含只读文件清理单测）、`cef-init` | 全绿 |
| `make test-preparation` | 5/5 Electron 布局（`directory`/`asar`/`nested_asar`/`esm`/`esm_asar`）+ `.jsc` 拒绝 + Stage 2 永久回归（`--backend bootstrap` 连发 `targets` 确定性 `public_id`、`apply`/`list`/`eval`/`remove`、`preload` 退出码 `3`、`pending.json` 读写围栏、`recipe run --artifact`、`dev --reapply-on-reload`） | 5/5 + 回归全绿 |
| `make test-electron` | Electron `45.2.1`（`Chrome/156.0.8078.75`）21/21 检查，含新增零改包运行态 CDP `dev --port`（首次挂载 → `css_mode`/`mount_mode` 切换自动更新至 `ShadowRoot` + `adoptedStyleSheets` → `location.reload()` 触发 `target-rebound` 并自动重应用 → `SIGINT` 退出码 `0`） | 21/21 全绿 |
| `make test-recipe` | Electron `45.2.1` 无状态配方全套生命周期与指纹测试 | 全绿 |
| Firefox `160.0` `gecko-bidi` 零改包 `dev` | `dev --backend gecko-bidi --port <port> --reapply-on-reload`：首次挂载（`gecko-v1`，`rgb(22, 163, 74)`）→ 编辑切换 `shadow` + `adopted-stylesheet`（`gecko-v2-shadow`）→ 页面 `location.reload()` 触发 `target-rebound` 并自动重应用（`v3-rebound`）→ `SIGINT` 退出码 `0` 且释放唯一 BiDi 会话槽（后续 `list` 立即返回受管包） | `GECKO_RUNTIME_DEV_PASSED` |
| 商业 `/Applications/draw.io.app` | `inspect-app` → `prepare`（`5,816 ms`）→ `dev` → `SIGINT` → `--backend bootstrap` (`targets`×2/`apply`/`list`/`eval`/`remove`/`preload` 退出码 3) → `recipe run --artifact` | `MAC_COMMERCIAL_DRAWIO_PASSED`、`MAC_ZERO_LEFTOVERS` |

### 联想 Windows x64（`DESKTOP-F4B6E6C`，`af68252`，Rust `1.93.0` / Node `24.6.0`）

| 验证项 | 范围与关键断言 | 结果 |
| --- | --- | --- |
| `cargo clippy --workspace --lib --locked -- -D warnings -W unreachable_pub` | Windows MSVC 19 crate 静态检查 | 0 告警通过 |
| `node scripts/check-workspace.mjs` | 干净临时工作区、3 负对照、10 组 Node 测试、Python 合同、Rust 全量测试、`check-architecture`（19 crate、D-010 `10/32`、`3/3` prep tools）、`check-docs` | `Workspace contracts passed: win32 x64` |
| `node scripts/windows-formal-smoke.mjs` | 合成应用诊断、`session attach-v8`、全部 5/5 Electron 布局（`directory`/`asar`/`nested_asar`/`esm`/`esm_asar` + PE `INTEGRITY` 更新 + 包内 Junction 重建）与 `.jsc` 拒绝 | 5/5 全绿 |
| 商业 `D:\exe\drawio` | `prepare`（`4,084 ms`）→ `dev` → 无状态 `--backend bootstrap` (`targets`×2/`apply`/`list`/`eval`/`remove`/`preload` 退出码 3) → `pending.json` 围栏 → `recipe run --artifact` | `WIN_DRAWIO_PASSED` |
| 商业 `D:\exe\Folo` | 多版本 `app-1.17.0` `prepare`（`3,650 ms`，`-71.2%`）→ `dev` 首次挂载与增量更新 | `WIN_FOLO_PASSED` |
| 自有 Windows Electron 零改包 CDP `dev` | `dev --port <port> --reapply-on-reload`：首次挂载 → `css_mode`/`mount_mode` 切换（`ShadowRoot`）→ `location.reload()` 触发 `target-rebound` 自动重应用 | `WIN_RUNTIME_CDP_DEV_PASSED`、`WIN_ZERO_LEFTOVERS` |

## 实机排查发现与根因修复摘要

1. **Bug #8（Windows NTFS `ReadOnly` 阻断 `prepare`）**：商业 `draw.io` 安装文件携带 `ReadOnly` 属性，复制到派生目录后触发 `os error 5`；已在 `copy_tree.mjs`、`pe_integrity.mjs` 与 `workspace::ensure_writable` 统一清写只读位并补充单测。
2. **`output::with_ctrl_c_flag` 静默悬挂**：旧实现通过 `new_current_thread().spawn()` 注册信号但从未驱动轮询，导致 `dev` 收到 `SIGINT` 无法退出；已改为独立 `injectra-ctrl-c` 线程同步安装信号处理后再释放调用方，两端 `SIGINT` 均稳定返回退出码 `0`。
3. **Windows `nested_asar` `\\?\` 规范化不对称**：`fs::canonicalize(base)` 在 Windows 返回 `\\?\D:\...`，而 Node `entry.archive` 为 `D:\...`，导致 `strip_prefix` 误报 `Nested archive escapes package`；在 `af68252` 抽取 `read_nested_archive_entry` 双侧对称 `canonicalize` 后 Windows 5/5 形式验收全绿。
4. **macOS `macos.rs` Windows 编译告警**：`fs::read_link` 变量在非 Unix 目标触发未使用警告；已收归 `#[cfg(unix)]` 块内使双端 `clippy -D warnings` 零告警。

## 明确未涵盖与保持门控边界

- **非目标路线**：未新增 NW.js 磁盘改包准备器、浏览器侧 `page-bootstrap.js` 反连或离线 `static-embed`；跨引擎 `dev` 统一走零改包 `RuntimeDevTransport`。
- **单会话协议约束**：Firefox/Gecko WebDriver BiDi 每实例仅允许 1 条活动会话；`dev --backend gecko-bidi` 运行期间持有该会话，不可并发运行另一条 `gecko-bidi` CLI 命令，收到 `SIGINT` 退出后立即经 `Drop` 释放会话槽。
- **D-030 门控保持 `HOLD`**：`PayloadBinding.ready_when` 与 WebView2 隔离探针 `P-002` 继续留待明确遥测触发；Frida 后端（`webview2` / `electron-gadget` / `webkit`）上的 `RuntimeDevTransport` 按设计在空闲轮询周期跳过重复附着，仅在首次发现与文件变更时执行。
