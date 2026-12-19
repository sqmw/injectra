# m8-v1 · 输入与环境摘要

[复验清单与判据](README.md) · [T-114 盘点记录](../../archive/T-114.md#t-114) · [D-025](../../DECISIONS.md#d-025)

2026-12-19（UTC+8）在正式复验前锁定。适用范围为 M-008 的 T-115 至 T-118。同一版本只追加独立运行记录。批次定义取 D-025 所在提交，以下文件按原始字节计算 SHA-256。

| 文件 | 对象 | SHA-256 |
| --- | --- | --- |
| [catalog.csv](catalog.csv) | 69 个产品 × 2 端，含未确认项 | `08ff5682c72fd7fa2f0bfc540b221587350af2859559c549ecb07c2d64eeb6e1` |
| [samples.csv](samples.csv) | 51 个主场景，按平台和表内顺序 | `a2015f4bdc8edbb62b571e32854f7dc05bdd578dbff4a1be445f1300462a19f1` |
| [content.csv](content.csv) | A、B 各 4 个文件的摘要 | `5b2eab849266ccb89218a2d735cc4eff580f4d93692c0223b815852a73149116` |
| [README.md](README.md) | 主场景、准入、等待、断言、轮次与分母 | `61f7c40492e3377c92d3bd891c902279fc4368ae4f93633f7602caf6eaa1ac8f` |

## 平台与构建

| 项目 | macOS | 联想 Windows |
| --- | --- | --- |
| 系统 | 26.5.1，Apple Silicon arm64 | 26H2，10.0.26300.10251，x64 |
| Rust / Node.js | 1.93.0 / 24.6.0 | 1.93.0 / 24.6.0 |
| 正式 CLI 构建 | 本机 debug，injectra | 联想机 debug，injectra.exe |
| 二进制 SHA-256 | `fd027024bfcc616c916f527479253434756acc4fbd0ebc1903e1a61aa2d090a5` | `897da4c4650a0be1bb9e7cf0214a0103830f93699add29f047d8da22c1108a08` |

- 选用 [T-107](../m7-webview2-latency.md) 的同源构建，产品源码 `4e280bb93a4b19be8156a2abc4dc59c8371f1296`。盘点起点 `b7502ba` 相比该提交仅有文档变化。`Cargo.lock` SHA-256 为 `377a421d4504930ad2c67f19a34f75416e8eeb05a9f3828cc31af76a434c265a`。
- 本轮重读两端现有二进制摘要，未运行 CLI。联想机沿用 T-107 的 `t107-gPJbt1` 存档，核对 `final-1` 记录。原源码归档 SHA-256 为 `41538066d993499b391cf338a975a14310322a3864c752432bcb043a12b0d0c8`。本地与远端各自核对对应构建，跨平台不要求二进制字节相同。

## 证据与复核

- 本机外部缓存 `runs/t114-AYFld0/` 留存 `mac.json`、`win-m5.json`、`extra.json` 和 `uninstall-filter.json`。双端完整盘点表 `T-114-双端安装核对-v1.csv` 的 SHA-256 为 `1ccb5882973d639ffca6e2cdd87293ed4d02592d92d0b799b767c0a99de786eb`。该表含未入组版本与本地身份字段，按产品 ID 和平台关联仓库台账。
- 同目录 `test-content/A` 和 `test-content/B` 保存 [T-112 自有测试内容](../cross-app-recheck.md)的两版输入，ID 为 `owned.t112`，仅样式颜色不同。运行前逐个核对内容摘要。输入缺失时，须先恢复并核对摘要，不能以其他内容代替。
- 正式运行前重核系统、应用身份与版本、源码、构建、测试内容及授权隔离条件。记录现场引擎版本，区分应用与内嵌组件。发现版本漂移时保留原分母与差异，未执行项记未验证。不得直接覆盖原输入或降级用户安装。需要调整测量条件时按[版本与复审规则](README.md#contract)另立版本，补测使用新运行 ID。
