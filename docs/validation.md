# 验收入口

当前范围见[dev模式](architecture/dev-mode.md)。T-040 v1工作台局部测试、CDP和编辑保存检查只作留存证据，不等于v3通用dev能力验收；旧记录不改写。


这里仅定位证据，不重复维护应用状态或历史测试计数。

<a id="windows-tools"></a>
## Windows 验证工具

- [SSH 验证计划](../scripts/windows-cdp-smoke.py)的 CDP 项需显式给出非空 `target_url`，只接受唯一完整地址匹配。原来省略此字段的计划只能做发现。目标缺失、重复或归属不符时不投送。[页面验证](../scripts/verify-live.mjs)在操作前复核地址、端点和文档标识，检查与执行之间仍有时间窗口。
- 新记录分列 `behavior_passed`、`cleanup_confirmed` 和 `passed`。后者要求本轮验证及恢复均确认。仅请求关闭、缺启动回执、仍有观测到的后代或监听、任务未注销均不能完整通过。[汇总](../scripts/summarize-windows-tests.py)保留逐次结果，`page_positive` 包括历史页面证据，`lifecycle_passed` 只计有完整新证据的应用名。旧批次不回填。进程快照可能漏掉两次采样间已退出的启动器。
- Windows x64 专用 Gecko 测试需先运行 [setup-gecko-windows.ps1](../scripts/setup-gecko-windows.ps1)。使用 [Firefox](../tests/gecko/firefox-win32.json) 和 [Thunderbird](../tests/gecko/thunderbird-win32.json) 的固定介质，核对摘要、发布者及程序版本，解包到仓库外的测试缓存。测试只使用套件自有配置。Firefox 保留正式 CLI 断言，Thunderbird 的页面测试仍属于测试客户端。
- 已登录普通权限桌面可用 [windows-desktop.ps1](../scripts/windows-desktop.ps1) 的 `-Suite gecko` 或 `-Suite recipe`，并以 `-SessionId` 指定预期交互会话。要求已构建调试 CLI、已准备对应测试依赖。调度、执行与注销证据在测试缓存的 `desktop-runs` 下。失败或超时先核对原任务，禁止盲目重跑。该入口不代替产品选页和投送。
- 离线反例可在仓库根目录运行 `python -B -m unittest discover -s tests/windows -p test_validation.py` 和 `node --test tests/windows/validation.test.mjs tests/windows/live-selection.test.mjs`。Windows 原生任务调度和浏览器实机结果须另行验收。

## M-012 · 双端全量商业应用 7 引擎 × 5/6 实测后端与 Wave B 通用修复

[双端 7 引擎矩阵报告（Wave A 冻结 + Wave B 配对）](validation/m12-commercial-matrix/README.md) · [勘误](validation/m12-commercial-matrix/README.md#errata) · [逐项 CSV](validation/m12-commercial-matrix/results.csv) · [摘要 JSON](validation/m12-commercial-matrix/matrix.json) · [M-012 收口归档](archive/T-159.md#m-012) · [止损门 D-033](DECISIONS.md#d-033)

## M-011 · pre-runtime 通用化分层、Bootstrap 传输硬化与跨引擎零改包 DevTransport

[双端 Anchor 0 对比、5/5 布局与跨引擎实测报告](validation/m11-pre-runtime/README.md) · [M-011 收口归档](archive/T-156.md#m-011)

## T-151 · M-010 商业多引擎双端隔离回测与 D-030 遥测评估

[双端 10 款商业应用实测报告与 D-030/M-011 遥测结论](validation/m10-commercial/README.md) · [任务归档](archive/T-151.md#t-151)

## T-138 · 35 款已通过产品接入能力审计与独立复验

[审计与复验](validation/t138/README.md) · [分层统计](validation/t138/metrics.json) · [交互报告](validation/t138/report.html) · [调用链明细](validation/t138/history.json) · [回收](validation/t138/recovery.json)

## T-137 · 普通版 WebKit 外部接入可行性验证

[正式版外部接口](validation/t137/README.md) · [交互矩阵](validation/t137/report.html) · [Typora 自有文档](validation/t137/typora.json) · [脚本字典与 DEVONthink 声明](validation/t137/interfaces.json)

## T-136 · WebKit 与 Tauri 普通发行版接入归因

[归因与验收条件](validation/t136/README.md) · [交互矩阵](validation/t136/report.html) · [六轮普通版观察](validation/t136/observations.json) · [CLI 负对照](validation/t136/controls.json)

## T-135 · 主流非浏览器宿主实机补验

[报告](validation/t135/README.md) · [交互矩阵](validation/t135/report.html) · [网易云音乐](validation/t135/music.json) · [Anki](validation/t135/anki.json) · [普通版 WebKit 准入](validation/t135/webkit.json) · [回收](validation/t135/recovery.json)

## T-134 · 远端同步与主流宿主定向补验

[定向补验](validation/t134/README.md) · [交互矩阵](validation/t134/report.html) · [逐产品表](validation/t134/matrix.csv) · [增量](validation/t134/results.json) · [浏览器首轮、补测与重启](validation/t134/browsers.json)

## T-133 · macOS 主流应用兼容性有限补测与收口

[总体范围](validation/t133/README.md) · [准入检查](validation/t133/eligibility.json) · [交互矩阵](validation/t133/report.html) · [历史索引](validation/t133/history.json) · [集中复核](validation/t133/review.md)

## T-132 · macOS 普通发行版宿主覆盖与重启复验

[增量与首轮](validation/t132/README.md) · [审查依据](validation/t132/review.md) · [OpenBoard 两轮](validation/t132/openboard.json) · [应用包完整性](validation/t132/recovery.md) · [正式 CLI 结果](validation/t132/results.csv)

## T-131 · macOS 多宿主正式 CLI 外部注入复验

[口径及汇总](validation/t131/README.md) · [自有双页宿主](validation/t131/webkit.json) · [Tauri 原生测试构建](validation/t131/tauri.json) · [NW.js 识别与发现](validation/t131/nwjs.json) · [专用构建回收](validation/t131/cleanup.json)

## T-130 · macOS 外部注入覆盖与 Sigil 交互复核

[外部与内嵌判据](validation/t130/plan.md) · [实机结果](validation/t130/README.md) · [cmux 外部 SDK](validation/t130/cmux.md) · [Tauri 测试构建](validation/t130/bd-board.md) · [NW.js](validation/t130/sources.md) · [Sigil 回调与设置](validation/t130/sigil.md) · [恢复和清理](validation/t130/recovery.json)

## T-129 · macOS 多引擎应用实测与测试安装回收

[报告和分层结果](validation/t129/README.md) · [逐款对照](validation/t129/results.csv) · [选样和实测口径](validation/t129/plan.md) · [正式 CLI 首轮](validation/t129/cli-first.json) · [CEF 正文子帧](validation/t129/frame.json) · [Sigil 对照](validation/t129/sigil.md) · [WebKit 文档内对照](validation/t129/webkit.json) · [安装对账](validation/t129/recovery.md)

## T-128 · macOS 主流 Web UI 应用分层兼容性复验

[实机报告](validation/t128/README.md) · [来源与版本](validation/t128/distribution.csv) · [逐次行为](validation/t128/attempts.csv) · [采样质量与历史复核](validation/t128/sampling.md)

## T-127 · 原配置真实页面注入

[双端实测及未测边界](archive/T-127.md#t-127) · [Mac 逐轮回执](validation/t127/mac.json)

## T-126 · Folo 实际注入

[访客文章页两轮通过](archive/T-126.md#t-126) · [回执及页面读回](validation/t126/folo.json)

## T-125 · Folo 专项复验

[订阅管理页与时间线交叉核对](archive/T-125.md#t-125)

## T-124 · 剩余十项双端原配置实机复验

[实机结果](validation/t124/README.md) · [条件](validation/t124/plan.md) · [十项结论](validation/t124/results.csv) · [运行索引](validation/t124/runs.csv) · [原生观察](validation/t124/native.json) · [工作台证据](validation/t124/welcome.json) · [页面读回](validation/t124/facts.csv)

## T-123 · 双端真实应用原配置连续复验

[实机结果](validation/t123/README.md) · [条件](validation/t123/plan.md) · [逐项处置](validation/t123/results.csv) · [运行与摘要](validation/t123/runs.csv) · [读回](validation/t123/facts.csv) · [原生观察](validation/t123/native.json) · [页面身份及回执](validation/t123/proof.json)

## T-122 · 联想 Windows 交互桌面

[VS Code 欢迎窗口实测与自有宿主对照](validation/t122/vscode/README.md) · [复核条件](validation/t122/vscode/plan.md) · [六次运行](validation/t122/vscode/runs.csv) · [原生窗口时序](validation/t122/vscode/observations.json) · [自有宿主页面读回](validation/t122/vscode/nested-control.json)

[五款页面身份复核](validation/t122/five/README.md) · [逐项判定](validation/t122/five/results.csv) · [运行索引](validation/t122/five/runs.csv) · [离线重放](../tests/validation/page-identity.test.mjs)

[Logseq 原配置重启复验](validation/t122/logseq/README.md) · [预登记](validation/t122/logseq/plan.md) · [运行与摘要](validation/t122/logseq/receipts.csv) · [页面读回](validation/t122/logseq/facts.csv) · [离线验证](../tests/validation/logseq-restart.test.mjs)

[复核条件](validation/t122/plan.md) · [实测边界](validation/t122/README.md) · [六项结果](validation/t122/results.csv) · [12 次运行](validation/t122/runs.csv) · [脱敏观察](validation/t122/observations.json) · [离线重放](../tests/validation/desktop.test.mjs)

[业务页面复核](validation/t122/roles/README.md) · [条件](validation/t122/roles/plan.md) · [六项停止位置](validation/t122/roles/results.csv) · [16 次运行](validation/t122/roles/runs.csv) · [分区与连续性测试](../tests/validation/role-evidence.test.mjs)

## T-121 · 原配置与持续就绪

[实测报告](validation/t121/README.md) · [原配置规则](validation/t121/existing.md) · [逐项结果](validation/t121/results.csv) · [运行索引](validation/t121/runs.csv) · [行为观察](validation/t121/facts.csv) · [重放测试](../tests/validation/replay.test.mjs)

## T-120 · 主流桌面应用复验

[预登记](validation/t120/plan.md) · [实测结论](validation/t120/README.md) · [逐项对照](validation/t120/results.csv) · [运行索引](validation/t120/runs.csv) · [页面观察](validation/t120/facts.csv) · [同名双页对照](validation/t120/controls.csv) · [校验记录](validation/t120/checks.csv)

## M-008 · 双端兼容性基线

[基线与统计口径](validation/m8-baseline/README.md) · [指标表](validation/m8-baseline/metrics.csv) · [20 对同款](validation/m8-baseline/pairs.csv) · [后续版本回归规则](validation/m8-baseline/regression.md) · [收口归档](archive/T-118.md#m-008)

[复验规划](plans/milestone-8-cross-app-validation.md) · [锁定清单](validation/m8-v1/README.md) · [输入摘要](validation/m8-v1/lock.md) · [双端实测](validation/m8-stage2/README.md) · [逐项结果](validation/m8-stage2/results.csv) · [运行记录](validation/m8-stage2/runs.csv) · [页面观察](validation/m8-stage2/facts.csv) · [差异归因](validation/m8-stage3/README.md) · [逐项复核条件](validation/m8-stage3/attribution.csv)

## 历史验证

[T-112 跨应用通用性复核](validation/cross-app-recheck.md)覆盖提交历史、逐项回执与当前版本受控页面。

历史批次：[T-032十款macOS应用顺序验证](validation/macos-ten-apps.md)，五款已取得页面合同成功证据，五款接入未完成；含获授权后阿里6.9.3补测，未将批次完成误报为全部应用支持。

后续路线：[T-033阿里云盘Frida验证](compatibility/adrive-frida.md)，Gadget加载未取得身份，直接附加被拒绝；Hook/页面未执行，清理与普通窗口恢复已核对。

早期入口探索：[T-034阿里云盘pre-runtime核查](compatibility/adrive-preruntime.md)，只读候选证据与缺失接口分别记录，尚无新增实机注入成功。

T-034继续：[启动观察器与自测](validation/startup-observer.md) · [阿里启动条件实测](compatibility/adrive-startup.md)。进程交接、HTTP原始回执与授权等待分别记录，观察器测试不作为目标应用注入成功。

| 要核对什么 | 权威入口 |
| --- | --- |
| 当前各应用、平台、内核及路线结果 | [兼容性总表](compatibility/current-matrix.md) |
| M-007 第二阶段的 WebView2 计时、请求留存、动态目标与双端结果 | [T-107 验收](validation/m7-webview2-latency.md) |
| M-007 第一阶段的双端工作区检查、依赖与策略反例 | [T-106 双端验收](archive/T-106.md#t-106) |
| M-006 双端配方验证、无 CDP 的自有 WebView2 宿主、进程归属、指纹、Windows 输出限制 | [T-105 双端验证记录](validation/m6-recipe.md) |
| M-005 Windows 大规模 Web 桌面应用正式 CLI 普查（T-098） | [Windows 大规模普查报告](validation/m5-windows-census.md) |
| M-003 代表商业宿主正式 CLI 实证回测（T-088） | [商业宿主正式 CLI 回测](validation/m3-commercial-cli.md) |
| 长期架构重构的产品回归与独立构建 | [架构验收](validation/architecture-foundation.md) |
| MVP用户验收和各批次原始摘要 | [历史验收正文](archive/validation-history.md) |
| 版本与源码对应 | [交付映射](releases.md) |
| 参考源码的检查边界和分组统计 | [参考实现](../references/README.md) |

当前检查入口与使用方法见[开发说明](dev.md)。实测只覆盖记录中的版本、页面及载荷；契约替身、代码统计和文档校验不等于真实兼容性证明。

T-017新增Mac后端与宿主验收见[Mac交付](macos-delivery.md)、[Frida](frida-backends.md)、[CEF/NW.js](host-validation.md)、[WebKit](webkit-backend.md)；不覆盖原MVP与探针历史证据。

本轮集中[验收与自审](validation/macos-multi-engine.md)。

T-019控制端/设备解耦的[验收与自审](validation/device-boundaries.md)，包括保留的失败和后续验证。

T-021：[Firefox/Gecko实机验证](gecko-validation.md)，独立测试路线与正式CLI支持分别记录。

T-022：[Thunderbird安装与验收](thunderbird-validation.md)，主界面DOM路线和内容页通过，HTML字符串限制与整组partial如实保留。

T-024：[Thunderbird主界面HTML装配路线](validation/thunderbird-html.md)，新路线通过，原innerHTML合同仍partial；正式CLI另行推进。

T-025：[抖音原生Interceptor新路线验证](compatibility/douyin-native-hook.md)，原包前置接入受限；自有进程Hook成功不外推为抖音支持。

T-026：[抖音Objective-C分派Hook新路线](compatibility/douyin-objc-hook.md)，原包内自有测试对象的Hook/恢复通过；不等同于Interceptor或业务方法兼容。

T-027：[抖音Interceptor授权重试](compatibility/douyin-hook-auth-retry.md)：原包两条路线仍未通过，新增外部attach控制成功；用户未见首次重试授权窗口，未修改系统保护。

T-028：[抖音真实宿主方法Hook](compatibility/douyin-host-hook.md)：AtomApplication.sendEvent:真实调用及原实现转发通过；与测试对象、业务逻辑和Interceptor区分。

T-029：[Hook触发原抖音主题预览](archive/T-029.md#t-029)，真实页面紫雾外观可见并保留窗口；Hook触发与既有Web桥接分工明确，CLI Unknown及悬挂主导航处置独立记录。
