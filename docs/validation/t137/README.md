# 普通发行版的外部接入路径 · T-137

2026-12-21 · [预选与补查](plan.md) · [接口声明](interfaces.json) · [Typora 实测](typora.json) · [增量](results.json) · [交互矩阵](report.html) · [CSV](matrix.csv) · [任务](../../TODO.md#t-137)

**发现了一条无需另装插件的候选路径，但没有验证出跨普通版通用的页面执行接口。** DEVONthink 4.5 的正式包自带按窗口执行网页脚本的命令。Typora 能从外部读回测试文字，未找到同类脚本命令。两个 Tauri 应用没有查到公开脚本字典声明。四款均未向页面提交 Injectra 控件。

## 能通用到哪一步

| 已有能力 | 本轮证据 | 能解决的问题与边界 |
| --- | --- | --- |
| macOS 辅助功能 | Typora 普通版实机读回自有标记，另两款 Tauri 的[上轮记录](../t136/README.md)只证实网页区域 | 可用于宿主、文档、标准控件定位及独立读回。没有得到执行任意页面代码或创建 DOM 的能力 |
| 应用自带的 macOS 脚本命令 | DEVONthink 4.5 的字典声明窗口执行和文本结果，Typora 的 13 个标准命令没有该能力 | 能共用系统自动化机制，具体命令、作用范围和返回值按产品核实。只有窗口定位时还需核对当前内容 |
| Safari 开发工具 | [Apple 的检查窗口](https://developer.apple.com/documentation/safari-developer-tools/inspect-apps-and-devices)可显示已开放检查的内容。[Typora 官方](https://support.typora.io/Debug-Themes/)说明了此入口 | 本机 Safari 未运行。为避免恢复个人会话未启动，开发菜单状态未知，无菜单实测结论。Safari 自身字典声明的文档或标签只证明 Safari 的命令范围 |
| Safari 的自动化和扩展 | [Safari WebDriver](https://developer.apple.com/documentation/webkit/about-webdriver-for-safari)使用单独的自动化窗口。[WebKit 扩展控制器](https://developer.apple.com/documentation/webkit/wkwebextensioncontroller)由应用关联到 Web 视图 | 没有依据将二者当作外部接管另一款普通版已有页面的通用接口。未安装扩展或更改设置 |
| 产品已内置的公开自动化 | [cmux 历史 SDK 对照](../t130/cmux.md)在正式发行版自有页验证了控件全周期 | 证明现成产品接口可以承载面板。不证明其他宿主提供同类接口，也不计为正式 CLI 通过 |

macOS 的应用脚本和网页脚本处于不同的执行环境。[Apple 脚本术语说明](https://developer.apple.com/library/archive/documentation/LanguagesUtilities/Conceptual/MacAutomationScriptingGuide/AboutScriptingTerminology.html)解释了应用可公开哪些命令。允许用户以 JavaScript 编写自动化脚本，本身不能证明能在应用的网页里执行。判断时分别检查目标范围、页面执行能力、回执和当前授权。

## 普通版逐项记录

| 产品 | 核对方式 | 结论 |
| --- | --- | --- |
| M007 Typora 1.14.18（7793） | 系统字典导出成功、原配置打开无脚本 Markdown、独立读取测试标记 | 具备文档自动化声明。未见页面执行命令；仅标记读回成功 |
| M004 Readest 0.12.26 | 签名和原包公开元数据 | 未声明 OSAScriptingDefinition、NSAppleScriptEnabled，资源检查未见标准脚本字典。本轮未启动 |
| M031 Hoppscotch 26.11.1 | 同上 | 同样未发现公开字典。本轮未启动，没有据此排除其他厂商接口 |
| N146 DEVONthink 4.5 | [厂商原包](https://download.devontechnologies.com/download/devonthink/4.5/DEVONthink.app.zip)、T-128 渠道摘要、签名、公证评估和随包字典 | 公开声明成立。用户选择保留试用期，未安装、启动、申请自动化权限或执行命令 |

**为何增加 N146。** [旧版厂商手册](https://download.devontechnologies.com/download/devonthink/3.8.2/DEVONthink.help/Contents/Resources/pgs/automation.html)提供了明确的非浏览器路径。当前包的 `DEVONthink.sdef` 第 1871–1884 行仍声明 `do JavaScript`，输入文本，可指定窗口，结果为文本或空值。文档窗口和主窗口是该窗口类型的子类。没有直接指定文档或标签的参数。仅凭字典不能断言当前页面可以执行，也不能将空值直接判为成功。其主程序链接 WebKit，未实测当前渲染引擎。开发方说明[首次启动即开始试用](https://discourse.devontechnologies.com/t/dt4-beta-to-dt4-release-and-trial-options/84130)，本轮只核对解包文件。

**字典读取也可能有副作用。** Typora 检查前未运行。系统字典导出期间出现同一包的非活跃实例，启动时间落在导出时间窗内。时间相关性不证明因果。两次初始检查均因此在打开文档之前停止。确认无窗口后正常退出，复核签名。随后对 Safari、Readest、Hoppscotch、DEVONthink 只读现有包资源，不调用可能启动应用的导出工具。Safari 的公开字典用作声明对照，不增加浏览器样本。

## Typora 的独立读回与复核

三轮都先核实程序身份、空闲和自有文件摘要，测试文件仅有自有文字。只在文档标识唯一匹配时查该窗口内的网页区域。三轮均未操作选区或点击，正常退出后签名通过，测试文件摘要前后一致。

| 轮次 | 结果 | 限制 |
| --- | --- | --- |
| 首轮 | 8 点均未满足单窗口且精确匹配文档的组合条件 | 未分项记录，无法确定是哪一项未满足 |
| 复查 | 19 点中 9 点在同一网页区域的文本区和静态文字都精确匹配标记。连续 3 点跨 1148 毫秒，另 6 点跨 2581 毫秒 | 两段之间有 5 个缺测点。9 个匹配点均有第二窗口，未操作该窗口。选区显示可读写，未执行写入 |
| 返回码补查 | 24 次窗口查询全部成功，2 次返回两个窗口，22 次返回空集合。第 2 点精确读回标记 | 文档没有焦点。只能确认本轮确实能成功返回空列表，不能倒推复查中的空值，更不能直接判为窗口关闭或崩溃 |

复查相邻采样最大间隔 1413 毫秒，相邻有效标记之间最大间隔 3082 毫秒。1.5 秒仅记录质量。两段不能合并的依据是中间目标失去确认，最长连续段未跨 4 秒。T-136 的 5 点是文档窗口与网页区域的观察，本轮要求额外匹配自有文字，二者不互相覆盖。没有页面动作、计算样式、点击、更新和双移除证据。

## 方案判断与复验条件

可复用部分是**能力判定、目标核对、结果检查与恢复**。通用流程先区分能否定位文档、能否对已授权页面执行、是否有可用返回值。只有前一项时仅记录观测。仅有字典声明时不投送，也不自动申请权限。现阶段不建议把仅用于协作构建的 WebDriver 作为普通版默认方案。

若未来已有可用许可、已获准的系统自动化权限和独立自有测试窗口，N146 有进一步验证价值。验收先用无脚本自有页核实唯一标记、窗口与当前内容稳定，确认动作可独立读回。再核对自有面板挂载、样式、点击、同 ID 更新、两次移除、文档恢复和独立重启。发生窗口切换或回执不明时停止，不能把“命令已发送”当成通过。正式 CLI、其他客户端与界面自动化仍分列。此前没有证明该入口可跨产品复用。

## 统计与保留

[原 106 款](../t136/README.md)的正式判定全部保留，仍为 59 款启动、41 款正式提交、35 完整、4 部分、2 明确失败、65 未验证。新增 1 款静态对照后共 **107 款，66 未验证**，其余数字不变。普通版 WebKit 仍为 0 款正式完整通过。交互报告支持切回原 106 款。

保留原有应用及新对照包和解包检查材料，未安装、卸载或清理历史资料。N146 压缩包 107,964,702 字节，解包占用 228,476 KiB。原件相对仓库外 Injectra 缓存 `runs/t137-Wb7Nji/qa/` 定位。运行 `node --test tests/validation/macos-public-interfaces.test.mjs` 可离线复算。
