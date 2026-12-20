# T-130 · NW.js 选样与外部接口核对

2026-12-20 · [范围](plan.md) · [首批来源](distribution.json) · [追加核查与 Orion 授权结果](additional.json)

优先核对应用本身、实际安装介质和系统评估。下载摘要匹配、文件中出现框架和运行中页面可接入是三个不同条件。以下各项亦不与 T-129 首轮合并改判。

| 标识 | 核查对象 | 发行包及现状 |
| --- | --- | --- |
| N131 | [INAV Configurator 9.1.1](https://github.com/iNavFlight/inav-configurator/releases/tag/9.1.1) | 官方 Apple Silicon DMG。旧框架线索与现版不符，应用包实际为 Electron，严格签名和系统评估都未通过。没有安装或启动。 |
| N132 | [Betaflight Configurator 10.10.0](https://github.com/betaflight/betaflight-configurator/releases/tag/10.10.0) | 已停止维护的桌面发行包。确认 NW.js、Intel 架构，包未签名，系统执行评估拒绝。没有安装或启动。 |
| N134 | [NW.js SDK 0.122.0](https://nwjs.io/blog/v0.122.0/) | Apple Silicon 官方独立宿主与[上游摘要](https://dl.nwjs.io/v0.122.0/SHASUMS256.txt)匹配。签名资源校验和系统评估失败，没有安装或启动。仅为技术对照，不计真实应用。 |
| N135 | [Pinegrow Web Editor 10.2](https://pinegrow.com/download/download-pinegrow-web-editor/) | 经官方 DMG 正常安装。发行方[技术说明](https://pinegrow.com/docs/getting-started/install-and-run-pinegrow/technical-information-and-security/)确认 NW.js。包内框架与实际运行分开核对。 |
| N136 | [Synology Note Station Client](https://www.synology.com/en-us/dsm/packages/NoteStation) | 2.2.6-813 Intel 镜像。复制到 QA 目录的 `.app` 是版本 1.3 的 Automator 安装启动器。已核实客户端安装包的签名及公证，文件清单含 NW.js 92.0.4515.107。安装要求管理员权限、系统应用目录并包含安装前后脚本。未运行启动器、安装脚本或客户端。保留原始介质和该启动器，不计作已安装客户端。 |

应用只走其正常可用的[调试接口](https://docs.nwjs.io/For%20Users/Debugging%20with%20DevTools/)。不重签、不改发行包、不清除隔离属性。上次 TiddlyDesktop 系统评估拒绝的原件没有重试，微信开发者工具维持[原有排除](../../compatibility/macos-cdp-followup.md)。

## Orion 外部路径

原 T-129 表中的 N003 对应 T-128 M040。Orion 1.1.5（154）自带的脚本字典列出了 `do JavaScript`，但本机无提示授权预检返回 [errAEEventWouldRequireUserConsent（-1744）](https://developer.apple.com/documentation/coreservices/3025780-anonymous/erraeeventwouldrequireuserconsent?language=objc)。未发起授权、未投送脚本、未创建测试页或监听。核验时出现的新默认窗口也已正常退出。上次[自有网页内部的对照结果](../t129/webkit.json)继续单列。

## 另核对的开发者路径

- [Readest 的桌面测试](https://github.com/readest/readest/blob/main/apps/readest-app/docs/testing.md)需要专门的 WebDriver 构建及额外 IPC 能力。没有修改已有 Readest 的能力声明。实际的 Tauri 测试构建用 [bd board](bd-board.md) 单列。
- [TWeb 0.1.57](https://github.com/keyolk/tweb/tree/126853abf4c1fed470416960ba7cd2872cd71565) 保留了旧引擎别名。[当前 WebKit 宿主](https://github.com/keyolk/tweb/blob/126853abf4c1fed470416960ba7cd2872cd71565/crates/tweb-engine/webkit/Cargo.toml)使用原生 WebKit，并依赖外层终端与 Electron 流程，没有按名称算作 Tauri 实测。

## 通过后的回收

[回收记录](recovery.json)按通过路径分别记录常规卸载与构建产物清理。

- cmux 确认为这次 QA 新装，版本 0.65.2，签名、公证、应用身份与使用状态复核通过。磁盘分配量与安装时有差异，与上游镜像逐项比对 1506 个文件和链接，差异 0。应用及回执归档后只卸载原应用包，程序与自有页均已退出。包占用约 463.7 MiB，卸载窗口卷可用量增加约 439.6 MiB。
- bd board 为上游测试构建，没有安装到系统。确认六次运行全部退出、证据归档、源码提交及可执行文件摘要无变化后，仅清理本次专属构建目录中的该软件制品和已核实的命名二进制。该目录占用减少约 257.8 MiB，操作窗口卷可用量增加约 212.6 MiB。外部调研源码、依赖、下载缓存、用户偏好与测试证据均保留。
