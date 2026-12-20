# T-131 · NW.js 实机入口及五份追加样本

2026-12-20 · [本轮汇总](README.md) · [脱敏逐次核对](nwjs.json) · [上次范围](../t130/sources.md)

## 真实应用目标

Pinegrow 10.2 沿用 QA 原安装，复用其正常本机测试入口。[上游技术说明](https://pinegrow.com/docs/getting-started/install-and-run-pinegrow/technical-information-and-security/)与实机框架证据均指向 NW.js。两轮 `inspect-app` 均确认 NW.js 和 Chromium，当前进程加载的框架为 138.0.7204.97。

首轮对监听输出的格式判断过严，尚未查询目标就停止。独立复核确认正常输出可能另含描述符行。修正测试端读取后仍要求进程、可执行文件、单一回环及应用归属匹配，正式 CLI 的 `targets` 查询 7 次均成功。第一点没有页面，其后 6 点均为同一本机候选，跨度 5824 ms，最大间隔 1280 ms，未超限。首轮无时序，不记为间隔 0。

前次[原生界面核查](../t130/pinegrow.json)已发现同页存在邮箱试用、购买和激活流程。本次只查询元数据，没有取得可与这些流程分开的授权目标。未读取页面正文、提交控件或操作试用。两轮均正常退出，包内进程归零，监听消失并再次独立确认。

## 追加分发核验

以下五款逐个取自上游。先核对实际介质及系统执行评估，再由同一正式 CLI 对未运行的应用包进行静态识别。**五个包都识别到 NW.js 组件与 CDP 候选路线，但没有取得运行时回执。** 未执行安装、未启动任何一个应用，也未更改隔离属性、签名和安全设置。

| ID | 官方版本 | 主程序架构 | 观察与停止原因 |
| --- | --- | --- | --- |
| N137 | [Purr Data 2.20.1](https://github.com/agraef/purr-data/releases/tag/2.20.1) | x86_64 | 首次在 ZIP 里没有直接找到应用，补查内层只读 DMG 后确认。严格签名检查和系统评估未通过 |
| N138 | [Streamlink Twitch GUI 2.5.3](https://github.com/streamlink/streamlink-twitch-gui/releases/tag/v2.5.3) | x86_64 | 未签名，系统拒绝执行 |
| N139 | [Pd-L2Ork 20261105](https://github.com/pd-l2ork/pd-l2ork/releases/tag/20261105-rev.2dd3c23a) | x86_64 | 文件名标注 AppleSilicon，主程序与标注不符。应用内版本为 20261006，严格签名检查通过，系统执行评估拒绝 |
| N140 | [Fontmin 0.2.0](https://github.com/ecomfe/fontmin-app/releases/tag/v0.2.0) | x86_64 | 发行页未取得可比对的 SHA-256，仅留现场摘要。未签名，系统拒绝执行 |
| N141 | [小书匠 8.16.0](https://github.com/suziwen/markdownxiaoshujiang/releases/tag/v8.16.0) | arm64 | 下载摘要匹配，严格签名和系统执行评估未通过 |

N137、N138 分别核对 [Homebrew Purr Data](https://formulae.brew.sh/cask/pd-l2ork) 和 [Streamlink Twitch GUI](https://formulae.brew.sh/cask/streamlink-twitch-gui) 的本地分发快照。N139、N141 按各自上游发布摘要核对。N137 与 N139 来源、应用标识、发布物均不同，按产品分别记录，不把它们计算为两种引擎。所有只读挂载卷均已卸载。

本轮继续按用户要求排除微信开发者工具。之前的 Synology 安装权限、独立 NW.js SDK 与 TiddlyDesktop 的系统限制未改变，未重复启动或将其他宿主算作 NW.js。系统执行评估、发现与面板行为是三项不同的证据。
