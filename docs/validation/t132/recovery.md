# T-132 · 来源、启动条件与回收

[实测汇总](README.md) · [起点与安装](installs.json) · [来源复查](screening.json) · [只读核验](preflight.json) · [期末逐项对账](recovery.json)

## 安装前与安装后

2026-12-20 盘点时，T-131 之后没有新提交。33 个原 QA 包的标识、版本与历史记录一致，均未在用。上次已通过且符合回收条件的安装已处理。核对了 11 个上游发布标签，均与对应的旧记录相同。另有群晖新版本，进行了只读分发核查，没有替换旧安装。

在原有可用入口不足时，按本机可测性和场景补选桌面编辑器、教学软件及思维导图产品。已有 OBS 可能涉及采集、场景或权限状态，未改设置以建立测试页。[Google Web Designer](https://webdesigner.withgoogle.com/) 的正常下载需要业务用途及条款确认，未代选。二者均不作为本轮新增实测。未重复添加普通浏览器自有 HTML 页或新的 Electron 对照。

| 新装普通发行版 | 来源及身份核对 | 操作后处置 |
| --- | --- | --- |
| N142 · [PageEdit](https://github.com/Sigil-Ebook/PageEdit/releases/tag/2.7.6) | 上游 2.7.6 arm64 摘要匹配。包内两个版本字段为空，首轮身份预检暂停。复核签名、公证、标识和原件、在盘主程序摘要一致后才启动 | 交互未通过，保留 |
| N143 · [Brackets](https://github.com/brackets-cont/brackets/releases/tag/v2.2.0) | 上游 [2.2.1 仅为 Windows 补丁](https://github.com/brackets-cont/brackets/releases/tag/v2.2.1)，本轮取 Mac 2.2.0 原件。无上游对照摘要，保留实际 SHA-256。外壳 1.14.2，内含编辑器 2.2.0-0、配置 2.2.0-17942。复核发布者、签名、公证及主程序一致 | 正式 apply 失败，保留 |
| N144 · [OpenBoard](https://github.com/OpenBoard-org/OpenBoard/releases/tag/v1.7.7) | 官方 1.7.7 与锁定下载摘要一致，原包与在盘签名和系统执行评估通过 | 行为通过，包内资源异常，保留且未再启动 |
| N145 · [EdrawMind](https://formulae.brew.sh/cask/edrawmind) | 官方下载摘要与锁定的 Cask 一致。分发标注 13.0.16，原包与在盘显示 12.2.5，构建 1204 | 入口和版本存疑，未启动，保留 |

## OpenBoard 的应用包异常

首次安装时普通包核验通过。两轮结束并完成正式回执归档后，卸载前严格与常规签名复核均失败。没有继续执行卸载、重启、修复、重签或调整安全设置。

[独立镜像比对](openboard-audit.json)将同一已验证的原始 DMG 只读挂载。原件严格签名检查通过，原件与在盘各 2823 个普通文件或符号链接，仅 `Contents/Resources/etc/OpenBoard.config` 不同。主程序摘要和安装时文件身份未变。配置相较原件多 12 个键，另有一个搜索引擎地址键的原始表示发生变化。没有把配置值或用户路径写入证据。

变更时间为本机 17:38:28，处于首轮启动之后、17:39:56 首次面板准备之前。上游同版本 [UBSettings::getAppSettings](https://github.com/OpenBoard-org/OpenBoard/blob/v1.7.7/src/core/UBSettings.cpp#L156-L173) 使用应用资源中的配置文件，[取值时会写入缺失的默认值](https://github.com/OpenBoard-org/OpenBoard/blob/v1.7.7/src/core/UBSettings.cpp#L503-L523)。这与启动期间补入缺省键的现象一致。未采集进程级文件写入追踪，不能把每一项变化归因到同一写入者。面板恢复仅覆盖页面、文档、进程和监听，包完整性单独判定。

## 磁盘账

原 33 个包和新增 4 个包均在盘。四个新包约 2.64 GiB，期末 QA 目录 37 个包，包含上轮留存的一个独立安装启动器。新增应用均已退出，只有 OpenBoard 的包签名复核出现异常。**本轮没有满足全部卸载条件的应用，实际卸载 0 款，回收 0 字节。** 未清除个人资料、用户设置、共享依赖、安装器、缓存、旧证据或本轮诊断材料。

盘点时卷可用量约 26.79 GiB，最后核查约 20.42 GiB，净减少约 6.37 GiB。卷读数包括下载、展开、用户系统其他读写及缓存活动，并非应用包大小之和。安装卷均已卸载。
