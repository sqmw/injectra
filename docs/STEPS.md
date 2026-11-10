# 执行步骤

活跃块：1。任务状态见[TODO](TODO.md)。

<a id="t-017"></a>
## T-017 关闭入口

[macOS多引擎执行与验收](archive/T-017.md#t-017)。

历史：[T-008](archive/T-008.md#t-008) · [T-002](archive/T-002.md#t-002)。

<a id="t-019"></a>
## T-019 关闭入口

[控制端与目标设备边界解耦](archive/T-019.md#t-019)。

<a id="t-032"></a>
## T-032 @v1

[任务](TODO.md#t-032)；/root、single-writer；2026-11-11核对基线8c041ce。用户已确认Windows实施计划。

### 1. 环境与构建快照

```tracking-step
{
  "id": "T-032/S-001",
  "name": "环境与构建快照",
  "task_id": "T-032",
  "task_version": "v1",
  "number": 1,
  "status": "进行中",
  "evidence": [
    "MSVC BuildTools17.14.45/SDK10.0.26100安装完整且无需重启；专用Rust1.93.0、Node24.6.0、uv0.10.0、Python3.13.12已核验。",
    "Mac基础回归与Windows PowerShell语法检查通过；当前建立固定提交快照，Windows构建/交互桌面验收待执行。",
    "固定提交13f73f0的Windows快照与SHA256已核验；锁定Node/Electron/Frida依赖已安装。Windows16项Web/HTML/WK宿主单测、文档/架构/Rust格式检查通过。",
    "Cargo本地构建被Smart App Control阻止，OS4551、CodeIntegrity3077/3033与proc-macro2 build脚本对应；不改系统保护，已请求用户决定。桌面探针尚未启动worker，调度诊断补强中。",
    "直接Node worker完整回执通过：Session1、命令exit0；单次任务已清理。原PowerShell启动失败历史独立保留。"
  ]
}
```

### 2. Chromium与Windows嵌入宿主

```tracking-step
{
  "id": "T-032/S-002",
  "name": "Chromium与Windows嵌入宿主",
  "task_id": "T-032",
  "task_version": "v1",
  "number": 2,
  "status": "未开始",
  "evidence": []
}
```

### 3. Gadget与原生宿主Hook

```tracking-step
{
  "id": "T-032/S-003",
  "name": "Gadget与原生宿主Hook",
  "task_id": "T-032",
  "task_version": "v1",
  "number": 3,
  "status": "未开始",
  "evidence": []
}
```

### 4. Gecko与Windows WebKit

```tracking-step
{
  "id": "T-032/S-004",
  "name": "Gecko与Windows WebKit",
  "task_id": "T-032",
  "task_version": "v1",
  "number": 4,
  "status": "进行中",
  "evidence": [
    "Firefox160.0与Thunderbird159.0 Windows官方包SHA512/签名通过，解包到仓库外；开始复用Mac测试合同适配Windows宿主与进程归属。"
  ]
}
```

### 5. 两端回归、审查与交付

```tracking-step
{
  "id": "T-032/S-005",
  "name": "两端回归、审查与交付",
  "task_id": "T-032",
  "task_version": "v1",
  "number": 5,
  "status": "未开始",
  "evidence": []
}
```

```tracking-execution
{
  "id": "T-032/E-001",
  "name": "Windows 环境、适配与分引擎验收",
  "task_id": "T-032",
  "task_version": "v1",
  "status": "running",
  "authorization": "用户已确认完整计划及Windows原生MSVC/SDK安装，并明确Implement the plan。",
  "scope": "以Mac8c041ce为基线，在CHINAMI Windows11 x64验证Chromium/CDP、Electron/CDP与Gadget、CEF/NW.js、WebView2、Windows WebKit、Firefox/Thunderbird及等价原生/宿主Hook；补必要Windows正式路线适配，保留现有crate/core/Web契约。MSVC/SDK与专用工具环境已获用户选择；Mac源为唯一编辑入口，Windows使用固定提交构建快照。无手机/Linux/Windows ARM64/Intel Mac/Qt专项，不改系统保护，不操作Mac保留预览，不自动推送。",
  "steps": [
    "T-032/S-001",
    "T-032/S-002",
    "T-032/S-003",
    "T-032/S-004",
    "T-032/S-005"
  ],
  "evidence": [
    "Mac main/本工作树基线8c041ce，初始干净；规划阶段make check/test-frida通过；Firefox15项、Thunderbird装配V2 37项及Hook原始结果存在。",
    "Windows CHINAMI-5HKG9HU、Windows11 28120、i9-13900HX/x64；Chrome/Edge/WebView2存在；MSVC/SDK/Rust未发现。控制进程Session0、用户桌面Session1；C/D空闲约100/194GiB。",
    "Windows工具环境已按授权准备；第一次下载执行合并命令被自动审核拒绝，分离官方签名核验后安装正常执行。新增入口与测试平台路径通过Mac回归/Windows解析，正式Windows验证尚在推进。",
    "13f73f0构建快照已落地；原生构建受SAC强制策略阻止。Windows16项非原生单测/文档/架构/格式通过；桌面探针失败保留，无引擎实测通过。"
  ],
  "stop_reason": ""
}
```
