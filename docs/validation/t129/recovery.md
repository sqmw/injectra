# T-129 · 原 46 款 QA 安装的首批回收

2026-12-20 14:30–14:35（UTC+8） · [任务](plan.md) · [逐应用处置](recovery.csv) · [逐次核查与空间读数](recovery.json) · [T-128 安装证据](../t128/distribution.csv) · [原判](../t128/results.csv)

首批仅核对 T-128 新装的 44 款 Cask 和 2 款上游原包，按原产品 ID 去重。原有 38 款和 1 份既有缓存排除在卸载范围外。本文保留首批时点，后续实测产生的变化另计。

| 原批次判定 | 新装数 | 首批卸载 | 首批保留 | 依据 |
| --- | ---: | ---: | ---: | --- |
| 完整通过 | 19 | 17 | 2 | Zen 的严格签名检查异常。VSCodium 默认挂载明确失败，仅独立模式通过。 |
| 部分通过 | 2 | 0 | 2 | Standard Notes、Mattermost 样式不符合预期。 |
| 明确失败 | 1 | 0 | 1 | VS Code 默认挂载失败。 |
| 未验证 | 24 | 0 | 24 | 无完整注入和恢复证据。 |
| 合计 | 46 | 17 | 29 | 全部归属核实，17 款逐个核实已移除，29 款仍在原处。 |

卸载的 17 款为 Obsidian、Bruno、Fluent Reader、GitHub Desktop、calibre、LosslessCut、Floorp、Beekeeper Studio、思源笔记、GDevelop、Simplenote、MQTTX、Chatbox、Zulip、Zettlr、Insomnia 和 DbGate。

## 回收边界

1. 安装前清单和锁定池查重。对照安装日志与摘要、分发包、Cask 回执指向或上游原包回执、QA 路径、文件身份、包标识和实际应用版本。Typora 使用 Ruby Cask。VS Code 和 Discord 的卸载声明包含服务操作，本批不执行。
2. 逐次复算原始记录摘要、目标归属、行为、清理、后续正常退出。卸载前再次核对应用包身份、签名、同名和同包安装、运行与窗口状态，以及可用的最近使用时间。仅处理无待复核异常且停用的测试安装。
3. 16 款使用 [Homebrew 的普通卸载](https://docs.brew.sh/Manpage#uninstall-remove-rm-options-installed_formulainstalled_cask-)，关闭自动移除依赖，未使用强制、清除个人偏好或全局清理。calibre 是直接安装的单一应用包，按[独立应用移除范围](https://support.apple.com/en-us/102610)只删除该包。未清空目录、废纸篓、用户文档、配置、共享依赖、旧缓存或测试材料。
4. 操作结束后检查安装目标、Cask 回执及运行实例。操作日志与时间戳留在仓库外，CSV 和 JSON 保留对账结果、摘要及字节读数。

## 空间测量

移除的包合计占用 12,577,574,912 字节（11.71 GiB，逐包 `du -sk`）。该时间段卷可用量由 30,378,176,512 增至 42,787,938,304 字节，**净增 11.56 GiB**。按每次卸载前后单独采样，窗口净增之和为 10.57 GiB。Bruno 这次卸载期间卷可用量一度减少，已保留负值。卷读数同时包含其他进程和下载的写入、缓存变化与系统回收，不能逐字节归因到应用包。
