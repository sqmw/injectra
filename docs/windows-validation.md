# Windows 多引擎对照验证

[T-032](TODO.md#t-032)，Mac基线8c041ce；目标CHINAMI Windows11 x64。用户确认对齐Mac当前交付层级，补Windows WebKit与WebView2，并验证等价Hook。

正式路线为CDP及Electron Gadget；Firefox/Thunderbird/WebKit独立宿主及Hook保持验证工具层级。WKWebView/AppKit/Objective-C专有接口在Windows单列不适用。Mac仅Apple Silicon，不扩大到Intel。

安装/缓存/构建/运行证据使用INJECTRA_CACHE_DIR，Windows默认LOCALAPPDATA下injectra；Windows只使用固定提交构建快照，源码维护在Mac。测试通过当前用户的单次交互桌面任务运行，仅清理自有进程与该任务；无常驻测试服务。

计划顺序和当前证据以[步骤](STEPS.md#t-032)为准。正式crates依赖方向、唯一Web runtime和manifest保持；新增Windows内部适配策略如实登记，不建设插件加载器。

## Windows入口与环境

PowerShell入口为scripts/windows.ps1，Action取setup/check/build/verify，Suite取all/chromium/webkit/gecko/hooks。setup准备项目锁定依赖，系统级MSVC/SDK安装属于用户已单独确认的环境准备；check不启动应用，verify在同用户交互桌面执行。当前各套件按步骤逐项实现，缺失套件明确失败，不报告空成功。

已准备官方Node24.6.0便携目录和uv0.10.0；MSVC Build Tools17.14.45、Windows SDK10.0.26100已安装完成且无需重启。Rust1.93.0安装至专用CARGO_HOME/RUSTUP_HOME，不改全局PATH。首次一体化下载/执行命令被自动审核拦截；分离官方下载与有效Microsoft签名核验后，已授权的安装命令正常执行，未绕过主机保护。
