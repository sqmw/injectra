# Windows 多引擎对照验证

[T-032](TODO.md#t-032)，Mac基线8c041ce；目标CHINAMI Windows11 x64。用户确认对齐Mac当前交付层级，补Windows WebKit与WebView2，并验证等价Hook。

正式路线为CDP及Electron Gadget；Firefox/Thunderbird/WebKit独立宿主及Hook保持验证工具层级。WKWebView/AppKit/Objective-C专有接口在Windows单列不适用。Mac仅Apple Silicon，不扩大到Intel。

安装/缓存/构建/运行证据使用INJECTRA_CACHE_DIR，Windows默认LOCALAPPDATA下injectra；Windows只使用固定提交构建快照，源码维护在Mac。测试通过当前用户的单次交互桌面任务运行，仅清理自有进程与该任务；无常驻测试服务。

计划顺序和当前证据以[步骤](STEPS.md#t-032)为准。正式crates依赖方向、唯一Web runtime和manifest保持；新增Windows内部适配策略如实登记，不建设插件加载器。

## Windows入口与环境

PowerShell入口为scripts/windows.ps1，Action取setup/check/build/verify，Suite取all/chromium/webkit/gecko/hooks。setup准备项目锁定依赖，系统级MSVC/SDK安装属于用户已单独确认的环境准备；check不启动应用，verify在同用户交互桌面执行。当前各套件按步骤逐项实现，缺失套件明确失败，不报告空成功。

已准备官方Node24.6.0便携目录和uv0.10.0；MSVC Build Tools17.14.45、Windows SDK10.0.26100已安装完成且无需重启。Rust1.93.0安装至专用CARGO_HOME/RUSTUP_HOME，不改全局PATH。首次一体化下载/执行命令被自动审核拦截；分离官方下载与有效Microsoft签名核验后，已授权的安装命令正常执行，未绕过主机保护。

## 2026-11-11 环境阻塞与已验范围
固定提交13f73f0已传输并核对SHA256，Windows锁定Node/Electron/Frida依赖准备完成。
Windows共享Web、Gecko HTML、WK宿主契约16项单测、文档/架构检查和Rust格式检查通过；这些不构成真实引擎证据。

首次原生Cargo build在proc-macro2的build-script-build.exe执行处失败，OS错误4551。
CodeIntegrity 3077/3033与实际文件对应；CiTool识别策略0283ac0f-fff1-49ae-ada1-8a933130cad6为已强制执行的VerifiedAndReputableDesktop，Get-MpComputerStatus显示SmartAppControlState=On。
未关闭或绕过系统保护。完整原生构建/CLI/Hook验收等待用户对该环境限制的决定。

首次桌面探针未写入worker回执，Task LastTaskResult=4294967295；无测试应用启动，单次任务已注销。该故障尚不能归因于SAC。
补充task.xml/启动日志后的两次PowerShell探针均未进入脚本，事件确认进程启动后返回4294967295；直接启动官方签名Node的独立单次任务成功（返回0、写入回执），故调度器改为直接Node worker。worker使用系统tasklist核验自身PID及桌面Session，不依赖PowerShell子进程。失败工件保留，调度事件临时采集后恢复原日志开关。
