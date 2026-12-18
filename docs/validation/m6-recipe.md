# M-006 · 双端配方验证记录

[验收标准](../plans/milestone-6-deterministic-recipe-replay.md#m6-close) · [T-103@v1](../TODO.md#t-103) · [T-105@v3](../TODO.md#t-105) · [验收样本 D-023](../DECISIONS.md#d-023) · [原始反例](../archive/T-109.md#t-109)

2026-12-19。验证对象为 `534f22c` 的代码和测试，包含 `4f3a2e5` 的执行反馈与 `6d3cd9a` 的进程归属修订。Rust 1.93.0、Node 24.6.0。Windows 从本机提交导出独立源码快照，双端核对归档、锁文件及 CLI 配方源码摘要。未改动原安装或使用既有用户应用实例。

## 原有双端证据（T-105/E-001）

| 运行环境 | 路线与运行记录 | 观察结果 |
| --- | --- | --- |
| macOS 26.5.1，Apple Silicon，Electron 45.2.1 副本 | CDP，`recipe-BDAhNp` | 一次启动顺序执行主窗、Trusted Types DOM、同源子帧三份绑定。拒绝歧义后仍可复用实例。另有 `electron-9zj3TL` 独立回归 |
| 联想 Windows x64，Electron 45.2.1 副本 | CDP，`recipe-nuJnkJ` | 同样通过三份绑定、实例复用、歧义与下表反例。使用文件接收配方命令输出，默认管道限制见下 |
| 联想 Windows x64，自有 WinForms 窗口，WebView2 Runtime 159.0.4402.55 | **CDP**，`winform-icYRvj`，SDK 1.0.4402.50 | 应用主动提供回环调试入口。编译配方、快速校验、重放、列表、移除和空列表通过。宿主独立观察到标记先出现再清空，移除后仍存活，随后夹具主动退出 |
| 联想 Windows x64，静态 WebView2 布局和受控后端 | `webview2`，`static-compile.log`、`static-verify.log`、`python-webview2.log` | 静态编译与校验得到 `attach-webview2`、`fast-hit`，Python 合同 4/4。未执行原定第三方样本的独立 `webview2` 路线重放 |

验收按实际接入路线区分。WebView2 Runtime 经 CDP 的通过结果只覆盖公开调试入口。[T-100](../archive/T-100.md#t-100) 的历史单步验证不计入本轮配方重放。

<a id="webview2-independent"></a>
## 自有宿主独立路线（T-105/E-002）

[D-023](../DECISIONS.md#d-023) 在实测前将独立路线的验收样本限定为自有 WebView2 宿主。联想 Windows x64 使用已登录用户的普通权限交互桌面、SDK 1.0.4402.50 和 Runtime 159.0.4402.55。独立运行使用 `534f22c` 的同一 CLI 二进制，未启用 CDP，未改变产品后端。

### WinForms 未通过的两次尝试

| 运行 | 到达阶段 | 结果 |
| --- | --- | --- |
| `wv-m6-20261219-013806` | 原 WinForms 测试窗口，额外的目标预检 | `Connect / Connection / NotExecuted`，退出 3，尚未执行配方 |
| `wv-m6-20261219-0141-ready` | 另建运行，窗口确认页面就绪且初始标记为空，直接重放 | `Connect / Connection / NotExecuted`，退出 3，完成 0/1 份绑定 |

两次均为连接阶段的访问异常，宿主正常退出。现有证据未定位异常根因。此前 `winform-icYRvj` 使用 CDP，不能抵消这两次失败。

### Win32 独立对照

在新的 `wv-m6-20261219-0144-win32` 运行中，测试窗口采用原生 Win32 外壳，页面通过自己的 DOM 观察器向宿主报告状态。沿用同一页面内容、静态 HTML 标记和独立后端验收条件。宿主与观察方式同时变化，不从对照结果推断 WinForms 失败原因。

检查分三层。首先，宿主拒绝带额外浏览器参数启动。对该宿主及其 WebView2 子进程检查启动参数与 TCP 监听，并核对发现报告。其次，对照配方哈希、CLI 路线和已启动的宿主 PID。最后，同时检查载荷列表和页面观察记录，确认移除后宿主存活，随后由自有窗口响应停止文件退出。

| 同一配方的运行顺序 | 宿主 PID | 校验与重放 | 页面和载荷列表 | 清理与退出 |
| --- | --- | --- | --- | --- |
| 首次 | 17568 | `fast-hit`，`webview2`，`applied` | 空 → `checked` → 空，列表 1 → 0 | 移除后仍存活，主动退出 0 |
| 重启夹具，新配置目录 | 24312 | `fast-hit`，`webview2`，`applied` | 空 → `checked` → 空，列表 1 → 0 | 移除后仍存活，主动退出 0 |

两次均从同一份 `HostRecipe` 和 `PayloadBinding` 读取，文件摘要未变。重放回执的 `route` 与 `backend` 均为 `webview2`，`spawned_new_process=false`，无会话端口。回执 PID 与宿主自报 PID 相同，单页命中。每次重放前后，宿主和 6 个 WebView2 子进程均未带远程调试参数，TCP 监听数为 0，发现报告 `active_cdp_ports=[]`，`cdp_ready=false`。结束后核对无测试宿主残留，已注销临时交互任务。

**结论**。D-023 要求的独立路线在自有 Win32 窗口上通过。WinForms 独立路线仍未通过，未将结果外推到第三方宿主。两次页面标记出现与重放输出文件落盘相隔约 30–31 秒，清空与移除输出落盘亦相隔约 30–31 秒。这里记录的是两个观察点的时间差，不能直接解释为页面执行耗时。

### 回执定位与校验

本机外部缓存 `runs/t105-ZwzjgI/v3-receipts/` 以运行 ID 分目录保存结果，联想验证目录使用 `t105-ZwzjgI/<运行 ID>/`。对照 `first/`、`second/` 的前后检查、机器回执、页面观察文件与 `observation.json`，并在两端核对 `result.json`。关键工件的 SHA-256 如下。

| 工件 | SHA-256 |
| --- | --- |
| Windows CLI | `e439358b7834a677467f2f86f28a1d6cffd494d92f4581035f338347a575e17f` |
| Win32 测试宿主 | `a4990959daaf5da4b11cba121ac91e670f4c7751ff1146885c8fc585e5acd3f1` |
| HostRecipe | `3d0f86ef2bb24bd34741191ccc509cb7d0c21640460af05285d049893764b189` |
| PayloadBinding | `2507da2c03a97766f153e32a25b5c9e802538edaae1633595863d60f533b6996` |
| Win32 两次重放汇总 | `b268bc345703174625308c2f857c775858788d318ddc98481ad97590329d10dd` |

## 双端断言

[配方入口](../../scripts/recipe-smoke.mjs) · [进程断言](../../tests/electron/recipe-lifecycle.mjs) · [指纹断言](../../tests/electron/recipe-fingerprint.mjs)

| 场景 | macOS 和 Windows 的一致结果 |
| --- | --- |
| 自动创建临时隔离配置，首份选择器无匹配 | `TargetNotFound / NotExecuted`，退出 3。命令返回时启动的子进程已退出 |
| 使用全新的夹具用户配置，首份无匹配 | 退出 3，命令返回时宿主存活。另测已有实例复用，端口一致且未重启 |
| 隔离配置第一份成功，第二份无匹配 | `TargetNotFound / Executed`，退出 4，完成 1/2，宿主仍存活。测试结束时由夹具主动退出 |
| 旧 v1 缺少附属包证据 | 默认验证发现兼容并返回 `renewed`，未改写旧文件。显式续期后原始字节可读，再次校验 `fast-hit` |
| 仅改等长清单，保持原时间与主程序摘要，入口类别变化 | `RecipeStale / NotExecuted`，退出 3。macOS 另测仅调整副本中 Framework 修改时间，触发结构复核并续期 |

[执行进度合同](../../crates/application/tests/recipe_progress.rs)覆盖同一绑定多页部分失败、注册后就绪文件失败、未知结果优先及注销失败保留原原因。[归属合同](../../crates/hosts/src/ownership.rs)覆盖保留指定配置和回收失败报告。[指纹合同](../../crates/hosts/tests/recipe_fingerprint.rs)另测业务文本编辑、增删归档和旧目录仍在时新增组件。上述故障注入采用受控替身或静态目录。

## 检查与未通过记录

- macOS 的 `make check`、`make test-frida`、`make test-windows-format`、`make test-electron`、`make test-recipe` 通过。Rust 93 项、Node 合计 26 项、Python 43 项。
- Windows 的全工作区构建、格式、Clippy（警告视为错误）、Rust 93 项、架构、文档、Node 26 项及 WebView2 合同 4 项通过。使用独立的 Rust 1.93.0 工具目录，未改系统默认工具链。
- Windows 额外运行完整 Python 集合共 43 项，2 项断言失败、5 项错误、1 项跳过。基线 `c1dbe81` 同机复跑的失败用例及原因一致，涉及 Unix 的 `os.getuid`、文件权限位和路径分隔符。保留 `before-python.log` 与 `python.log`。
- Windows 首轮 `recipe-9LeOAS`（Rust 1.96.1）和 `recipe-uCzE9o`（1.93.0）在新用户实例保留时均遇到 `spawnSync` 管道超时。观察到 CLI 已退出、宿主仍在运行，改用独立文件捕获输出的 `recipe-uJhqHl` 成功。最终运行保留文件重定向与相同的 JSON、退出码和生命周期断言。默认管道问题仍存在。
- 自有 WebView2 窗口首次在非交互会话 `winform-uNMEsk` 创建控制器失败（`0x80070578`）。同一用户的普通权限交互会话复测通过。临时任务已注销，夹具进程已退出。

仓库外证据按运行 ID 定位。本机 `INJECTRA_CACHE_DIR` 下的 `runs/t105-ZwzjgI/` 保留本轮日志与 `windows-evidence/` 副本，另见 `runs/recipe-BDAhNp/result.json`。Windows 验证目录下的 `t105-ZwzjgI/534f22c/`、`cache/runs/recipe-nuJnkJ/` 与 `t105-ZwzjgI/wv-owned/` 保存本轮源码、日志及自有窗口记录。
