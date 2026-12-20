# Sigil 2.8.7 · 章节预览按钮为何不计数

2026-12-20 · [本轮判据](plan.md) · [三次实测和设置摘要](sigil.json) · [前次 XHTML 观测](../t129/sigil.md)

**结论仍为部分通过。** 这份原配置下，Sigil 默认关闭预览主页面的脚本执行。自有 EPUB 的章节页连续六次报告脚本不可用。测试面板和独立按钮的事件回调都未执行。首次失败发生在处理器执行之前，计数值为 0 与按钮标签不变相互印证。未切换设置，也未验证改变偏好后的效果。

| 独立运行 | 选页 | 主要观测 | 恢复 |
| --- | --- | --- | --- |
| 首轮 | 5 点跨 4241 ms，最大间隔 1082 ms | 唯一自有按钮未禁用，中心命中，点击前后根和按钮为同一节点。程序点击返回，但监听器没有记录事件，处理器入口和计数均为 0 | 更新、移除、再次移除正常 |
| 最小控件与指针输入 | 5 点跨 4163 ms，最大间隔 1106 ms | 独立创建的普通 XHTML 按钮也为 0。对已命中的测试按钮发送正常指针输入，按下、抬起命令返回，按钮事件记录为空。700 ms 后入口和计数仍为 0 | 更新、移除、再次移除正常 |
| 只读脚本状态 | 6 点跨 5010 ms，最大间隔 1045 ms | 同一自有章节的六次观察均匹配 `scripting: none`，不匹配 `scripting: enabled` | 无面板提交 |

每次都核实自有文档摘要不变、进程正常退出、监听关闭。点击回调没有观察记录，不能从这个现象推断底层没有产生输入。三个运行的采集器初始状态保留在 `record.status`，复核结论另见 `result`。

## 为什么挂载成功仍不能证明事件可用

独立控制端能执行一次诊断、改变 DOM 并读回样式，不保证页面脚本随后会收到事件。这里的两个不同问题已分开核对。

1. 上轮只认大写 `DIV` 导致样式漏读。本轮按 XHTML 命名空间和本地名定位，两个面板均实测到两个节点、一个可用按钮及预期背景 `rgb(76, 85, 213)`。点击后节点没有被替换。
2. 设备上的 [脚本媒体查询](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/%40media/scripting)报告当前文档不可运行脚本。[Qt 6.10 的 JavascriptEnabled 定义](https://doc.qt.io/qtforpython-6.10/PySide6/QtWebEngineCore/QWebEngineSettings.html)约束主脚本环境。独立按钮对照和未进入事件处理器的结果与这一条件一致。前一次预览没有键盘焦点，未将焦点单独认定为根因。

## 同版本实现和本机条件

- 上游 [Sigil 2.8.7 的预览页面](https://github.com/Sigil-Ebook/Sigil/blob/2.8.7/src/ViewEditors/ViewPreview.cpp#L113-L128)和[预览配置](https://github.com/Sigil-Ebook/Sigil/blob/2.8.7/src/Misc/WebProfileMgr.cpp#L40-L65)均按 `javascriptOn()` 读取值配置主页面。[设置读取函数](https://github.com/Sigil-Ebook/Sigil/blob/2.8.7/src/Misc/SettingsStore.cpp#L306-L310)在键缺失时返回 0。
- 按[设置文件定义](https://github.com/Sigil-Ebook/Sigil/blob/2.8.7/src/sigil_constants.h#L38)和[目录选择规则](https://github.com/Sigil-Ebook/Sigil/blob/2.8.7/src/Misc/Utility.cpp#L100-L112)只读核对。未观察到启动目录覆盖。原配置的 `user_preferences` 节存在，`javascript_on` 键未显式设置。未收录其他设置。
- 只读对照的上游提交为 `8be3aaedde372623be10320263a8042ff18ae2db`。仓库外保留同版本源码，证据中记录文件摘要。未改动用户配置、宿主、验证判据或 Injectra 核心。
