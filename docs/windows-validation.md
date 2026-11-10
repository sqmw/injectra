# Windows 多引擎对照验证

[T-033](TODO.md#t-033)@v1 / E-001；Mac基线8c041ce，目标CHINAMI Windows11 x64。当前任务受阻，尚未完成整体计划。
源码与Git只在Mac维护；Windows接收固定提交构建快照。正式crate/core/Web runtime与manifest保持原结构。

## 当前覆盖

| 引擎/路线 | Mac基线 | Windows本轮 |
|---|---|---|
| Chromium/CDP：浏览器、Electron、CEF、NW.js | 已有正式CLI实测 | 原生CLI构建被SAC阻止；尚未验收 |
| WebView2（Chromium） | Windows专项对照 | 宿主实现/验收待继续 |
| Electron Gadget | Electron36.4.0及抖音通过；45缺符号边界保留 | Windows正式适配/验收待继续 |
| WebKit | WKWebView正式后端、独立双页及Codex Switcher | Playwright Windows WebKit27.2下载完成，DLL加载被SAC阻止，0项页面检查 |
| Gecko / Firefox160.0 | 15项实机通过 | 13项页面/runtime通过；CLI负例因本地injectra.exe缺失未完成，完整套件为失败 |
| Gecko / Thunderbird159.0 | HTML V2 37项通过，原始HTML partial | V2 37项通过；原始HTML同样partial，DOM及内容页通过 |
| 原生/宿主Hook | 控制正例、真实宿主分派及恢复已验；原生attach限制另记 | Win32等价实现/验收待继续 |

Firefox、Thunderbird、Windows WebKit与Hook保持测试工具层级。WKWebView/AppKit/Objective-C专有API不适用于Windows；WebView2属于Chromium，Windows WebKit测试移植版不代表Safari或正式WKWebView后端。

## 已准备环境与入口

Windows11 build28120、x64；MSVC BuildTools17.14.45与SDK10.0.26100完整安装，无需重启。
专用Rust1.93.0、Node24.6.0、uv0.10.0、Python3.13.12、Frida17.25.2与锁定Electron45.2.1/36.4.0依赖已准备。
语言工具没有加入全局PATH。缓存、工具、profile、日志默认位于LOCALAPPDATA/injectra，可用INJECTRA_CACHE_DIR指定；所有源码快照位于该缓存sources/<commit>/src，旁边snapshot.json记录提交与归档SHA256。

- scripts/windows.ps1：Action setup/check/build/verify；Suite all/chromium/webkit/gecko/hooks。未实现的套件明确失败，不报告空成功。
- scripts/windows-env.ps1：专用进程环境、MSVC调用与仓库外Cargo目录。
- scripts/windows-desktop.ps1与windows-worker.mjs：同用户单次交互任务，直接启动Node；tasklist核验worker PID/Session1；保存task.xml、worker回执、标准输出与错误；完成后注销本次任务。超时不盲目重放、不强卸载回调。
- scripts/setup-gecko-windows.ps1：HostName all/firefox/thunderbird，核对官方SHA512与Mozilla Authenticode；Windows tar解包，不运行安装器，不注册默认应用、服务或快捷方式。
- scripts/gecko-host-env.mjs：平台路径与空HOME/USERPROFILE/APPDATA/LOCALAPPDATA；保留Mozilla launcher并使用-wait-for-browser；只读Win32核验协议PID属于自有启动进程或其后代，校验实际路径/Session；结束时验证同路径宿主进程无残留。
- scripts/setup-webkit-port.mjs：锁定官方npm Playwright1.65.0，下载官方WebKit rev2388、FFmpeg与Winldd到专用缓存；不安装系统依赖。
- scripts/windows-webkit.mjs：可见双页、共享runtime断言、导航失效、关闭页面、自有进程退出；不注册产品后端。

原PowerShell调度器在脚本初始化前退出4294967295；事件确认进程启动，独立Node任务正常。改为直接worker后完整回执通过，Session1、exit0。旧失败目录保留；任务日志临时采集后恢复原开关。

## 原生构建与WebKit共同阻塞

SmartAppControlState=On；CiTool确认强制策略VerifiedAndReputableDesktop，Policy ID 0283ac0f-fff1-49ae-ada1-8a933130cad6。

- Cargo在执行proc-macro2的build-script-build.exe时失败，OS4551；CodeIntegrity3077/3033对应实际构建文件。
- WebKit下载完成后Playwright报告缺少8项DLL，但文件实际存在。PrintDeps.exe加载WebKit2.dll、libEGL.dll等被同一策略拒绝，CodeIntegrity3077/3033有108条相关事件。本轮没有启动WebKit浏览器，不是注入断言失败。
- 未关闭保护、改名/搬移绕过，未跳过依赖检查。已向用户提出保留保护、换开发环境或明确授权关闭SAC的选择，尚未收到答复。

Windows缓存中的windows-environment-blockers.json、webkit-code-integrity-events.json与desktop-task-events.json保存环境证据。原计划明确不改系统保护，因此完整原生验收需要新的环境决定。任务保留为blocked，E-001 paused，同范围恢复可续接；若变更定义边界，按项目版本协议记录。

## 实测证据

下列run均相对缓存runs目录，不覆盖前次失败：

| 提交/平台 | Run | 结果 |
|---|---|---|
| f278b75 / Windows | firefox-bidi-MyDCu4 | 13项后CLI缺失；整体失败 |
| f278b75 / Windows | thunderbird-gecko-4GHgEC | V2 37项通过；截图已检查；原HTML仍partial |
| f278b75 / Windows | windows-gecko-suite-YerYYC | 聚合失败；额外cleanup-process-check.json确认无测试分发残留 |
| 2b52a2b / Windows | firefox-bidi-6DBB1D | 同样13项后CLI缺失；自动残留检查为空 |
| 2b52a2b / Windows | thunderbird-gecko-VteFJj | V2 37项通过；自动残留检查为空 |
| 2b52a2b / Windows | windows-gecko-suite-Vl74eE | 聚合仍为失败，未跳过CLI负例 |
| eeebd20 / Windows | windows-webkit-BIqdnT | SAC拒绝DLL，未进入页面检查 |
| 共享宿主适配 / Mac | firefox-bidi-vGmxU8 | 15项通过、自有进程退出 |
| 共享宿主适配 / Mac | thunderbird-gecko-lhqdBI | V2 37项通过、自有进程退出 |

Windows共享Web/Gecko HTML/WK宿主契约16项单测、文档、架构及Rust格式检查通过；不是实机兼容性证据。
Mac最终make check通过，日志相对缓存t032/final-foundation-check.log。
全部新建Windows任务已注销，测试宿主无残留；保留的Mac预览没有被操作。未合入main、未推送。

恢复后需先解决原生构建，再完成正式CDP族与WebView2、Gadget/Hook适配及WebKit实机验收；保留现有失败、层级与平台不适用项，不能用测试工具替代真实CLI。

收尾追加核对main 78f4c55：新增5款Mac应用的CDP页面成功及5款接入限制，未引入新的引擎/后端种类；本轮引擎范围不变。Windows工作分支旧T-032标识按[D-012](DECISIONS.md#d-012)映射为T-033，历史快照/run保持原样。
