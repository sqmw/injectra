# 决策记录

<a id="d-007"></a>
## D-007 · 插件库与注入器职责隔离

```tracking-decision
{
  "id": "D-007",
  "date": "2026-11-05",
  "status": "accepted",
  "conclusion": "所有实际插件、示例插件与可交付Bundle统一归web-ui-plugins；Injectra仅保留注入核心、接入参考和最小临时测试数据，不持有插件副本；人工验证显式读取外部manifest，核心回归不得依赖插件库。",
  "trigger": "用户明确要求插件集中到指定库、旧位置删除、当前项目不得混入插件。",
  "context": "T-016@v1；Injectra基线722c4f3，插件库d9f58c0，论文旧项目20e6fe0；迁入前均干净，无冻结。",
  "affects": [
    "插件源码归属",
    "examples及参考payload移出",
    "测试输入和参考验证入口",
    "统一插件catalog"
  ],
  "alternatives": [
    "继续维护外部论文项目索引：不满足统一存放",
    "在核心库保留插件样例或副本：混淆职责",
    "核心测试直接依赖外部插件：破坏核心独立回归"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

D-006参考归档边界补充：接入、桥接与验证工具可以保留，可交付面板插件移出；其共享单一来源、默认构建隔离和历史证据规则继续有效。插件搬迁采用先核对后删除，原Git历史保留在仓库外缓存；回退需协调插件库与核心两个提交，不能恢复为长期双份源码。

<a id="d-006"></a>
## D-006 · 在主仓库归档按软件组织的参考源码

```tracking-decision
{
  "id": "D-006",
  "date": "2026-11-04",
  "status": "accepted",
  "conclusion": "按用户确认，将软件注入参考源码与启动样例归档到references/apps，共享Electron/V8桥接、Web程序生成器和CDP调用入口只保留一份；与产品workspace、默认代码测试及发布隔离。按共享/应用专属/验证辅助统计源码，维护工具另列，不将某软件案例直接作为专用产品后端。",
  "trigger": "用户提出主worktree保存每款软件实现以便参考统计，确认目录方案并明确要求合入后提交。",
  "context": "T-013@v1；main基线caa6039。D-005此前只采纳结论，本次是新的源码参考归档授权；原独立Probe及其历史提交保留。",
  "affects": ["references参考源码导航", "软件案例元数据与统计口径", "可选的独立离线检查"],
  "alternatives": [
    "只在外部Probe保存代码：主仓库无法直接浏览/统计参考实现",
    "整体合入产品后端：用户当前只要求参考归档，且跨应用/ABI支持未完成",
    "每款软件复制CDP/共享Web或V8桥接：重复实现和统计，违反单一来源边界",
    "带入原始日志/profile/token/二进制：不属于参考源码，运行数据继续仓库外保存"
  ],
  "commit": "本条所在main提交",
  "supersedes": []
}
```

参考源码不等于产品交付；历史实机结果仍绑定原版本/提交/run。迁移版只做静态与离线检查，不回填旧兼容性结论。正式后端将来如实施，另按现有执行域合同实现与验收。目录与统计入口见[references](../references/README.md)。

<a id="d-005"></a>
## D-005 · 采纳抖音非 CDP 阶段性实测结论

```tracking-decision
{
  "id": "D-005",
  "date": "2026-11-04",
  "status": "accepted",
  "conclusion": "按用户确认，将独立探针622fe2e的抖音8.7.0非CDP真实页面注入成功采纳为阶段性成果：Gadget启动接入、原V8/Node及Electron页面API可复用共享Web程序。main本轮只接收结论和脱敏证据，产品仍只有CDP后端；不将探针整体迁入产品或承诺所有目标兼容。",
  "trigger": "用户明确确认“这里是成功了”，要求整理抖音结果提交main并记录阶段性成功。",
  "context": "T-012@v1；main基线0e32671；Probe代码源622fe2e94e10164a083c36e34ff1ae3fdfedbc99。原7.9直接attach失败、8.7成功、版本漂移和后续复验失败分别保留。",
  "affects": ["非CDP接入路线证据", "验证导航", "后续Web后端实现参考"],
  "alternatives": [
    "将外部attach拒绝当作所有原生路线失败：启动期Gadget已有成功证据",
    "把Gadget通信或Node回执当页面成功：必须有真实页面及实际效果",
    "整体合入Probe作为生产后端：缺少产品级资源、ABI及跨目标验收，本轮不实施",
    "合并7.9失败与8.7成功统计或改写旧run：不是同版本对照，也不重算旧CDP普查"
  ],
  "commit": "本条所在main提交",
  "supersedes": []
}
```

这是用户授权后的新结论采纳事件，原探针archive终态及提交不改写；参考代码仍保留在独立仓库。D-003当前产品责任和D-004执行域边界继续生效。正式后端若后续实施，在main按契约重新实现与验证；本次文档提交可独立撤销，不改变运行中的应用或缓存数据。实测边界见[抖音Gadget报告](compatibility/douyin-gadget.md)。

<a id="d-004"></a>
## D-004 · 长期注入基础与执行域隔离

```tracking-decision
{
  "id": "D-004",
  "date": "2026-11-03",
  "status": "accepted",
  "conclusion": "长期扩展边界现在建立：公共core去Web化，Web/native分域，application注入后端，系统与宿主分离；本轮迁移现有CDP并验证原生契约，不实现真实原生后端。",
  "trigger": "用户否定以暂时目标推迟架构边界，选定骨架与契约验证并明确批准实施完整计划。",
  "context": "T-008@v1；起始990967b；无冻结基线；D-003当前runtime产品边界继续有效。",
  "affects": [
    "core/Web/native/application契约",
    "适配器和宿主依赖",
    "架构与验证入口"
  ],
  "alternatives": [
    "等原生后端到来再消除核心Web假设：用户明确不接受",
    "所有后端共用万能evaluate或内存方法：执行语义不相同",
    "本轮实现真实Frida/内存注入：超出选定范围"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

术语映射：原Engine/Session/Target迁为WebBackend/WebSession/WebTarget；原payload职责归入web；通用目标身份为TargetRef。当前CLI与manifest v1保持兼容；内部Rust API允许迁移。分步提交回退；不覆盖MVP或已有实测证据。

<a id="d-003"></a>
## D-003 · runtime 注入工具定位与责任边界

```tracking-decision
{
  "id": "D-003",
  "date": "2026-11-02",
  "status": "accepted",
  "conclusion": "Injectra当前定位为代码注入工具／核心，仅交付runtime接入、精确目标注入和结果反馈；使用者负责载荷及应用界面适配。pre-runtime、管理平台、Agent、自动恢复与任意JS撤销不属当前交付；既有remove及清理接口作为实现事实保留。",
  "trigger": "用户批注纠正将注入工具扩张为定制效果管理平台的理解，并提供定位图片、要求更新文档。",
  "context": "T-005@v1；MVP已验收，本次校准产品责任，不修改源码或历史证据。",
  "affects": ["当前产品定位", "后续需求与验收", "README及需求、架构、使用说明"],
  "alternatives": [
    "为每个应用维护控件、选择器与重渲染兼容：用户明确归属载荷作者",
    "默认下一阶段增加生命周期管理或回滚系统：超出当前注入目标",
    "将Hook或pre-runtime直接纳入本轮实现：图片仅提供方向及验收原则，无此实现授权"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

术语归一：README的“可插拔个性化工具”改为“代码注入工具／核心”；代码地图的“Web生命周期”改为“共享注入执行”，仅纠正文档职责描述，不重命名代码。D-001/D-002的首发、共享代码及既有CLI实现边界继续有效，本条补充产品责任、不撤销既有接口。回退可独立恢复本次文档提交；既有发布及验收记录保留。

<a id="d-001"></a>
## D-001 · 首发范围与共享代码边界

```tracking-decision
{
  "id": "D-001",
  "date": "2026-10-31",
  "status": "accepted",
  "conclusion": "首个 MVP 限于 macOS + Electron；共享 Web 注入代码保持单一来源，平台、宿主与应用差异隔离。具体语言与注入机制未决。",
  "trigger": "用户要求初始化多平台、多体系项目并明确 MVP 范围与可插拔架构要求。",
  "context": "T-001；空仓库；分享需求正文尚未读取成功。",
  "affects": ["T-001", "后续 MVP 任务与架构设计"],
  "alternatives": ["为每个平台复制 Web 逻辑：不符合用户要求", "同时实现全部平台：超出首发范围"],
  "commit": "本条所在提交",
  "supersedes": []
}
```

来源：[需求证据](requirements.md)。候选模式及接口见[架构边界](architecture/boundaries.md)。
回退/演进：本次仅创建仓库与文档，无目标应用副作用；后续需求改变本决策时建立替代 Decision，保留原提交和证据。

<a id="d-002"></a>
## D-002 · CLI核心与适配边界

```tracking-decision
{
  "id": "D-002",
  "date": "2026-10-31",
  "status": "accepted",
  "conclusion": "在D-001首发/共享边界内采用Rust CLI、CDP本地运行时适配、独立共享Web载荷；仅实现显式页面发现、apply/remove及只读macOS启动规划。",
  "trigger": "已读取分享正文；用户明确MVP无需图形界面，先做好核心。",
  "context": "T-002@v1。D-001的语言/机制开放项在此收敛，其首发和隔离约束继续有效。",
  "affects": [
    "T-002",
    "workspace crate边界",
    "CLI与Bundle合同"
  ],
  "alternatives": [
    "完整GUI/管理平台：不是当前核心",
    "直接改ASAR或原生Hook：非必要且增加修改/恢复风险",
    "Node CLI：反馈更快，但本项目选择Rust承担未来原生接入与无Node运行时分发，接受编译成本"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

接口与限制见[架构](architecture/boundaries.md)。成本：Rust工具链与测试用Node并存；当前仅一个运行时实现，不承诺零成本新增引擎。恢复：停止CLI不撤销已注入页面内容，使用remove执行受管理清理；源码按独立提交回退，保留历史测试证据。

<a id="d-008"></a>
## D-008 · macOS多引擎正式接入

```tracking-decision
{
  "id": "D-008",
  "date": "2026-11-10",
  "status": "accepted",
  "conclusion": "Mac优先，Chromium+WebKit、主页面；在现有分层新增并列后端和共享Frida通信，CLI统一入口，Python/Frida作为锁定可选依赖。公共契约或职责变更另行与用户讨论。",
  "trigger": "用户纠正按软件数衡量进展，确认Mac先完成、结构变化须讨论，并逐项批准计划后要求实施。",
  "context": "T-017@v1，基线62c1676；既有MVP和探针历史证据保留，不改写D-005/D-006当时的交付范围。",
  "affects": [
    "macOS后端交付",
    "CLI显式后端选择",
    "可选依赖与统一验收"
  ],
  "alternatives": [
    "先推进Windows/Gecko：不在本阶段",
    "仅验证探针：用户要求统一正式工具",
    "立即纯Rust绑定：用户选择复用Python/Frida"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

<a id="d-009"></a>
## D-009 · 控制端与目标设备边界解耦

```tracking-decision
{
  "id": "D-009",
  "date": "2026-11-10",
  "status": "accepted",
  "conclusion": "保留现有crate及core/Web公开契约，在Frida内部区分控制端执行、目标身份provider与传输connector；会话v2分域，v1只读兼容；Frida页面ID绑定设备/进程/路由；WK执行使用独立宿主发现/调度接口。当前不实现手机端。",
  "trigger": "用户要求review并解决控制端与目标设备未充分分开的问题，为不同于桌面的手机实现保留入口。",
  "context": "T-019@v1；输入74844e7；用户要求保持当前结构，内部解耦沿用既有边界，不增加公开分层或移动端功能。",
  "affects": [
    "Frida内部接口与会话描述",
    "目标身份和页面作用域",
    "WK宿主适配",
    "扩展验收边界"
  ],
  "alternatives": [
    "把控制端OS/PID检查复用为任意目标检查：无法区分远端设备",
    "现在实现手机或USB/ADB：超出当前授权",
    "把设备管理写入core/Web或新增crate：当前内部接口足够，无需改变公开结构",
    "接受旧未限定页面ID：有跨会话误选风险"
  ],
  "commit": "本条所在提交；会话/目标分离前置24ca687",
  "supersedes": []
}
```

[接口与支持范围](architecture/device-boundaries.md) · [验证与恢复](validation/device-boundaries.md)。设备/provider、连接器及宿主profile分别注册；未知实现明确Unsupported，禁止回退本机。旧页面ID重新发现；测试接口不作手机支持声明。

<a id="d-010"></a>
## D-010 · 适配复用与32方案插件化阈值

```tracking-decision
{
  "id": "D-010",
  "date": "2026-11-11",
  "status": "accepted",
  "conclusion": "注入实现按协议/宿主及实际ABI差异复用，应用专有接入例外隔离为适配策略；用户确定适配方案插件化阈值32，新增第33个正式独立方案前完成独立适配包注册/装配，避免继续扩展核心或CLI分发分支。",
  "trigger": "用户担忧每个app单独维护注入实现不可持续，澄清阈值按适配方案泛指并将16改为32。",
  "context": "T-030@v1，基线4309418；当前正式Web后端按契约静态crate装配，T-029为Hook触发既有页面桥接的专用预览。",
  "affects": [
    "适配方案计数与扩展准入",
    "平台/宿主/应用例外边界",
    "后续插件装配验收"
  ],
  "alternatives": [
    "每个应用复制完整注入实现：重复维护，无法随应用规模持续扩展",
    "仅把独立应用脚本移到插件目录：改变存放方式不能消除重复适配",
    "把32解释为应用上限或文件/crate数：不符合用户的方案计数要求",
    "本轮立即实现动态ABI/插件市场：本轮为边界确认，具体实现方案尚未选择"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[计数、现状与验收](architecture/boundaries.md) · [用户边界](requirements.md)。此决策补充未来扩展约束，不覆盖既有试验或静态装配历史；变更阈值或插件化验收需另行记录用户决策。

<a id="d-011"></a>
## D-011 · macOS仅考虑Apple Silicon硬件

```tracking-decision
{
  "id": "D-011",
  "date": "2026-11-11",
  "status": "accepted",
  "conclusion": "macOS硬件支持及后续验证范围仅Apple Silicon，排除Intel Mac；历史未验证Intel记录保留，不继续作为待补项。硬件范围不自动扩张或变更Rosetta/x86_64目标支持声明。",
  "trigger": "用户明确mac不考虑Intel芯片，要求回到先前真实应用列表查看未验证项。",
  "context": "T-031@v1；基线35eb610；当前实机证据来自arm64主机。",
  "affects": [
    "macOS硬件支持范围",
    "后续验证清单",
    "README与需求入口"
  ],
  "alternatives": [
    "继续列Intel硬件为验证缺口：与用户范围决定冲突",
    "改写历史未验证证据或删除架构代码：非本轮要求",
    "将Intel硬件与Apple Silicon上的x86_64进程混为一谈：混淆设备与目标架构"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[范围](requirements.md) · [原应用清单](compatibility/current-matrix.md)；本次仅确定硬件范围，未修改构建目标或真实后端实现。

<a id="d-012"></a>
## D-012 · 通用注入与轻量dev模式范围校准

```tracking-decision
{
  "id": "D-012",
  "date": "2026-11-12",
  "status": "accepted",
  "conclusion": "当前方向为通用注入核心与pre-runtime dev加载模式：一次准备小型入口，现有编辑器修改外置增量，真实App查看效果，必要重载/重启但普通修改免重打包。工作台、内置编辑器、文件管理和完整工作区系统退出当前范围；保留增量文件/版本/执行回执等必要来源信息。",
  "trigger": "用户明确指出工作台过度工程化，并要求先全面更新文档。",
  "context": "T-040由v1通用注入与增量开发平台 v1升级为v2通用注入核心与 pre-runtime dev 模式；T-041仅负责文档校准。",
  "affects": [
    "产品边界与文档导航",
    "T-040名称/定义版本与旧执行退役",
    "pre-runtime开发反馈流程及来源边界",
    "工作台/工作区留存实现的状态标识"
  ],
  "alternatives": [
    "继续完整Web工作台：超出用户澄清范围",
    "独立浏览器模拟App：不符合真实App查看效果的要求",
    "因收敛文档直接删除已有代码：未获此授权",
    "按品牌继续复制接入脚本：不满足通用注入目标"
  ],
  "commit": "本条所在文档提交",
  "supersedes": []
}
```

[当前边界](architecture/dev-mode.md) · [T-040旧版记录](archive/T-040.md#t-040)。补充既有长期边界，不改写D-003/D-004/D-010及已取得的实测/tag证据。

<a id="d-013"></a>
## D-013 · CLI收敛与平台化代码删减

```tracking-decision
{
  "id": "D-013",
  "date": "2026-11-12",
  "status": "accepted",
  "conclusion": "仅提供CLI，runtime与pre-runtime分路；选择性删除Studio/前端/完整workspace，保留通用准备器、Bootstrap和最小增量来源/执行正确性。页面保存直接应用，暂不做用户startup、导出、自动重启。",
  "trigger": "用户明确批准Injectra CLI路线收敛与平台化代码删减计划。",
  "context": "T-040 v3接续v1退役与v2文档范围；4cf736e为对照，不整段git revert。",
  "affects": [
    "CLI",
    "准备器和Bootstrap",
    "平台模块删除",
    "构建与验证"
  ],
  "alternatives": [
    "恢复工作台：用户明确排除",
    "整段回退：会丢失有效通道及正确性改进",
    "只改文档：达不到获批闭环"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

补充D-012；其文档阶段事实保留，本轮按后续明确授权删除代码。[当前范围](architecture/dev-mode.md)。

<a id="d-014"></a>
## D-014 · 原宿主主模块委托

```tracking-decision
{
  "id": "D-014",
  "date": "2026-11-12",
  "status": "accepted",
  "conclusion": "准备入口按布局选择cjs-insert或main-delegate；嵌套/不透明CJS入口字节保留，shim通过宿主Module._load(original,null,true)建立原主模块身份。Electron框架按元数据识别，拒绝品牌名称分支。",
  "trigger": "用户指出QQ既有成功路线，T040的Unsupported只是准备器覆盖不足。",
  "context": "T042对照旧QQ成功包装器，发现嵌套ASAR与框架文件名假设；采用保持身份的通用委托而非普通require。",
  "affects": [
    "preparation入口探测/资源准备",
    "框架身份识别",
    "兼容性与验证记录"
  ],
  "alternatives": [
    "将QQ永久列为不支持：与旧成功证据矛盾",
    "按品牌写专用包装器：违背通用目标",
    "普通require原入口：不保持主模块身份",
    "解密改写原载荷：无必要且增加风险"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

补充D-013的准备器覆盖；保留旧Unsupported证据。[验证](validation/qq-cli-dev.md)。

<a id="d-015"></a>
## D-015 · 第二个里程碑核心引擎边界与渐进路线

```tracking-decision
{
  "id": "D-015",
  "date": "2026-11-25",
  "status": "accepted",
  "conclusion": "第二个里程碑（M-002）锁定Injectra为通用底层注入引擎/SDK与一等公民CLI，按“CLI机器契约→只读应用诊断与非CDP会话收敛→Web桌面架构调研与跨平台正式化→共享Runtime策略容错”四阶段渐进推进；runtime与pre-runtime按宿主控制层互补分工，重度加壳/原生二进制补丁明确Unsupported，iframe子帧与上层MCP/托管runner暂不纳入核心。",
  "trigger": "2026-11-24/25用户核对通用能力缺口后明确以底层注入引擎/SDK和CLI为核心目标，拒绝补丁式推进并确认将四阶段路线作为第二个里程碑落文档。",
  "context": "承接D-003/D-004/D-010/D-012/D-013/D-014及论文发布后基线36306eb；不推翻既有核心分层与已验证边界。",
  "affects": [
    "M-002里程碑范围与阶段顺序",
    "CLI机器可读错误与只读观测契约",
    "跨平台宿主诊断、准备器与非CDP会话收口",
    "重加壳排除与iframe延后边界"
  ],
  "alternatives": [
    "把MCP Server、插件管理器或日常自动重注入runner做进Injectra核心：偏离底层引擎定位，增加内核耦合",
    "要求pre-runtime覆盖Tauri编译内嵌资源或重加壳二进制：引入脆弱补丁与对抗负担，违背通用核心原则",
    "在M-002同时加入iframe/webview子帧与全平台重构：范围过大，违背渐进开发要求",
    "继续以tests/和scripts/外部脚本拼装承担Windows与非CDP能力：无法形成可复用正式CLI底座"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-002规划](plans/milestone-2-core-engine.md) · [M-002状态簿](TODO.md#m-002)。补充既有架构与产品边界，不覆盖历史交付或验证记录。

<a id="d-016"></a>
## D-016 · 第三个里程碑商业宿主实证闭环与准备器纯 Rust 收口路线

```tracking-decision
{
  "id": "D-016",
  "date": "2026-11-27",
  "status": "accepted",
  "conclusion": "第三个里程碑（M-003）优先将 M-002 正式 CLI 新能力放到代表性商业桌面宿主上完成端到端实证闭环，按“商业宿主 Trusted Types 与正式 CLI 真机回测（T-088）→兼容性总表刷新与正式 CLI 证据索引收口（T-089）→准备器纯 Rust ASAR 统一切换与 npm 依赖收口（T-090）”三阶段推进；显式子帧（SubFrame）列为有真实目标触发时再立项的后续扩展，上层插件库、交互工具与 Agent Skill/MCP 封装继续保持在核心仓库外。",
  "trigger": "2026-11-27 M-002（475b977）发布后评估后续优先级，用户确认将商业宿主正式 CLI 回测、兼容性总表刷新与纯 Rust ASAR 收口写入文档立项为 M-003。",
  "context": "承接 M-002（milestone/core-engine-cli-foundation）与 D-015；解决受控夹具机制验证与野生商业宿主初始化/打包边界之间的证据断层，以及 current-matrix.md 滞后和 @electron/asar 尾项依赖问题。",
  "affects": [
    "M-003里程碑范围与三阶段顺序",
    "商业宿主回测证据边界与 current-matrix.md 导航口径",
    "injectra-preparation 纯 Rust ASAR 切换与外部 npm 依赖收敛",
    "SubFrame 按需触发条件与外部生态仓库隔离边界"
  ],
  "alternatives": [
    "跳过商业宿主回测直接开发 iframe/webview 子帧或新协议后端：基础时序与野生打包边界未封口，排障易与新特性耦合",
    "重跑全部38款历史应用普查：边际收益低且耗时长，选取覆盖 Trusted Types、ESM+PE INTEGRITY、GUI V8 attach 与架构边界的代表样本即可验证机制闭环",
    "将面向弱模型的 Agent Skill/MCP 或插件工作台并入 Injectra 核心仓库：违背 D-015 底层引擎/CLI 单一职责边界"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-003规划](plans/milestone-3-empirical-closure.md) · [M-003状态簿](TODO.md#m-003)。延续 D-015 核心边界，历史普查与阶段验证证据保持只读不回填。

<a id="d-017"></a>
## D-017 · 第四个里程碑面向 Agent 零胶水发现、嵌套帧树与通用多引擎扩展路线

```tracking-decision
{
  "id": "D-017",
  "date": "2026-11-27",
  "status": "accepted",
  "conclusion": "第四个里程碑（M-004）确立以‘通用性、一般性（O(1) 机制复用）’与‘LLM/Agent 零胶水直接调用’为演进准绳，按三阶段推进：面向 Agent 的运行态进程/PE导出表自动发现与一步 attach/launch（T-094）→嵌套帧树 MainFrame/SubFrame/GuestView 寻址与隔离执行（T-095）→基于二进制特征的自定义 Chromium/Gecko 识别、静态受限路线 reason_codes/suggested_routes 时机切层引导及正式 crates/gecko-bidi 后端（T-096）。不以本地安全假设增加合法调用方摩擦，不把 O(N) 私有加壳脱壳逻辑纳入静态核心，保留对既有运行用户实例的非破坏保护。",
  "trigger": "用户在 M-003 交付评审中指出三类通用性缺口（Windows attach-v8 仍需调用方外部查找 PID/DLL、缺乏 iframe/webview 嵌套帧支持、非标准宿主覆盖需结合通用逆向原理规划），并明确强调 Injectra 面向通用/一般性软件与 LLM/Agent 调用场景。",
  "context": "承接 M-003（cfad7a1）与 D-010/D-015/D-016；将 T-084/T-085 已建成的宿主诊断与 Windows V8 能力升级为零胶水发现闭环，落实 D-016 原列为按需触发项的 SubFrame 演进，并将 tests/gecko 验证已证实的 BiDi 协议沉淀为正式 crate。",
  "affects": [
    "M-004里程碑范围与三阶段顺序",
    "Agent 原生进程发现与零参数歧义收敛契约",
    "Web 域 PageContext 子帧模型与 CDP/Bootstrap/Gadget/BiDi 后端",
    "通用二进制宿主识别、静态受限切层引导与 D-010 策略计数（8/32→9/32）"
  ],
  "alternatives": [
    "继续要求 LLM/Agent 自写 PowerShell/WMI 脚本提取 PID 与 DLL 路径，或以本地路径限制拒绝短模块名：把 OS 与 PE 细节摩擦转嫁给上层调用方，不符合通用型 CLI 定位",
    "用“向所有子帧广播同一主帧载荷”替代显式 SubFrame 模型：无法隔离独立 iframe/OOPIF/webview 的 V8 全局对象、CSP 策略与刷新世代，导致重复挂载与清理失联",
    "为每个冷门商业壳编写专有静态脱壳解密器（O(N)）：违反 D-010 32 方案插件化与通用核心边界，应改为 O(1) 二进制特征识别并在静态受限时返回 suggested_routes 引导切换至运行期通道"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-004规划](plans/milestone-4-general-agent-engine.md) · [M-004状态簿](TODO.md#m-004)。延续核心分层与既有交付合同不变。

<a id="d-018"></a>
## D-018 · 第五个里程碑 Windows 大规模真实应用实测优先与核心补全路线

```tracking-decision
{
  "id": "D-018",
  "date": "2026-12-14",
  "status": "accepted",
  "conclusion": "第五个里程碑（M-005）确立“暂缓非核心上层业务/生态包装、优先在 Windows 端针对大规模 Web 桌面应用开展正式 CLI 全面实测并按实测暴露的通用缺陷收口核心”的执行次序：先以不干扰既有运行进程和非破坏隔离为前提，完成存量＋新装多引擎应用（Electron / Tauri-WebView2 / CEF / Gecko / 原生对照组）的 Wave 1/Wave 2 实测普查（T-098）；随后依据真实失配分布，补齐运行期延迟 WebView 等待与文档预载生命周期原语（T-099），并经探针评估与沉淀 Windows 免重启宿主组件层 O(1) 桥接及全项复测收口（T-100）。",
  "trigger": "2026-12-14 在完成 M-004（milestone/agent-discovery-frames-and-gecko-bidi）并盘点四项后续演进候选后，用户明确校准：实际安装各类 Web-Based Desktop Applications 在 Windows 进行全面实测并核验真实通过率优先级最高（需登录项由用户配合登录），暂不急于拓展非核心业务层，先把基础通用、一般化的注入能力开发和验证扎实。",
  "context": "承接 M-004（6110be2）；此前 T-043/T-044 历史 Windows 清单混有早期实验脚本且未覆盖 M-004 正式 CLI（--machine、html_mode=\"dom\"、session discover、attach-v8 --app|--pid、--include-frames、CustomChromium 与 gecko-bidi），亦缺少跨更广版本与 Tauri/WebView2/CEF/Gecko 多引擎安装样本的实测覆盖度证明。",
  "affects": [
    "M-005里程碑范围与三阶段顺序",
    "Windows 大规模实测 Wave 1/Wave 2 执行与用户协同登录口径",
    "运行期动态生命周期预载原语（T-099）",
    "Windows 组件层免重启通用桥接评估与 M-005 闭环复测（T-100）"
  ],
  "alternatives": [
    "先做仓库外 Agent Skill/MCP 封装与非核心业务演示再回测真实软件：易在基础引擎未经历足够多真实样本压测前固化上层接口，且偏离用户当前聚焦通用底层能力的要求",
    "不装新样本仅凭已有夹具推算多引擎通用性：违背本仓库‘不用测试替身或少数版本外推全部应用兼容’的工程约束"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-005规划](plans/milestone-5-windows-breadth-and-core-closure.md) · [M-005状态簿](TODO.md#m-005)。继续严守核心零品牌特判与不静默修改/终止既有用户运行实例边界。

<a id="d-019"></a>
## D-019 · Windows WebView2 COM 免重启组件层后端入核与 CEF 后接入定界

```tracking-decision
{
  "id": "d-019",
  "date": "2026-12-14",
  "status": "accepted",
  "conclusion": "依据隔离探针 P-001 的实证结果，在 16 crate 架构中正式沉淀 crates/webview2（--backend webview2 --app|--pid）：在不剥离用户进程或附加 --remote-debugging-port 的前提下，针对 Windows x64 下 MSVC RTTI 已剥离（/GR-）的 EmbeddedBrowserWebView.dll，基于冻结 16 字节 IID_ICoreWebView2 与 PE .pdata（EXCEPTION_DIRECTORY）动态定位 QueryInterface 虚表并通过 SendMessageTimeoutW 投递宿主 UI 线程，实现零重启、零硬编码偏移的通用 WebView2 组件层桥接（当前仅声明 PAGE_EVALUATE，不暴露未实证的子帧与 preload 能力）。同时基于 6 份 Windows 实装 libcef.dll 审计结果（全部依赖 cef_api_hash / cef_version_info 版本耦合校验且任意全局 CefBrowser 后枚举导出数为 0），明确拒绝将 CEF 创建后 C API 纳入免重启通用后端，CEF 宿主继续按既有启动调试口或创建前挂接路线处理。",
  "trigger": "T-100 / P-001 完成 Windows 组件层（WebView2 ICoreWebView2 COM 与 CEF libcef.dll C API）O(1) 免重启可行性实证；Track W1 在不依赖调试参数的 pot.exe 与 hoppscotch-desktop.exe 稳定验证通过，Track C 实证 CEF 不存在跨版本免重启创建后通用枚举入口。",
  "context": "承接 M-005（D-018）阶段 1 普查暴露出的 Windows 无调试口活跃进程组件层盲区；M-004 已确立 15 crate 分层与面向 Agent 的 --app|--pid 自动发现契约。",
  "affects": [
    "16 crate 工作区架构与 crates/webview2 正式后端",
    "CLI --backend webview2 与 hosts/inspect SuggestedRoutes 排序",
    "CEF 创建后 C API 免重启路线的正式排除边界"
  ],
  "alternatives": [
    "在核心写入按 EmbeddedBrowserWebView.dll / libcef.dll 小版本号维护硬编码偏移表的私有适配：违反 O(1) 通用性与零私有脆弱维护约束",
    "在缺乏全局 CefBrowser 枚举导出且结构体布局随 cef_api_hash 漂移的 libcef.dll 上硬做创建时间后启发式扫描：高崩溃风险且无法跨版本通用"
  ],
  "commit": "本条所在提交（源码先行提交于 1e29bbe）",
  "supersedes": []
}
```

[M-005规划](plans/milestone-5-windows-breadth-and-core-closure.md) · [M-005状态簿](TODO.md#m-005) · [T-100归档](archive/T-100.md#t-100) · [架构边界](architecture/boundaries.md)。

<a id="d-020"></a>
## D-020 · 启动链解耦、双层宿主指纹与两段式无状态配方重放

```tracking-decision
{
  "id": "D-020",
  "date": "2026-12-18",
  "status": "accepted",
  "conclusion": "第六个里程碑（M-006）确立‘冷发现（Agent 首探）vs 暖重放（零 LLM 无状态执行）’分层架构：在保持 16 crate 架构与 core/native 独立性的前提下，在 core 新增 ErrorKind::RecipeStale 与 ErrorKind::AmbiguousTarget；在 hosts 拆分 L1（ExeDigest SHA-256 快速路径，跳过 inspect_app 大二进制扫描）+ L2（HostFingerprint 结构指纹兼容续期）双层校验与去重扫描的会话获取原语；在 web/application 新增禁止瞬态 ID 的声明式 TargetSelector；并将固化配方拆为‘HostRecipe（1 App 1 份，含 DataDirPolicy 隔离/用户配置策略）’与‘PayloadBinding（1 App N 份）’两段式无状态协议，由 cli 装配 injectra recipe compile|verify|run。配方注册表、云端共享池与业务编排严格留在 Injectra 核心仓库之外。",
  "trigger": "2026-12-18 对齐 Injectra‘一次探索固化配置、日常零 Agent 确定性复跑’演进讨论，识别出现有 launch_loopback_session 重扫耦合、瞬态 PID/port/target_id 不可固化、缺乏结构指纹以及测试隔离目录易误冲用户登录态四处底层阻塞。",
  "context": "承接 M-005（4392d19）；既有原子命令、inspect-app、discover、preload 与 webview2 已验证可用，需要在底层拆出确定性配方原语以支撑多插件共宿主挂载与零 LLM 复跑。",
  "affects": [
    "M-006 三阶段演进范围（T-101..T-103）",
    "core ErrorKind::RecipeStale / AmbiguousTarget 与 web TargetSelector 契约",
    "hosts 双层宿主指纹、DataDirPolicy 与 HostRecipe/PayloadBinding 无状态协议边界"
  ],
  "alternatives": [
    "直接用字面 app + version 映射到单条扁平注入链：同版本异构跨平台误配且常规小版本更新即断裂，亦无法支持单宿主多插件并发挂载",
    "在 Injectra 核心仓库内置配方注册数据库与用户插件启停状态后台：违背 requirements.md 单一职责与无状态执行器边界"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-006规划](plans/milestone-6-deterministic-recipe-replay.md) · [M-006状态簿](TODO.md#m-006) · [架构边界](architecture/boundaries.md)。

<a id="d-021"></a>
## D-021 · 综合审查契约补强与第七个里程碑工程加固路线

[原决策归档](archive/decisions/D-021.md#d-021) · [由 D-022 接替](#d-022)

<a id="d-022"></a>
## D-022 · 常见场景复用与 M-006/M-007 分层验收

```tracking-decision
{
  "id": "D-022",
  "date": "2026-12-19",
  "status": "accepted",
  "conclusion": "优先覆盖常见且能复用同一机制的场景。承接 D-020 的执行边界和 D-021 的分期，M-006 保留四阶段，T-105@v2 先保证目标操作的执行确定性与临时资源归属，再按实际结构输入校验 L1/L2，完成 macOS 和 Windows 双端验收。M-007 保持 16 crate 边界，依次验收 T-106@v2 的公开入口、干净 Windows 全工作区检查与 D-010 机检，以及 T-107@v2 的请求目录治理与动态目标正确性。WebView2 性能优化须有测量依据，T-108@v2 移出 M-007 的必做范围，降为独立 P3 候选。",
  "trigger": "T-109 在受控后端复现首份 Binding 部分执行后误报未执行，在目录夹具验证元数据漏检，在空缓存复现两套 Node 依赖缺失。代码核对显示新启动的用户实例也可带有新进程标记，目标可能在两份 Binding 间变化。",
  "context": "用户在 2026-12-18 采纳 T-109 的评审建议并授权 T-110 仅修订方案、任务规划和验收。保留 T-101、T-102 的既有结果和 T-103@v1 的执行归属，产品实现与实机验证另行推进。",
  "affects": [
    "M-006 阶段 4 和 T-105@v2。逐目标及预载操作聚合，Unknown 优先。回收仅限归属明确且未提交目标操作的本次临时隔离子进程。旧配方缺少依据时走 L2，保留 Windows WebView2、CDP 与 macOS Electron 验收。",
    "M-007 阶段 1 和 T-106@v2。保留手动 CI 触发方式、两套锁文件和正式路线反查。沿用 D-010 第 33 项前的插件化约束。",
    "M-007 阶段 2 和 T-107@v2。成功请求结束后清理，活跃和未决请求受保护。静态调用计数只作基准，动态目标的重新选择和身份核验优先。",
    "T-108@v2 解除 M-007 成员关系。按 hosts 与 gecko-bidi 各自的耦合、变更或回归证据触发，维持对外契约和依赖方向。"
  ],
  "alternatives": [
    "以已完成 Binding 数推断执行、以新启动标记推断回收权，会遗漏部分进度并误伤用户实例。",
    "为少量宿主遍历全部资源，或通过沿用旧目标列表达到固定调用次数，会增加常用路径成本或掩盖目标变化。",
    "将全模块拆分、固定性能数字或长尾应用全覆盖作为收口条件，缺少相应收益证据，还会推迟可独立验收的治理工作。"
  ],
  "commit": "本条所在提交",
  "supersedes": [
    "D-021"
  ]
}
```

### 任务定义变更

| 任务 | 初版 → 现行定义 | 原因 |
| --- | --- | --- |
| [T-105](TODO.md#t-105) | v1 → v2，扩展到 Binding 内部的执行证据，独立判定进程回收，细化指纹兼容条件 | 首次失败也可能已有执行，文件属性和 PID 各自只能提供部分证据 |
| [T-106](TODO.md#t-106) | v1 → v2，从命令清单和策略数量扩展到干净环境实跑与漏登反例 | 已有缓存和不完整清单都可能掩盖问题 |
| [T-107](TODO.md#t-107) | v1「WebView2 单次会话附着合并与 Frida 请求缓存有界治理」→ v2「Frida 请求目录有界治理与 WebView2 按需性能优化」 | 保留资源治理和目标正确性，按测量结果决定是否优化 |
| [T-108](TODO.md#t-108) | v1 的 M-007 必做阶段 3 → v2 的独立 P3 候选 | 两个模块各有触发条件，任一未触发均不阻塞 M-007 |

[评审证据](archive/T-109.md#t-109) · [本轮修订](TODO.md#t-110) · [M-006 规划](plans/milestone-6-deterministic-recipe-replay.md) · [M-007 规划](plans/milestone-7-engineering-hardening.md)

<a id="d-023"></a>
## D-023 · 自有 WebView2 宿主独立路线验收

```tracking-decision
{
  "id": "D-023",
  "date": "2026-12-19",
  "status": "accepted",
  "conclusion": "保持 D-022 的两条独立路线和其余验收条件。T-105@v2 → v3 仅变更 Windows 独立 webview2 路线的样本，由 T-100 的第三方样本改为无 CDP 的自有 WebView2 测试宿主。验证通过后按各自契约关闭 T-103、T-105 和 M-006。",
  "trigger": "T-105/E-001 的自有 WebView2 窗口使用 CDP，独立后端仅有静态与合同证据。用户要求以自有窗口单独补验该后端。",
  "context": "2026-12-19 用户明确授权样本变更。保留 470f5ed 记录的 CDP 结果、管道限制和 Python 基线，独立路线另建运行记录。",
  "affects": [
    "M-006 阶段 4 的 Windows 验收样本与关闭判据，保留 T-103@v1 的原任务定义。",
    "在自有实例验证未开启 CDP、命中原 PID、页面标记实际出现、清空与存活。结果只覆盖所测版本和路线。"
  ],
  "alternatives": [
    "将已有 CDP 结果记为独立后端通过，无法证明接入路径。",
    "沿用第三方应用作为本阶段必要样本，偏离本轮指定的自有测试范围。"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[验收矩阵](plans/milestone-6-deterministic-recipe-replay.md#m6-close) · [T-105](TODO.md#t-105) · [前版执行](archive/T-105-v2.md#t-105)

<a id="d-024"></a>
## D-024 · 双端真实应用复验与版本化兼容性基线

```tracking-decision
{
  "id": "D-024",
  "date": "2026-12-19",
  "status": "accepted",
  "conclusion": "M-008 按样本锁定、双端真实应用复验、差异归因、基线固化四阶段规划。豆包在 macOS 和联想 Windows 各自必测主聊天页面，独立记录首测与复验。优先复用已有通用机制，覆盖与配置复用分别统计，不以所有应用通过为关闭条件。",
  "trigger": "T-112 核对出多批历史结果，原始样本、版本、页面和路线不统一。浏览器自有页面与独立宿主验证不能证明当前桌面应用的主页面表现。",
  "context": "用户认可四阶段方向，明确两端真实应用复验并包含豆包。本次 T-113 仅授权编制文档，未授权实际安装、启动或修改应用。项目基线 fcbc746。",
  "affects": [
    "M-008 及 T-114 至 T-118 的任务依赖、复验范围与关闭条件。",
    "当前主场景按产品和平台去重。执行结果留在原版清单与运行记录，后续变化另建版本。",
    "承接 D-010 的适配复用口径、D-022 的常见场景取舍与 D-023 的路线分列要求，保留 M-006、M-007 及其他历史批次。"
  ],
  "alternatives": [
    "套用历史 38 项或跨批正向数作为新分母，无法核对当前版本和实际目标。",
    "用自有测试窗口或快捷窗口替代真实应用主页面，会掩盖业务场景的差异。",
    "按最后一次成功覆盖首测，或要求每个长尾应用通过，都会扭曲覆盖与维护成本判断。"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-008 状态](TODO.md#m-008) · [规划与指标](plans/milestone-8-cross-app-validation.md) · [证据核对](validation/cross-app-recheck.md) · [规划任务](TODO.md#t-113)

<a id="d-025"></a>
## D-025 · M-008 首批双端复验样本与验收口径

```tracking-decision
{
  "id": "D-025",
  "date": "2026-12-19",
  "status": "accepted",
  "conclusion": "按 D-024 锁定 m8-v1。双端 20 对同款，联想 Windows 另有 11 个补充项。豆包两端各预排两轮主聊天页，draw.io 和 Logseq 为同机制跨产品对照。每端以首轮计数，补测、负对照和历史结果分列。",
  "trigger": "用户要求先完成 T-114 双端安装核对与验收设计，豆包两端均入组，不进行正式复验。",
  "context": "历史来源去重得到 69 个候选，其中 40 个在两端均可核实单一版本。优先选取主页面职责可比的常见场景，保留历史未完成项，排除在用服务、账号风险及不适合比较的页面。尚无本批次运行结果。",
  "affects": [
    "仅约束 M-008 阶段 2–4 的样本、内容、构建、等待、轮次和统计口径。摘要见 validation/m8-v1/lock.md。盘点不授予应用操作权限。",
    "阶段切换、版本或授权变化、关键失败时复审。改变锁定条件需记录证据、影响和迁移方式，经明确授权后另立版本，保留原清单和结果。"
  ],
  "alternatives": [
    "直接使用历史 38 项或只保留曾成功的产品，不能反映当前可比样本。",
    "以获准执行数为分母或用后续成功替代首轮会遗漏受阻及首次失败项。"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[锁定摘要](validation/m8-v1/lock.md) · [样本与判据](validation/m8-v1/README.md) · [T-114](TODO.md#t-114) · [D-024](#d-024)

<a id="d-026"></a>
## D-026 · 复验沿用原有应用配置

```tracking-decision
{
  "id": "D-026",
  "date": "2026-12-19",
  "status": "accepted",
  "conclusion": "用户明确所有应用使用原有配置，只验证可独立确认的空白测试窗口。T-121 以 t121-v2 记录该运行条件，不再新建或复制应用配置。独立空白测试文档与证据目录仍可单独建立。",
  "trigger": "Mac Xmind 使用新配置启动时重复出现首次使用向导和许可页。用户要求保留原有应用环境。",
  "context": "t121-v1 的首轮已开始。保留切换前的记录和在途状态，原配置下的界面观察单独登记。两版沿用 13 项固定范围和完整行为判据。",
  "affects": [
    "原有配置可能自动恢复个人文档。应用版本和进程身份不足以证明页面归属，禁止将个人文档、登录界面、同名未知页当作测试空间。",
    "不替用户接受协议、操作账号、删除或关闭其文件。需本人配合时暂停该项。首轮、人工准备、补测与未测原因分列。"
  ],
  "alternatives": [
    "重复创建新配置会持续触发首次使用流程并改变实际启动条件。",
    "回填旧版或只按窗口标题判定，无法区分准备变化和实际执行效果。"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[T-121](TODO.md#t-121) · [原配置复核规则](validation/t121/existing.md) · [原预登记](validation/t121/plan.md)

<a id="d-027"></a>
## D-027 · 实际注入行为与观测质量分开判定

```tracking-decision
{
  "id": "D-027",
  "date": "2026-12-20",
  "status": "accepted",
  "conclusion": "T-128@v2 保留原配置和数据保护要求，允许在已确认归属的非空页面核验自有控件。相邻间隔超过 1500 ms 只记录观测缺口，不按间隔重置观察段或否决已确认的行为。",
  "trigger": "用户要求优先验证实际注入效果，并明确授权取消间隔硬门槛、按同一尺度复核受影响的旧记录。",
  "context": "ZCode 和 Mattermost 的观测均有一次间隔超过 1500 ms。ZCode 的行为回执完整，Mattermost 另有可复现的样式差异。",
  "affects": [
    "只调整验证侧。目标不唯一、实际就绪中断、动作失败或缺失回执须另判。外壳、主内容区、自有文档或网页和业务操作分列。",
    "D-026 的空白窗口要求留在原批次。T-128 沿用原配置，不操作账号、个人文件或业务控件。保留 T-128 首轮和 v1 复算，T-120 至 T-127 仅追加复核，不改原判。"
  ],
  "alternatives": [
    "继续因单次延迟重计会掩盖独立证据已确认的效果。",
    "把所有曾经超限的记录自动改为通过，会遗漏实际样式不符、失焦或未提交。"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[T-128](TODO.md#t-128) · [复核依据与增量](validation/t128/sampling.md) · [v1 与 v2 记录](archive/T-128.md#t-128)

<a id="d-028"></a>
## D-028 · 全仓低耦合高内聚重构、内部支撑 Crate 拓扑与冗余清理边界

```tracking-decision
{
  "id": "D-028",
  "date": "2026-12-25",
  "status": "accepted",
  "conclusion": "按 7 大软件设计原则与 23 种设计模式对 Injectra 实施分阶段架构重构与冗余清理：工作区由 16 crate 演进为 19 crate，新增三个仅依赖 core 的纯内部支撑 crate（platform-common、asar、ws-rpc）以编译期 DAG 强制消除跨 crate 重复与跨平台反向依赖，D-010 适配策略计数保持 10/32 不变；WebSession 通过 PreloadSession 对象安全扩展端口（as_preload）落实 ISP/LSP；同步修复全仓审计核实的 10 项正确性与性能 Bug；清理 Tier 1 死代码/冗余依赖、合并 Tier 2 重复脚手架、按授权退役代码零引用历史脚本及拖带已废弃 @electron/asar 的旧 resource-patch 工具链，保留 D-004 native 契约、D-006 references 及历史验证证据正文。",
  "trigger": "用户在完成多轮实机验证扩样后明确要求暂停新功能推进，全面评审代码质量、拆分可复用组件、增强内聚并清理长期只增不减累积的垃圾与死代码，并于 2026-12-25 批准分阶段重构计划。",
  "context": "承接 0eff95a 基线与 D-004/D-006/D-007/D-010/D-022；覆盖并升格原 P3 候选 T-108，将全仓重构登记为 T-139，与后续 QtWebEngine 及配方多操作新功能分期解耦。",
  "affects": [
    "工作区 16→19 crate 拓扑与 scripts/check-architecture.mjs 依赖白名单",
    "WebSession/PreloadSession 扩展端口与 web::rpc/frida::HelperClient 共享适配层",
    "hosts/gecko-bidi/cdp/bootstrap/cli/preparation/frida 多语言模块拆分与 10 项 Bug 修复",
    "Tier 1-3 死代码与过时 resource-patch 工具链清理及文档引用同步"
  ],
  "alternatives": [
    "维持 16 crate 不变：hosts 与 preparation 无法共享纯 Rust ASAR，hosts 在 macOS 仍跨依赖 platform-windows，cdp 与 gecko-bidi 无法共用回环 WS-RPC",
    "保留胖 WebSession 接口：4/6 后端与全部子帧继续背负空拒绝实现并滋生 poll_lifecycle 守卫不对称",
    "在重构中混入 QtWebEngine 识别与配方 remove 新功能：放大回归面，违背小步可撤销提交原则",
    "直接删除 tests/validation 或 references 历史证据：违反 D-006 与历史证据不可变红线"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[T-139](TODO.md#t-139) · [T-108](TODO.md#t-108) · [架构边界](architecture/boundaries.md) · [代码地图](architecture/code-map.md)

<a id="d-029"></a>
## D-029 · 通用多引擎底座演进与零句柄配方协议边界

```tracking-decision
{
  "id": "D-029",
  "date": "2026-12-25",
  "status": "accepted",
  "conclusion": "按 M-009 四阶段推进 Injectra 通用多引擎能力建设，聚焦主流桌面 Web-UI 引擎（Electron、QtWebEngine、Windows WebView2、CEF/JCEF、Gecko、NW.js 与受控 WKWebView），显式忽略小众边缘引擎且禁止在核心、发现器或适配器中引入应用品牌特判。在保持 HostRecipe v1 / PayloadBinding v1 向后兼容、injectra-core 零依赖、D-004/D-006 隔离与 D-010 策略计数 10/32 不变的前提下，分阶段落地：无状态多操作配方与单次运行期 bind_as/target_alias 身份验证、目标选择诊断与增强谓词；QtWebEngine 一等识别与多可执行/PE 导入/回环端口探活；Windows WebView2 COM 按线程窗口分派与真实文档标题读取；双端实机回归与文档同步。",
  "trigger": "用户在完成 T-139/T-140 代码质量重构与双端回归后要求建设一般性、通用的 Injectra，避免逐应用打补丁，并在评审多引擎演进方案时明确校准忽略极小众软件与引擎，随后批准落地。",
  "context": "承接 a2c8cd5 基线、T-131..T-138 实测缺口与 D-010/D-019/D-020/D-022/D-028；W3C WebDriver Classic 后端留待后续里程碑独立评估。",
  "affects": [
    "PayloadBinding/DeliverySpec、TargetSelector 与 AcquisitionSpec 的 v1 向后兼容扩展",
    "platform-macos、platform-windows 与 hosts 的多引擎静态识别与运行态端口/协议发现",
    "Windows WebView2 COM 辅助脚本的 UI 线程编组、生命周期引用计数与真实标题读取",
    "docs/architecture/host-mechanisms.md、boundaries.md、code-map.md 与双语 README"
  ],
  "alternatives": [
    "按单款软件维护应用名特判表：不可随应用规模扩展，违背通用底座定位",
    "追求 100% 覆盖 Sciter/Ultralight/Chromium 51 ES5 等小众引擎：投入产出极低且破坏现代 runtime 维护性",
    "本轮直接新增 W3C WebDriver Classic 后端或 CEF 版本耦合原生 Hook：增加 D-010 策略数或违背 D-019 跨版本稳定性边界",
    "直接把瞬态 target_id 写入配方文件：破坏无状态可复放契约"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-009](TODO.md#m-009) · [规划](plans/milestone-9-general-multi-engine.md) · [多架构宿主机制](architecture/host-mechanisms.md) · [架构边界](architecture/boundaries.md)

<a id="d-030"></a>
## D-030 · 核心通用能力深化边界、OS 安全墙固化与零回归传输减重约束

```tracking-decision
{
  "id": "D-030",
  "date": "2026-12-25",
  "status": "accepted",
  "conclusion": "承接 M-009 后，Injectra 主仓库继续唯一聚焦通用底层注入核心（19 crate、core 零依赖、native D-004 冻结、D-010 维持 10/32、零品牌特判），但将演进重心从“盲目扩引擎宽度”校准为“打穿投送前漏斗确定性与运行时抗策略深度”。立即推进零 Schema 契约对齐（discovery_capabilities 快速失败、CDP/BiDi/WebView2 求值归一、Gecko BiDi 懒加载预过滤紧超时 fail-open 真实标题）、零 T-107 回归的单次运行内传输减重（BiDi 内部连接复用与 PageRpc 去冗余 connect 附着）、web/runtime.js 静默 CSP style-src 检测/opt-in adoptedStyleSheets/opt-in ShadowRoot/XHTML 安全与 dom.rs 禁 iframe[srcdoc]，并正式固化 macOS 普通商业版 Hardened Runtime WKWebView/Tauri OS 安全墙；显式拒绝常驻 stdio 管道 Frida Worker、拒绝将 prepare/attach-v8 混入无状态 HostRecipe、拒绝 ICoreWebView2_4::add_FrameCreated 与偷取宿主 CSP nonce；将 PayloadBinding.ready_when 与 WebView2 CallDevToolsProtocolMethod 隔离探针 P-002 设为实证遥测触发门控项，将 W3C WebDriver Classic、platform-linux、crates/engine 20 号门面与 D-010 进程外插件 ABI 延后至明确触发条件。",
  "trigger": "用户在 M-009 收口后要求审视“核心唯一聚焦”主张，并通过 5 项关键决策 × 双独立高深度评估汇总长期架构演进方案后批准代码落地。",
  "context": "承接 a9a9f5d 基线、T-136/T-137/T-138/M-008 实证漏斗数据及 D-010/D-019/D-020/D-022/D-028/D-029。",
  "affects": [
    "WebBackend::discovery_capabilities 与懒加载标题解析契约",
    "GeckoBidiBackend 内部连接槽复用与 RpcWebBackend/PageRpc 去冗余附着",
    "web/runtime.js 静默 CSP 检测、opt-in 样式/Shadow 模式、XHTML 安全与 dom.rs srcdoc 防护",
    "macOS Hardened Runtime WKWebView 边界文档与后续 M-010..M-012 门控触发条件"
  ],
  "alternatives": [
    "引入常驻 stdio 管道 Frida Worker：破坏 T-107 零管道悬挂（29.8s→0ms）与防 COM NativeCallback UAF 崩溃隔离",
    "在默认 targets() 无条件执行 BiDi script.evaluate 读标题：阻塞冻结页、唤醒休眠标签并触发 System Principal 异常",
    "将 prepare/attach-v8 并入无状态 HostRecipe：破坏 D-022 NotExecuted 确定性与 injectra-hosts DAG 隔离",
    "在 10/32 阶段提前新增 W3C WebDriver Classic、20 号 crates/engine 或运行时 BackendRegistry：对 macOS 普通版增量为 0 且引入过早抽象与维护税",
    "使用 ICoreWebView2_4::add_FrameCreated 实现免重启子帧：无存量 get_Frames() 枚举且迫使 Frida 长期常驻目标进程"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-010](TODO.md#m-010) · [规划](plans/milestone-10-core-hardening-and-calibration.md) · [WebKit 边界](webkit-backend.md) · [架构边界](architecture/boundaries.md)

<a id="d-031"></a>
## D-031 · pre-runtime 通用化分层、Bootstrap 传输硬化与跨引擎零改包 DevTransport 边界

```tracking-decision
{
  "id": "D-031",
  "date": "2026-12-26",
  "status": "accepted",
  "conclusion": "按 M-011 四阶段完成 pre-runtime 通用化分层与跨引擎实时 dev 泛化，同时严格守护 19 crate 拓扑、injectra-core 零依赖、injectra-preparation 与 injectra-hosts 隔离、crates/preparation/tools <= 3 锁定 npm 包、HostRecipe v1 严格无状态、\"prepare-dev\" 路由名不变与 D-010 10/32：第一，在 crates/preparation 退役 642 行单块 prepare.mjs，落地纯 Rust 4 阶段管线（Identify/Stage/Patch/Finalize）、不可绕过 workspace 安全基座、宿主无关 OS 打包层（packaging/{macos,windows} 与去 Electron 化 platform.py）、惰性 node_ops.mjs 与向后兼容增量 PreparedArtifact v1 / LaunchSpec；第二，硬化 Bootstrap 传输（独立线程 BootstrapHost、24 hex 确定性 public_id、401/503 + Connection: close 快速唤醒、解析前 Origin + 回环 Host 403 中间件、bootstrap.cjs agent:false 与 flush() 重入修复）并向 targets/apply/remove/list/eval 统一开放 --backend bootstrap --artifact（读观测无 pending 阻塞、写操作受 dev.lock + Journal 围栏、preload 明确返回 Unsupported 退出码 3）及 recipe run --artifact；第三，将 dev --reapply-on-reload 作为默认关闭的显式 opt-in 能力（严格限定同页同 URL 且干净 Journal）；第四，通过 DevTransport（BootstrapDevTransport / RuntimeDevTransport）在不改包不增策略的前提下把 injectra dev 泛化至 cdp/gecko-bidi/webview2/electron-gadget/webkit（外部缓存独立 dev.lock + Journal，Frida 后端空闲零轮询）；显式拒绝新增 NW.js 磁盘改包准备器、拒绝浏览器侧在线 page-bootstrap.js 反连、拒绝离线 static-embed，且 D-030 两项运行态遥测门控（ready_when 与 WebView2 P-002）保持 HOLD。",
  "trigger": "用户在 M-010 与 T-152 收口后要求系统评审 pre-runtime 通用化方案，并通过 5 项核心架构决策 × 双 Gemini Neon (XHigh) 独立对抗评估后批准全方案与默认选项落地。",
  "context": "承接 26397c3 基线、D-010/D-013/D-014/D-020/D-022/D-028/D-029/D-030 及 Anchor 0 双端实测数据。",
  "affects": [
    "crates/preparation 纯 Rust 管线、packaging 宿主无关分层与 PreparedArtifact v1 增量字段",
    "crates/bootstrap Host/Origin 中间件、BootstrapHost 生命周期、确定性 public_id 与 bootstrap.cjs 重连协议",
    "crates/cli 统一 --backend bootstrap、recipe run --artifact、opt-in dev --reapply-on-reload 与 DevTransport 跨引擎 dev",
    "scripts/check-architecture.mjs preparation/tools <= 3 机检与 docs/architecture/dev-mode.md"
  ],
  "alternatives": [
    "新增 NW.js 磁盘改包准备器或新增 2 个磁盘/配置准备策略：拉高 D-010 策略计数且 NW.js 标准 CDP + RuntimeDevTransport 已零改包覆盖",
    "在浏览器页面内联在线 page-bootstrap.js 反向轮询 CLI：触碰严格 CSP connect-src、Origin: null 与 DNS 重绑定攻击面",
    "默认开启页面重载自动重注入或放宽为按标题/模糊 URL 重绑：违反显式单页执行语义并在导航跳页时产生意外副作用",
    "将 prepare/artifact 状态写入无状态 HostRecipe v1：破坏无状态可复放契约与 D-022 NotExecuted 确定性",
    "把离线 static-embed 纳入核心：偏离通用动态注入核心边界并引入分发耦合"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-011](TODO.md#m-011) · [规划](plans/milestone-11-pre-runtime-generalization.md) · [双端验证报告](validation/m11-pre-runtime/README.md) · [dev 模式边界](architecture/dev-mode.md)

<a id="d-032"></a>
## D-032 · 双端全量商业应用 7 引擎实测口径、Wave A/B 空气隙与 D-030 门控续持

```tracking-decision
{
  "id": "D-032",
  "date": "2026-12-26",
  "status": "accepted",
  "conclusion": "按 M-012 对全部 7 大主流桌面 Web-UI 引擎家族与 6 套 CLI 后端在 macOS Apple Silicon 与联想 Windows x64（交互式 Session 1）执行真实商业/主流应用实测，确立四项约束：第一，样本选择不受当前本机已安装软件限制，缺失引擎通过免安装便携包在外部缓存暂存，测后按 pre-flight 快照做 Post − Pre 精准卸载回收，严禁卸载用户既有应用或克隆易触发 OAuth RTR / 单会话互踢的活跃登录 Profile；第二，Wave A（冻结 cb1bd37）与 Wave B（30a59eb..f174d24 共 5 笔 O(1) 通用修复）保持严格空气隙，Wave B 转绿结果以独立配对表呈现，绝不回填 Wave A 分母或改写历史验证批次；第三，Wave B 严格遵循 Q1/Q2/Q3 通用性试金石（零应用品牌字词、维持 19 crate / injectra-core 零依赖 / D-004 / D-006 / preparation/tools 3/3 / D-010 10/32），拒绝针对 Figma 专有签名自检、Brackets Chromium<55 ES5、Anki 首启原生弹窗或 Youku x86/Widevine 的逐应用特判补丁；第四，D-030 两项运行态遥测门控继续维持 HOLD（全批 44 组 Wave A 实测零 SPA 水合失败，5/5 跨 Tauri/Wails/.NET Blazor 商业 Windows WebView2 宿主实测 dom_iframe_count=0 与 visible_cross_origin_gt100=0），并正式沉淀面向人类与 AI Agent 的统一使用手册（docs/usage-and-agent-guide.md）。",
  "trigger": "用户在 M-011 完成后要求对 pre-runtime 与 runtime 开展覆盖各引擎类型的全量真实商业应用验证，批注明确解除“仅测已安装软件”限制（便携暂存测完卸载）、授权测试 Windows QQ 与 Wave B 通用修复，并要求写清 Injectra 使用方法与提示词；全部 7 项核心决策（D1–D7）均经双 Gemini Neon (XHigh) 独立对抗评审汇总。",
  "context": "承接 cb1bd37 基线与 D-004/D-006/D-007/D-010/D-029/D-030/D-031；覆盖 macOS arm64 与联想 Windows x64（DESKTOP-F4B6E6C）。",
  "affects": [
    "crates/platform-macos、crates/platform-windows、crates/hosts（Finder Alias 拒绝、Windows 辅/安装包 exe 过滤、Go/Wails UTF-8 WebView2 静态识别、QtWebEngine 隔离环境变量）",
    "crates/frida、crates/preparation、crates/asar（无 <?xml?> plist 容错、ASAR append_rewrite 结构校验与双端统一）",
    "crates/bootstrap、crates/cli（SessionStore targets 确定性排序、Electron will-navigate preventDefault 存活修复、RuntimeDevTransport 重绑 URL 守卫与 --help 同步）",
    "docs/usage-and-agent-guide.md、docs/validation/m12-commercial-matrix/ 与 docs/compatibility/current-matrix.md"
  ],
  "alternatives": [
    "仅限本机已安装软件抽测：遗漏轻量 QtWebEngine、NW.js 与 .NET/Go WebView2 宿主，无法检验跨框架通用性",
    "将 Wave B 修复后转绿结果直接合并改写 Wave A 分母：污染基线口径并掩盖冻结版本的真实缺陷暴露率",
    "对 Figma 专有签名自检或 Brackets 2020 旧版 CEF 添加应用特判/ES5 降级垫片：破坏零品牌分支与现代共享 runtime 维护边界",
    "不设遥测门槛直接立项 PayloadBinding.ready_when 或 WebView2 P-002：在实证 0 触发样本下引入高维护税与额外常驻风险"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[M-012](TODO.md#m-012) · [规划](plans/milestone-12-commercial-matrix-validation.md) · [M-012 双端矩阵报告](validation/m12-commercial-matrix/README.md) · [使用指南与 AI Agent 调用手册](usage-and-agent-guide.md)

> 勘误注记（2026-12-26，[T-160](archive/T-160.md#t-160)）：以上已提交 `D-032` JSON 块按不可变规则保留原文；其中“6 套 CLI 后端”与“44 组 Wave A”两处计数勘误以 [M-012 报告勘误](validation/m12-commercial-matrix/README.md#errata) 为准（实际活测 5/6 后端不含 `electron-gadget`，Wave A 共 45 行，D-030 `HOLD` 裁决不变）。

<a id="d-033"></a>
## D-033 · Post-M-012 商业软件实机验证止损门、事件驱动复开白名单与归档一致机检

```tracking-decision
{
  "id": "D-033",
  "date": "2026-12-26",
  "status": "accepted",
  "conclusion": "M-012 完成后正式对宽口径商业应用实测矩阵生效止损门，将协议与后端回归主体永久转交自有夹具 CI，并建立三项长期约束：第一，D-032 的免安装便携包下载暂存授权随 M-012 终止，常规开发、重构与通用修复默认禁止主动发起商业应用矩阵、顺手多应用回归、主动扫盘采 D-030 遥测或以“补齐 6/6 后端对称性（如补测 electron-gadget）”为由启动第三方商业软件，统一以单测、自有夹具 CI（electron/preparation/gecko/gadget/check-workspace）和只读 inspect-app 验收；第二，商业实机验证仅在命中封闭事件触发白名单（E1 底层传输/探测/打包/runtime 机制变更且夹具不可模拟、E2 已支持主流引擎上非 OS/厂商硬墙的可复现故障、E3 上游 OS/引擎大版本破坏、E4 真实 D-030 遥测触发、E5 新增正式后端/平台 crate 或用户明确授权）且全部满足四项准入前提（G1 单次硬封顶 <=3 款且须用户授权、G2 自有夹具优先或书面证明不可模拟、G3 仅允许 O(1) 通用零品牌修复、G4 空气隙独立归档与 Post-Pre 零残留）时方可复开；第三，验证归档必须配对离线一致机检（如 tests/validation/m12-matrix.test.mjs），自动校验全部 SHA-256 格式、CSV 行数及宣称覆盖后端与逐项实测行的一致性。",
  "trigger": "用户在 M-012 推送后触发独立审计，经 D1–D4 共 4 项决策 × 双 Gemini Neon (XHigh) 对抗评审收敛出“P0 勘误与止损门 + P1 微加固 + P2 永久自有夹具 CI + P3 封顶 <=2 商业结案后永久封盘”方案并批准执行。",
  "context": "承接 5547ff1、D-030 与 D-032；D-032 四项规范性边界继续有效，本决策以增量方式追加后置止损门而不废止 D-032。",
  "affects": [
    "AGENTS.md 商业软件实机验证止损门常驻约束",
    "tests/validation/m12-matrix.test.mjs 归档一致性离线机检",
    "后续 T-160/T-161 及长期自有夹具 CI 与事件驱动商业验证准入规则"
  ],
  "alternatives": [
    "继续按 T-138 35 款或新一轮大矩阵重复跑商业应用：边际发现率趋零且引入 OAuth RTR 令牌吊销风险",
    "为追求 M-012 报告 6/6 后端对称性专门搜罗旧版商业包重跑 electron-gadget：现代 macOS 商业 Electron 受 Hardened Runtime 与缺 V8 HandleScope 双阻断，自有 Electron 36.4.0 夹具已足够防代码退化",
    "仅在 DECISIONS.md 底部写软约束而不写入 AGENTS.md：历史 T-133 止损软规则已被证明无法阻止后续代理重启扫盘",
    "为两处计数笔误直接废止并归档 D-032：过度破坏规范连续性，D-032 四项核心规则并未推翻"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[T-160](TODO.md#t-160) · [M-012 勘误](validation/m12-commercial-matrix/README.md#errata) · [AGENTS.md](../AGENTS.md)

<a id="d-034"></a>
## D-034 · 核心范围冻结与消费拉动维护模式

```tracking-decision
{
  "id": "D-034",
  "date": "2026-12-26",
  "status": "accepted",
  "conclusion": "自 v0.2.0 基线（M-001..M-012、T-160..T-162）起对 Injectra 核心实施分层范围冻结，转入消费拉动维护模式（与 D-033 商业实测止损门正交叠加）。冻结层包括：禁止在无外部拉动与用户明确授权下自发立项 M-013+、新增正式后端或平台 crate、新增 CLI 子命令或扩展 HostRecipe/PayloadBinding Schema、提前公开 Rust SDK 或启动 D-010 进程外插件化，同时维持 19 crate DAG、injectra-core 零依赖、D-004/D-006/D-007 隔离、D-010 10/32、preparation/tools <= 3、D-030 门控 HOLD 与历史证据不可变。明确不冻结（无需正式解冻提案即可开展）：(1) 用户本轮明确指令或授权的任务；(2) 下游真实消费者（web-ui-plugins、ui-annotation-lab、外部 Agent 工作流或外部用户）或上游 OS/引擎 ABI 变化拉动的 v0.2.x 通用 O(1) 缺陷/回归与安全依赖修复（以单测与自有夹具 CI 验收，商业测试继续受 D-033 约束）；(3) 不改变公开契约的文档、索引与测试维护。触发复审/解冻条件（满足任一项且经用户明确批准变更范围后方可解冻，宽泛指令如“继续/优化”不构成解冻授权）：U1 下游消费暴露超出 v0.2.x 补丁边界的通用缺口；U2 上游 OS/引擎大版本破坏须改动冻结架构或协议层；U3 正常下游使用中（零主动扫盘）至少 2 款独立应用触发 D-030 门控（ready_when 或 WebView2 P-002）；U4 出现明确非 Rust 外部用户群或下游产品拉动预编译分发/包管理器；U5 出现明确目标应用与验证环境的 Linux 桌面需求、>=2 个独立 Rust 嵌入方需要公开 SDK，或 D-010 达到 32/32；U6 直接依赖出现需破坏性升级处理的安全漏洞（CVE）。",
  "trigger": "用户在 M-012、T-160 与 T-161 收口后要求经双干净上下文 Gemini Neon (XHigh) 评审评估“到此为止还是继续推进”，并批准按 T-162 完成收口后冻结进入消费拉动维护态。",
  "context": "承接 fcf96c6 及 T-162 Stage 1–2（60fe05a、6e16520、fa51978）与 D-004/D-006/D-007/D-010/D-029/D-030/D-031/D-032/D-033；T-162 Stage 3 同步结案 5 项历史滞留任务（T-044/T-072 done，T-122/T-070/T-034 canceled）并归零活跃研发队列。",
  "affects": [
    "AGENTS.md 核心范围冻结与拉动式维护常驻条款（替换原“冻结基线：无”）",
    "docs/tasks.md 与 docs/TODO.md 维护态任务准入规则",
    "未来 M-013+、新平台/新后端/公开 SDK/D-030 门控项的解冻审批流程"
  ],
  "alternatives": [
    "不做范围冻结直接继续规划 M-013（Linux、WinUI 3、ready_when、公开 SDK 等）：在零真实下游拉动下过早锁定接口并增加维护税",
    "仅口头停测而不写入 DECISIONS.md 与 AGENTS.md：未来会话仍会惯性重开主动扩张任务",
    "将整个仓库代码设为全量不可变冻结而不区分维护层：导致常规下游 Bug 修复与安全补丁被迫走繁琐解冻流程"
  ],
  "commit": "本条所在提交",
  "supersedes": []
}
```

[T-162](TODO.md#t-162) · [AGENTS.md](../AGENTS.md) · [D-033](#d-033)
