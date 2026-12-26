# 可选 Frida 页面后端

当前实现Electron Gadget与[WKWebView](webkit-backend.md)并列主页面后端；整体进展见[T-017](TODO.md#t-017)。正式产品不加载 references；历史桥接源码只用于来源核对。

## 依赖与入口

源码仓中运行 `node scripts/setup-frida.mjs`（macOS/Unix 亦可用 `make setup-frida`），经 `uv sync --frozen` 准备仓库外锁定 Python 3.13 / Frida 17.25.2（macOS 同步安装 WKWebView 所需的 `frida-objc-bridge`，Windows 自动跳过 npm 步骤）。独立安装二进制（未克隆源码仓）时，可自行准备 Python 3.13 + `frida==17.25.2` 虚拟环境并将 `INJECTRA_FRIDA_PYTHON` 指向其解释器。CDP 无需该环境；默认缓存根在 Unix 为 `${XDG_CACHE_HOME:-$HOME/.cache}/injectra`，在 Windows 为 `%LOCALAPPDATA%\injectra`，`INJECTRA_CACHE_DIR` 可整体覆盖。Rust 可执行文件内嵌 Python/agent 源码，按内容标识展开到外部缓存，不依赖编译机器源路径。

现有已加载Gadget的受控实例：通过正式CLI执行 `injectra session register --state STATE_JSON --output SESSION_JSON --route electron-gadget`（旧包装 `scripts/frida-session.py` 已随 T-139 退役）。必须显式选择历史state；不自动追随latest或猜测进程。注册只核对身份，不启动/恢复/结束应用。`injectra session verify --session SESSION_JSON [--route ROUTE]`可复核已注册会话的设备/进程/代理身份并保持token不外泄。会话文件含凭据，0600保存，不提交、不输出正文。

CLI使用：
- injectra targets --backend electron-gadget --session SESSION_JSON
- injectra apply --backend electron-gadget --session SESSION_JSON --target TARGET_ID --bundle MANIFEST
- injectra list --backend electron-gadget --session SESSION_JSON --target TARGET_ID
- injectra eval --backend electron-gadget --session SESSION_JSON --target TARGET_ID --expression 'document.title'
- injectra remove --backend electron-gadget --session SESSION_JSON --target TARGET_ID --id BUNDLE_ID

默认仍为CDP；原 --port 方式及JSON字段不变。后端选择显式，不在失败时自动换路线。

新实例启动可使用正式CLI子命令：`injectra session launch --app APP --route electron-gadget [--gadget LIBRARY] [--arg ARG...]`（`scripts/frida-launch.py`作为兼容脚本包装继续保留，均复用嵌入式 `session_ops.py` 与可选Python/Frida环境）。未指定 `--gadget` 时按 `INJECTRA_TEST_GADGET` 或缓存 `frida/gadget/FridaGadget.dylib` 解析。只有用户授权启动目标后使用；已存在同可执行文件实例时拒绝，不退出旧进程。Gadget来源为官方17.25.2 macos-universal，安装准备见make setup-gadget。启动创建独立home/profile，验证实际PID和可执行路径，并在恢复前清除DYLD对子进程的继承。不能把独立profile等同于账号、钥匙串或全部系统副作用隔离。

## 支持边界与身份

当前实测覆盖抖音8.7.0的Electron36.4.0-rs及独立Electron36.4.0。Electron45.2.1缺少HandleScope导出，明确Unsupported/NotExecuted，不宣称全Electron支持。

T-019将控制端与目标分开：会话v2分别保存device/process/connection/routes，新注册输出v2，旧v1按历史Mac本机会话只读兼容，不写回原文件。每次由Mac目标provider核对设备boot实例、进程世代、路径与架构，并用目标agent回执交叉确认。页面ID绑定设备/进程/路由作用域，再包含webContents身份、URL及主frame指纹。升级后旧未限定页面ID需重新运行targets，不提供不安全回退。执行前再次核对。只覆盖主页面，不承诺同URL同frame内的文档世代锁定或导航期间执行原子性。

返回值等待Promise并转JSON；脚本异常为Executed，超时/断线为Unknown且不重放，缺目标/ABI不支持为NotExecuted。消息按随机请求ID关联，读取Node日志只从本请求起点开始。

## 生命周期与证据

每次命令的Python助手负责连接和原生回调清理，取得uv_close回执后才卸载agent。初始化期间同样pin，关闭请求可取消尚未进入主线程的初始化。CLI异常退出不主动杀助手；助手继续有界收尾。

SDK操作15秒/清理5秒可取消截止，25秒助手截止后CLI报告Unknown并保留外部请求/诊断位置，不强杀可能持有原生回调的进程。若目标主线程永久阻塞或Python助手本身崩溃，不能保证无残留；此类状态必须检查，禁止把它报告为清理成功。正常重复连接、超时后再连接由实机测试覆盖；独立fixture已验证终止Rust CLI后助手仍完成请求与清理。

<a id="request-lifecycle"></a>
### 请求工作目录

[控制端](../crates/frida/src/controller.rs)在外部缓存 `frida/requests/` 为每次调用新建专属目录（Unix 权限 0700）。请求与响应可能包含载荷或结果，不入 Git。清理范围只包括本版本创建、格式可识别的请求目录和已知文件，不触碰会话、应用配置或既有旧格式目录。

[请求启动器](../crates/frida/helper/request_runner.py)使用已有 Python 环境启动单次工作进程，只传递本次请求的标准流。Windows 调用方的输出管道不应被工作进程的后代持有。启动器等待工作进程退出后才写入完成标记。超时仍由控制端报告，不据此强制终止工作进程。见[独立管道合同](../tests/frida/test_request_runner.py)。

| 结果 | [目录处置](../crates/frida/src/requests.rs) |
| --- | --- |
| 已确认正常退出，结果已读取 | 成功和可判定的结构化业务错误立即清理。清理失败单独报错，保留原结果、错误类型、阶段和确定性 |
| 超时、未知、异常退出、协议或文件错误 | 需要诊断的请求标记为留存。只有确认工作进程已退出或从未启动，且控制端已放弃读取后，才允许修剪 |
| 缺少任一完成证明、目录类型变化、含未知文件或链接 | 不按时间或数量删除。启动器被中断时可能保留未决目录，不能推断它已结束 |

在创建新请求和登记需留存的请求时检查已完成的现场，按两个标记中较晚的时间保留最近 32 个。迟到退出由下一次检查处理。上限不包含活跃、归属未明和清理失败的目录。超时不会自动重放，控制端不会为回收目录强制结束助手。若目录仍在使用或无法安全清理，实际目录总数可以超过 32。

实测与负对照见 [T-107 管道计时与留存验证](validation/m7-webview2-latency.md)。

## 检查

- make check：默认Rust/Web及WK宿主合同回归，不接入用户应用。
- make test-frida：可选Python会话校验测试，不接入应用。
- make setup-gadget-tests：独立Electron36.4.0测试依赖，锁文件在tests/gadget。
- make test-gadget：创建和退出自己的Electron实例，INJECTRA_TEST_GADGET指定已校验库文件。
- 显式真实页面测试：设置INJECTRA_TEST_SESSION和INJECTRA_TEST_TARGET后运行cargo test -p injectra-electron-gadget --test live -- --ignored。会短暂添加并移除测试自身DOM，不点击应用业务控件。

当前结果及阶段退出条件见[Mac交付](macos-delivery.md)、[执行证据](STEPS.md#t-017)。

内部扩展接口与当前支持范围见[控制端/设备边界](architecture/device-boundaries.md)：目前只注册Mac本机target provider及认证回环Gadget TCP connector，其他设备与连接器明确Unsupported。Rust平台检查仅表示本地Python控制端当前认证的平台，不代表手机端实现。

诊断输出写入本次请求目录的 `diagnostic.log`，随请求处置。已留存的错误在详情中附带诊断路径。
