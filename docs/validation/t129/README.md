# T-129 · macOS 多引擎应用实测与测试安装回收

2026-12-20 · [任务](../../TODO.md#t-129) · [方法与首轮](plan.md) · [八款明细](results.csv) · [分层和补测记录](results.json) · [分发与签名核查](packages.json) · [初次回收](recovery.md) · [追加回收](followup-recovery.json)

**本轮 8 款，4 款向真实应用页面提交正式 CLI 面板，3 款完整通过、1 款部分通过。** 本轮聚焦非 Electron 宿主。沿用原配置或首次启动默认值，未更改 Injectra 核心、账号、权限或宿主安全设置。

| 产品口径 | 已选 | 曾安装 | 启动尝试 | CLI 提交 | 完整 | 部分 | 明确失败 | 未验证 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| T-129 首轮 | 8 | 6 | 6 | 3 | 3 | 0 | 0 | 5 |
| T-129 含补测 | 8 | 7 | 6 | 4 | 3 | 1 | 0 | 4 |
| [T-128 原批](../t128/README.md) | 85 | 85 | 42 | 29 | 26 | 2 | 1 | 56 |
| T-128 与 T-129 按产品去重 | 91 | 90 | 47 | 33 | 29 | 3 | 1 | 58 |

首轮 3 款完整通过是 ONLYOFFICE 启动页、Waterfox 与 LibreWolf 各自的本机网页。补测增加了文档子帧与章节预览的证据。同一产品取证据最充分的路径，未提交的后续观察不覆盖既有通过。两批共有 ONLYOFFICE 和 Orion，所以合并后为 91 款。曾安装含验证完已卸载的软件。未验证含未获得正式外部注入入口、未完成定位、安装或启动受阻。文档内对照独立计数。样本构成不支持推算市场兼容率。

## 哪些页面有效

| ID | 应用与包版本 | 宿主 | 引擎证据 | 实际层级 | 正式 CLI | 页面内对照 | 当前处置 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N001 | ONLYOFFICE 10.0.0 | CEF | Chromium | 启动页、编辑器父页、正文子帧 | 完整通过 | — | 已卸载 |
| N002 | TiddlyDesktop 0.0.22 | NW.js（上游说明） | 未动态确认 | 未定位 | 未验证 | — | 未安装 |
| N003 | Orion Browser 1.1.5 | Orion | WebKit | 自有网页 | 未验证 | 通过 | QA 保留 |
| N004 | Phoenix Code 5.5.13 | Tauri | WebKit | 预览未定位 | 未验证 | 未验证 | QA 保留 |
| N005 | Sigil 2.8.7 | QtWebEngine | Chromium | EPUB 正文预览 | 部分通过 | — | QA 保留 |
| N006 | Waterfox 6.7.10（包版本 153.9.0） | Waterfox | Gecko | 自有网页（无头） | 完整通过 | — | 已卸载 |
| N007 | WPS Office 中国版 12.1.30324 | CEF 组件 | 未动态确认 | 未定位 | 未验证 | — | QA 保留 |
| N008 | LibreWolf 162.0.1 | LibreWolf | Gecko | 自有网页（无头） | 完整通过 | — | 已卸载 |

按产品统计，不将 CEF 和 QtWebEngine 计作两种渲染引擎。初始假设和静态组件不能补填动态引擎结果。网页内对照列只记录额外加载原版运行时的情况。程序点击验证自有按钮的事件结果，未操作业务按钮或修改文档内容。

| 两批去重的引擎证据 | 确认加载或运行 | 正式提交 | 完整 | 部分 | 明确失败 | 未验证 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Chromium | 36 | 28 | 24 | 3 | 1 | 8 |
| Gecko | 5 | 5 | 5 | 0 | 0 | 0 |
| WebKit | 2 | 0 | 0 | 0 | 0 | 2 |
| 缺少动态确认 | 48 | 0 | 0 | 0 | 0 | 48 |

24 款 Chromium 完整通过中，22 款为 Electron，1 款为 QtWebEngine，1 款为 CEF。5 款 Gecko 正向结果均限浏览器自有网页。WebKit 两款有进程加载证据，其中 Orion 额外验证了自有网页内的运行时。Tauri 使用 WebKit 的这一次观察不重复加到引擎数中。

### Chromium 与 CEF

- ONLYOFFICE 10.0.0 的 [启动页](cli-first.json)、[编辑器父页](onlyoffice.json)、[正文子帧](frame.json) 分别完成挂载、计算样式、点击、同 ID 更新、移除和再次移除。文档入口最初只匹配到外层，随后核实唯一可见文档子帧和自有标记，正式 CLI 再单独绑定到子帧。5 点跨 5190 ms，最大间隔 1451 ms，六次独立观察的父页同标识节点均为 0，子帧为 0 → 2 → 2 → 2 → 0 → 0。自有 DOCX 摘要未变。没有进行正文编辑。
- WPS Office 中国版 12.1.30324 首轮未完成安装镜像挂载。延长等待后镜像可以正常挂载，Homebrew 在复制阶段达到时间上限。复用同一已核对摘要的官方镜像，只读挂载后常规复制，在盘包及镜像内原包都通过严格签名与系统执行评估，安装卷已退出。[WPS 的加载项开发说明](https://open.wps.cn/documents/app-integration-dev/wps365/client/wpsoffice/wps-integration-mode/wps-addin-development/wps-addin-development-instructions)描述的是加载项网页调试。没有把它当成正式 CLI 能访问应用主窗口的证据。正式 CLI 的只读应用识别未识别顶层，内嵌组件包含 CEF 104.0.0.0。未核实默认配置提供适用入口，未启动、未连接，动态引擎和行为均未验证。

### WebKit 与 Tauri

[同源测试页面的回执](webkit.json)只核验文档内运行的共享代码。两款都未执行外部 CLI 注入。没有修改宿主，未测外壳注入。

- Orion 1.1.5（154）首次停在系统下载提示，取消后核实退出。复查使用已通过系统评估的原包正常打开。加载测试网页时，第一次只有初始点就绪，后续未保持，未挂载。两处间隔 1855 和 8015 ms 另记质量。之后在同一进程中重新确认测试页，5 点跨 4085 ms，最大间隔 1022 ms。面板节点 0 → 2 → 2 → 2 → 0 → 0，样式有效，A0 点击到 A1，更新为 B0，两次移除后原始页面标记一致。宿主进程实际加载系统 WebKit，测试页面与应用窗口归属独立核对。仅以网页报告的 AppleWebKit 字符串不能确认引擎。
- Phoenix Code 5.5.13 的应用页面使用 phtauri，进程映射包含 WebKit。首轮打开独立 HTML，编辑器与预览工具栏均命中，内嵌预览仍是空白。复查传入仅含测试页的文件夹，初始窗口命中该目录，之后回到示例项目和设计模式向导。没有在预览子页确认自有文档。未将运行框架、关联文件或工具栏当成动作回执。

### QtWebEngine

[Sigil 2.8.7 的逐轮对照](sigil.md)在自有 EPUB 正文上复现点击后值不变。此前样式为空属于验证器的 XHTML 标签名判断错误。两者分开统计，保留失败和未提交的各次记录。其他 Qt 应用不能据此归类。T-128 的 calibre 9.21.0 自有章节仍保留原批通过记录。

### Gecko

[Waterfox 与 LibreWolf 正式读回](cli-first.json)均在已确认的无头自有页达到完整行为。两个产品都是两节点挂载，按钮背景为 rgb(17, 24, 39)，计数从 0 到 1，更新后归 0，移除后两个独立终态与原始标记相符，进程与监听均退出。列表以地址代标题，另核对实际文档标题与来源。没有验证浏览器管理界面。

[补充证据](extra.json)记录后续退出核对和独立补查。Orion 普通退出菜单一度不可用。确认仅有本轮自有页后，正常关闭第一个标签和最后一个标签，确认退出，未改偏好或强退。应用提示下次可能恢复一个本地测试标签。Phoenix Code 另从首页选择文件夹，系统选择器未确认目标，没有打开其他目录。两款进程均确认退出，仅有页面内对照或没有有效预览，均保留。

## 安装与回收

[逐款原始记录](recovery.csv)及[分批处理依据](recovery.md)保留首批时点。原批 46 款新装，先回收 17 款。其后 ONLYOFFICE 通过补测并回收。新增 5 款安装，另回收 Waterfox、LibreWolf。各次回收前均核实原安装记录、实际包身份、闲置状态、回执与清理，不清理配置、账号、个人文件、依赖、原有缓存或历史证据。LibreWolf 复查时磁盘分配量有变化，逐项比对上游镜像 97 个文件和符号链接，差异 0，签名和包身份一致，按实际卸载前读数登记。

- 交付时共移除 20 款，QA 目录保留 31 款。原批 28 款和新装的 Phoenix Code、Sigil、WPS 三款在盘。原批仍保留的通过项是严格签名检查异常的 Zen 和默认模式失败的 VSCodium。[逐次追加回执](followup-recovery.json)保留回收前后字节数和目标消失、回执消失、进程无残留的检查。
- 移除应用包占用之和 13.72 GiB。按各次卸载窗口计算，卷可用空间净增之和 12.51 GiB。
- 包含分批下载、安装和系统其他读写的整轮可用空间从 28.29 GiB 到 31.61 GiB，净变化 +3.32 GiB。安装介质、原有缓存及测试证据保留，卷差值不能等同于应用包字节数。

## 来源与分层

[选样表](selection.json)保留八个候选、版本、下载地址、摘要和受众线索。[T-128 的 Homebrew 渠道快照](../t128/plan.md)中，LibreWolf、ONLYOFFICE、Orion 分别排第 134、351、372。WPS 中国版与 Waterfox 分别排第 504、829。Sigil、Phoenix Code、TiddlyDesktop 在 1500 名之后，选它们是为了补 EPUB 章节、内嵌预览与 NW.js 应用等缺少的组合。渠道安装事件仅用于分层。

- [ONLYOFFICE](https://www.onlyoffice.com/)与 [Orion](https://orionbrowser.com/) 复用上一批专为 QA 安装的原包。应用版本、包标识和分发记录可由 M012 和 M040 反查。
- [TiddlyDesktop](https://github.com/TiddlyWiki/TiddlyDesktop) 是基于 NW.js 的实际桌面产品。官方 Apple Silicon 0.0.22 发布包的 SHA-256 与发布页一致。签名常规验证返回 0，系统执行评估返回 3 且明确拒绝。保留原件，没有改变属性或安全策略，也没有安装或启动。既有官方 NW.js SDK 缓存签名检查报资源问题，未启动。微信开发者工具继续按[用户既有排除](../../compatibility/macos-cdp-followup.md)跳过。SDK 或历史样例不折算成这次的实际产品。
- [Phoenix Code](https://github.com/phcode-dev/phoenix-desktop) 使用 [Live Preview](https://docs.phcode.dev/docs/Features/Live%20Preview) 对照内嵌页面。[Orion](https://orionbrowser.com/) 对照浏览器内自有页面。WebKit 动态执行、程序链接和单纯显示页面分别记录。标准 [Tauri 自动化接口](https://v2.tauri.app/develop/tests/webdriver/) 在 macOS 上需要应用支持相应驱动。当前 [Injectra WebKit 后端](../../webkit-backend.md) 需要宿主预先支持的会话。本轮未改包、添加驱动或注入外部组件。
- [Sigil](https://github.com/Sigil-Ebook/Sigil) 使用自建 EPUB。[Qt 官方调试说明](https://doc.qt.io/qtwebengine/qtwebengine-debugging.html)列出了 WebEngine 受支持的调试方式。仅对本轮本机测试实例和已识别的自有内容操作。
- [Waterfox](https://www.waterfox.com/) 和 [LibreWolf](https://librewolf.net/installation/macos/) 使用锁定的上游原包。安装前排除原有应用，安装时核对包名与系统评估结果。两个浏览器均用原生默认配置下的无头自有网页。没有访问个人站点、浏览器管理页或账号。两款都属于 Gecko。
- [WPS Office 中国版](https://mac.wps.cn/) 选择官方 ARM64 发行包作办公场景对照。首轮镜像已取得，SHA-256 与预选一致，260 秒安装预算到期。对照原安装进程及精确镜像路径，确认中断的只读挂载进程已退出，首轮结束时没有挂载卷、应用包或安装回执。之后按上文补装。

## 验证与复查

[首轮及覆盖边界](../../../tests/validation/macos-engines.test.mjs) · [首批安装与回收校验](../../../tests/validation/macos-recovery.test.mjs) · [跨批计数和追加回收](../../../tests/validation/macos-t129.test.mjs) · [验证脚本的 HTML 与 XHTML 对照](../../../tests/runtime.test.mjs)。原件按 [执行记录](../../archive/T-129.md#t-129) 的相对路径查找。相邻观察间隔超过 1500 ms 只作为观测质量记录。缺少时间点或未发生的动作不补值。
