# M-006 · 双端配方验证记录

[验收标准](../plans/milestone-6-deterministic-recipe-replay.md#m6-close) · [T-103@v1](../TODO.md#t-103) · [T-105@v2](../TODO.md#t-105) · [原始反例](../archive/T-109.md#t-109)

2026-12-19。验证对象为 `534f22c` 的代码和测试，包含 `4f3a2e5` 的执行反馈与 `6d3cd9a` 的进程归属修订。Rust 1.93.0、Node 24.6.0。Windows 从本机提交导出独立源码快照，双端核对归档、锁文件及 CLI 配方源码摘要。未改动原安装或使用既有用户应用实例。

## 真实宿主与路线

| 运行环境 | 路线与运行记录 | 观察结果 |
| --- | --- | --- |
| macOS 26.5.1，Apple Silicon，Electron 45.2.1 副本 | CDP，`recipe-BDAhNp` | 一次启动顺序执行主窗、Trusted Types DOM、同源子帧三份绑定。拒绝歧义后仍可复用实例。另有 `electron-9zj3TL` 独立回归 |
| 联想 Windows x64，Electron 45.2.1 副本 | CDP，`recipe-nuJnkJ` | 同样通过三份绑定、实例复用、歧义与下表反例。使用文件接收配方命令输出，默认管道限制见下 |
| 联想 Windows x64，自有 WinForms 窗口，WebView2 Runtime 159.0.4402.55 | **CDP**，`winform-icYRvj`，SDK 1.0.4402.50 | 应用主动提供回环调试入口。编译配方、快速校验、重放、列表、移除和空列表通过。宿主独立观察到标记先出现再清空，移除后仍存活，随后夹具主动退出 |
| 联想 Windows x64，静态 WebView2 布局和受控后端 | `webview2`，`static-compile.log`、`static-verify.log`、`python-webview2.log` | 静态编译与校验得到 `attach-webview2`、`fast-hit`，Python 合同 4/4。未执行原定第三方样本的独立 `webview2` 路线重放 |

验收按实际接入路线区分。WebView2 Runtime 经 CDP 的通过结果只覆盖公开调试入口。[T-100](../archive/T-100.md#t-100) 的历史单步验证不计入本轮配方重放。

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
