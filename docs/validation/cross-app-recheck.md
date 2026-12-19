# 跨应用通用性复核（2026-12-19）

[T-112](../TODO.md#t-112) · [兼容性总表](../compatibility/current-matrix.md) · [原文摘要](https://arxiv.org/abs/2611.20713) · [正文第 6 节、表 3](https://arxiv.org/pdf/2611.20713#page=22)

## 证据能支持什么

在 `7329cfd` 上，三个浏览器都能对自有页面完成相同的正式 CLI 验证，三个独立宿主另有测试结果。跨产品选择页面时，Firefox 的标题字段与另两个浏览器不同。当前证据能说明这组场景中的复用性，不能证明全部商业应用或整个业务界面可用。

历史资料可以逐名核对出 **36 个有某种 macOS 页面执行记录的应用名**。这个数字用于定位证据，包含不同版本、路线、测试客户端、派生副本和部分验证。没有恢复出与摘要 38 款直接对应的统一名单或逐项通过记录。不能把 36 写成 36/38，也不能用首轮普查否定后续各批次。

## 当前版本新实测

macOS Apple Silicon。三个浏览器均为单独启动的无头测试实例、空白用户目录、自有回环页面。使用同一个最小 HTML 按钮、CSS 颜色和 JS 计数器，无应用名称分支。按唯一页面 URL 匹配并在页内读回标题。核对两个受管节点、一个按钮、计算背景色、点击 0 → 1、相同 ID 更新后重置且节点不增加、移除后列表为空和原页面内容未变。两轮使用不同页面地址和不同配置目录，均核验测试进程退出。

| 浏览器与版本 | 来源和路线 | 第一次完整复验 | 重复复验 |
| --- | --- | --- | --- |
| Google Chrome 159.0.8154.110 | 已安装应用，CDP | 通过 | 通过 |
| Microsoft Edge 159.0.4402.55 | 已安装应用，CDP | 通过 | 通过 |
| Firefox 160.0 | 项目缓存中的官方发行版，正式 Gecko BiDi CLI | 通过 | 通过 |

**对照与限制**。`owned-mRha3H` 的测试服务等待事件名错误，未启动浏览器。`owned-HbtSjg` 在本地页面加载前同步等待目标，三款均未选到页面。补充页面就绪回执后，`owned-gMGlS8` 的 Chrome、Edge 通过，Firefox 在标题相等断言处停止。[Gecko 后端](../../crates/gecko-bidi/src/lib.rs)的目标列表以 URL 填充 `title`，与文档真实标题不同。`owned-SjJBn7` 和 `owned-ci6Qwq` 对全部三款改用精确 URL 和页面内标题双重校验，未改动产品与页面行为断言。不能将这两轮记为 Firefox 标题过滤通过。

| 独立测试宿主 | 验证入口 | 新运行记录 |
| --- | --- | --- |
| Electron 45.2.1 | [CLI 实测](../../scripts/electron-smoke.mjs)，含页面交互、更新、清理、子帧和异常 | `electron-UI1yql`，18 项通过 |
| CEF 156.0.26，Chromium 156.0.8078.88 | [独立宿主](../../scripts/host-smoke.py)与[共享后端合同](../../tests/support/backend_conformance.rs) | `cef-6u8oci65`，通过 |
| NW.js 0.119.2 | 同一独立宿主检查与共享后端合同 | `nwjs-v9_s_km3`，通过 |

这些结果不增加第三方应用数量。当前批次没有对已登录用户窗口或商业应用的私有页面进行重放。浏览器回执与现场核对表位于本机仓库外缓存 `runs/t112-6nvLBg/`，独立宿主按各自运行 ID 定位。

## 投稿前 macOS 记录的去重核对

检索截至 `7329cfd` 的可达提交、分支和标签。以 `8b4dff9` 的历史矩阵为索引，44 个版本与路线组合对应 41 个应用名，后续专项另列 Codex Switcher、Firefox、Thunderbird。以应用名去重，保留实际版本和页面范围。下表按每个应用的一组代表性正向记录列出，不将补测覆盖到早期失败行。

| 数量 | 应用名 | 能核对的事实 |
| ---: | --- | --- |
| 18 | Google Chrome、Microsoft Edge、draw.io、Super Productivity、Notion、Follow、Logseq、Antigravity、TRAE SOLO CN、Trae CN、Trae、ZCode、CocosDashboard、Manus、Mockitt、哔哩哔哩、Quark、FlowUs | [首批 CDP 验证](../compatibility/macos-cdp-survey.md)的基线载荷通过，含复验 |
| 2 | Cursor、Devin | 同一普查的 JS 构造 DOM 路线通过，保留默认载荷限制 |
| 2 | WorkBuddy、优酷 | [后续 CDP 复测](../compatibility/macos-cdp-followup.md)，`7ec0f0c` |
| 1 | 豆包 | [2.33.5 真实聊天页](../compatibility/doubao.md)，`bc4bff9`，原始 `live-5yq0GM` 挂载 2 个节点、点击 0 → 1、更新后 2 个节点、移除后 0 个。11 月 3 日 2.34.6 只查到入口 |
| 5 | 百度网盘、千问、Anytype、Xmind、网易云音乐 | [十款顺序验证](macos-ten-apps.md)，`b15ac6d`，分别核对应用页、新标签页、标签壳、欢迎页和音乐应用页。千问另有安装包日志及签名恢复记录 |
| 1 | Figma | [外壳](../compatibility/figma.md)有显示和点击证据，`ff49758`，未验完整更新清理和编辑器 |
| 1 | 抖音 | [8.7.0 专项](../compatibility/douyin-gadget.md)，`db766a7`，原 7.9.0 记录另列 |
| 3 | 阿里云盘、Claude、QQ | [阿里云盘登录壳](../compatibility/adrive-resource-patch.md)、[Claude 本地壳](cli-dev.md)、[QQ 主页面](qq-cli-dev.md)，均为测试或派生副本，后两项另有正式 CLI 证据 |
| 1 | Codex Switcher | [0.2.11 WKWebView](macos-multi-engine.md)，主页面与托盘隔离 |
| 2 | Firefox、Thunderbird | [Firefox 160](../gecko-validation.md) 与 [Thunderbird 159](thunderbird-html.md) 当时使用测试客户端，Thunderbird 主界面使用替代装配 |

另 8 个条目在本次核对资料内没有找到对应的 macOS 页面正向记录。企业微信、腾讯视频、微信开发者工具、CocosCreator 未取得所需页面证据或未完成执行。Clash Verge Rev、Deskreen、EasyConnect、OBS Studio 在该批次只做分类或保留未测。此清单的并集不能用作预先确定的成功率分母。

### 原始核验和版本变化

- [`993eef3` 留存的 CSV](../compatibility/macos-cdp-survey-attempts.csv)与当前文件逐字节一致。`app-survey-57d7Au` 的 222 个包、40 个候选、26 个实际尝试的应用、31 条尝试分别计数。首次通过 16 个，含复验共 20 个。20 条正向记录均核对了初始节点、交互、更新和移除。Notion、Antigravity 的截图超时，保留页面断言，不能声称 20 份截图齐全。
- [后续 CSV](../compatibility/macos-cdp-followup-attempts.csv)与两条正向回执一致。豆包与十款批次的五项正向结果另核对了六份 `live-*/result.json`。`36306eb` 的豆包双插件记录晚于投稿，未重复计数。
- 仅按 11 月 3 日原路径和包标识读取 41 项的版本元数据，25 项版本号一致、12 项变化、4 项原路径未确认。比较对象是盘点版本，可能区别于成功验证的版本。豆包现为 2.41.12，未把 2.33.5 的成功沿用到当前版本。未在原路径确认不等同于卸载。

## Windows 清单与对照

[安装记录](../archive/T-043.md#t-043)有 32 项新增安装或部署、6 项已有。核对仓库外 `windows-install-20261112/final-inventory.json`、[38 项首轮证据](windows-apps.md)和[6 项补测](windows-retries.md)的回执。首轮 29 项页面正向，另 6 项补测后累计 35 项，优酷、百度网盘、企业微信未取得页面证据。抖音首轮的原生操作成功不计入页面成功，使用后续页面回执。部分测试从 Mac 控制 Windows 运行，按目标平台归属。

按产品名对齐 Follow/Folo 等别名，Windows 38 个应用均可在上述 macOS 资料中找到同名条目。Windows 清单未包含 FlowUs、Manus 及上述四项分类或保留对象。反查这 38 个名字，CocosCreator、腾讯视频、微信开发者工具、企业微信仍缺 macOS 页面正向记录。两份清单不能互相替代。

[12 月 M-005](m5-windows-census.md)另有 65 项盘点、41 项可隔离实测、27 项完整通过正式 CLI，观察对象和验收合同都已变化。保留历史批次，不合并计算。
