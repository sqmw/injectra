# T-132 · macOS 普通发行版宿主覆盖与重启复验

2026-12-20 · [任务](../../TODO.md#t-132) · [判据](plan.md) · [逐项表](results.csv) · [分层计数](results.json) · [复查依据](review.md) · [安装与回收](recovery.md)

**OpenBoard 1.7.7 的 QtWebEngine 内置浏览器在首轮和正常退出后的独立重启中均通过正式 CLI 验证。** 这是继 calibre 后第二款通过的 QtWebEngine 产品。另有一项独立异常：运行后应用包的配置文件与原包不同，签名复核未通过。已保留安装并停止启动，详见[差异核查](recovery.md)。

CEF 在第二款产品 Brackets 的工作台完成了目标确认和正式提交，在 Chromium 51 的脚本解析阶段失败。Gecko 首次在本系列的 Firefox 内置 PDF 阅读器上取得真实文档面板读回，样式部分通过。普通发行版 WebKit 和 NW.js 尚无新增通过。

## 产品与场景口径

| 口径 | 候选 | 启动 | 正式提交 | 完整 | 部分 | 明确失败 | 未验证 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [T-131 原始基线](../t131/README.md) | 102 | 50 | 34 | 30 | 3 | 1 | 68 |
| 新产品首轮 | 4 | 3 | 2 | 1 | 1 | 0 | 2 |
| 新产品含补查 | 4 | 3 | 3 | 1 | 1 | 1 | 1 |
| 合并后按产品去重 | 106 | 53 | 37 | 31 | 4 | 2 | 69 |

基线从 `0f3681d` 的[原始 ID 与前批文件摘要](screening.json)复算。T-128 至 T-131 汇总表按跨批 ID 映射去重，保留 102 个产品原判。本批新增 4 个产品，均没有 Electron 通过增量。共有 6 款应用实际启动，5 款提交过面板，含 Firefox 和 Standard Notes 两次既有产品的场景复核。相同产品的不同构建、文档、复查和重启不增加分母。Firefox 原自有网页完整通过与本次 PDF 阅读器部分通过分别保留。

31 个通过产品中，22 个为 Electron、5 个为 Gecko 浏览器自有网页、2 个为 QtWebEngine、1 个为 CEF、1 个为 Tauri 的上游专用构建。CEF、QtWebEngine 和 Electron 共用 Chromium。Tauri 测试构建没有变成普通版证据，独立宿主和外部 SDK 对照没有计入正式 CLI。

## 新增产品

| 产品 | 实测区域 | 首轮与复核 | 限制 |
| --- | --- | --- | --- |
| [OpenBoard 1.7.7](openboard.json) | 内置浏览器自有 HTML，QtWebEngine 6.9.3 / Chromium 130 | 两轮均完整通过 | 不含白板画布或绘制。运行后包完整性异常另列 |
| [PageEdit 2.7.6](pageedit-first.json) | 可编辑 XHTML 文档，QtWebEngine 6.10.2 / Chromium 134 | 首轮已挂载，点击不生效。[补查](pageedit-review.json)保留部分通过 | 没有开启脚本。PageEdit 与 Sigil 为同一上游的两个应用 |
| [Brackets 2.2.0](brackets.json) | CEF 本地工作台，Chromium 51 | 首轮未核实监听，独立复查到正式 apply 明确失败 | 未确认文档编辑区，不能推出其他 CEF 版本失败 |
| [EdrawMind](preflight.json) | 只读应用识别 | 发行标注 13.0.16，包内 12.2.5，构建 1204 | 可见 CEF 和 QtWebEngine 两种组件，未确认活动页面或受支持测试入口，未启动 |

### OpenBoard 的独立重启

| 轮次 | 验证前观察 | 页内状态 | 退出 |
| --- | --- | --- | --- |
| 首轮 | 5 点跨 4040 ms，最大间隔 1012 ms | 0 → 2 → 2 → 0 个节点，计数 0 → 1 → 0 | 正常退出，进程、测试入口与本地服务消失 |
| 重启 | 5 点跨 4117 ms，最大间隔 1039 ms | 相同状态序列，同 ID 更新不叠加 | 再次退出，三项复核通过 |

同一可执行文件。第一次退出之后才启动第二次。两个进程、页面标识和测试文档摘要均不同。每次在两个候选中唯一确认自有网页，原配置下经普通应用界面进入内置浏览器。使用专用启动和地址栏导航，面板沿用现有验证器，另保存第二次移除的 absent 回执。两次挂载、点击及更新后背景均为 `rgb(76, 85, 213)`。没有重置或复制个人配置。应用包签名差异是两轮结束后发现的，未采集两轮中间的签名状态。

## 优先方向的停止条件

- **WebKit 与 Tauri**。现有[正式 CLI 启动条件](../../frida-backends.md)包含独立 HOME，原配置下需要已获准的有效会话。W131 与 N133 的授权不扩展到普通版。未取得符合条件的现成会话。核查 cmux、Readest 和 Phoenix Code 上游，版本未变。应用内页面、[Tauri 内嵌 WebDriver](https://v2.tauri.app/develop/tests/webdriver/)和普通浏览器自动化不替代该正式入口。
- **NW.js**。Pinegrow 仍为 10.2，未取得独立于激活流程的测试页。另核对了 TiddlyDesktop、INAV、Pd-L2Ork、小书匠、Purr Data、Streamlink 和 Fontmin 的当前上游发行标签，均与前次相同，不重复执行被拒绝的介质。原微信开发者工具排除不变。
- **群晖新版**。[3.0.0-930 通用包](https://archive.synology.com/download/Utility/NoteStationClientV2/3.0.0-930)不同于旧安装启动器，镜像内为实际应用，签名和公证通过。只读查得 Electron 框架，未出现此前 NW.js 的组件。未安装新版、迁移或连接 NAS，仍计 N136 一个产品。
- **Gecko 非浏览器产品**。Zotero 10.0.11 静态识别到 XUL，通用途径声明需要独立配置。[上游开发说明](https://www.zotero.org/support/dev/client_coding/building_the_desktop_app)没有证明普通版默认提供可访问自有文档的标准 BiDi 入口。没有启动或读取个人文献库。Thunderbird 历史记录使用[另一套测试接口](../../compatibility/current-matrix.md)，不计本轮。转测 Firefox 自带的真实 PDF 阅读界面，仍未补齐独立非浏览器 Gecko 产品。

选择依据、版本、退出、未完成原因和下次触发条件按[逐产品表](results.csv)核查。没有根据启动失败、静态打包特征、系统拒绝或超时推断保护或全面不兼容。
