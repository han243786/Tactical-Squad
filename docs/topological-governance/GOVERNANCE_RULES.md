# 北极星规则 — 拓扑式模块化治理执行手册

本文件是 mygame1 项目治理的**唯一北极星文档**。所有变更执行者必须遵守本文件中的规则。参考文件（`references/`）提供背景和推理过程，但**本文件拥有最高优先级**。

---

## 一、不可协商规则（Non-Negotiable）

以下规则**不得违反**。任何违反必须立即停止，收缩范围，回到规则。

### 1.1 模式先行

每次长期任务开始前，**必须先命名工作模式**。不得将"继续"当作默认状态。

### 1.2 模块是白箱节点

模块不是文件夹。每个模块必须能说明：输入、输出、owner、public 方法、状态、副作用、测试。

### 1.3 父子通信边

模块间通信路径是**受治理的边**。开发态禁止子模块横向直连。跨子模块通信必须走：

```
父级 facade → 登记契约 → adapter → 事件 → 注册表 → public 接口
```

唯一例外：开发者**显式声明**进入发布性能过渡，且 `RELEASE_TRANSITION_EXCEPTION.md` 已获批，其中必须包含：
- `developer_approved: true`
- 真实审批人
- 明确 A→B 边
- 性能数据证据
- review 日期或过期时间
- rollback 方案

执行者**不得主动提议**进入此例外阶段。

### 1.4 public 方法 owner

当 public 方法对变更有意义时，必须记录其 owner。

### 1.5 双树分离

全量树（物理文件地图）和模块树（逻辑白箱网络）是两棵独立的树，不得混淆。

### 1.6 大树不因体积拆分

**不得仅因为文件大就拆分。** 拆分条件仅限于：定位速度、门禁稳定性、反向查找可靠性**可度量地**受损。

### 1.7 closeout 证明拓扑一致性

closeout 必须证明的是**拓扑一致性**，不只是测试通过。

### 1.8 closed 状态必须证据充分

`status: closed` 必须包含：
- closeout 证据
- 对应的 ledger 行
- 空白 closeout 结果**不可接受**为严格模式证据

### 1.9 第四北极星：L4 Operational

本项目的第四北极星锁定为 **L4 Operational**：治理完成态必须落到项目本地门禁，而不是只停留在文档叙述。

一次治理收口要被视为可继续推进，至少必须证明以下四项门禁全绿：

- scaffold check：治理骨架和必备术语存在
- cursor check：当前游标存在，且 `parent_node` 能在项目拓扑图中找到
- ledger check：当前治理账本存在，且 closeout 行可被脚本读取
- sibling-edge check：没有未批准的子模块横向直连

若四项之一失败，当前节奏不得进入业务推进；必须保持或切回 `doc_debt_cleanup`，先修复治理事实。

任何触碰 Rust 源码的任务，还必须补充项目级代码门禁：

- `cargo fmt --check`
- `cargo check`
- `cargo test`

代码变更的 closeout 若没有这三项证据，只能视为 `closed_with_debt` 或 `needs_mode_jump`，不得宣称已经达到 L4 Operational。

### 1.10 第五北极星：L5 Playable Vertical Slice

本项目的第五北极星锁定为 **L5 Playable Vertical Slice：确定性可玩闭环**。

核心判定句：**项目第一次能用一条本地证据链证明“这是一个可玩的游戏切片”，而不是一组已治理的模块。**

L5 的完成态必须在 L4 Operational 全部门禁继续全绿的前提下，用本地、可重复、非交互的方式跑通以下玩家路径：

```text
生成世界 → 生成小队 → 发现或接近目标 → 发生战斗 → 产生结果
→ 输出画面快照 → 记录事件 → 写入存档 → 校验存档
```

L5 必须至少证明：

- fixed scenario：固定 seed、固定 tick 数、固定初始小队和敌对目标，每次运行结果稳定。
- gameplay loop：证据链覆盖移动或接敌、战斗结算、伤害/死亡/奖励/状态变化中的至少一项、事件日志变化。
- visibility proof：通过 `render_map_snapshot` 或同等 public 接口输出非空地图快照，证明世界状态能被看见。
- persistence touchpoint：证据链至少写入一次存档，并用 persistence public 契约校验读档头部。
- one-command gate：必须存在一个本地命令或脚本，能在无人交互下运行整条证据链，并用退出码表达通过或失败。
- evidence capture：closeout 必须记录命令、关键输出摘要、Rust 门禁和 L4 治理门禁结果。

L5 的非目标：

- 不要求图形界面精美。
- 不要求完整新手教程。
- 不要求长期数值平衡。
- 不要求真实手动游玩 30 分钟。
- 不要求联网、发布或打包。
- 不要求所有系统都达到最终形态。

L5 的第一实现游标应优先建立 `l5_smoke` 或 `tools/run-l5-smoke.ps1` 这类证据核心，而不是先扩展 UI 或新增大量玩法。该 smoke gate 和证据链真正落地前，任何任务都不得宣称项目已经达到 L5。定义第五北极星本身只说明下一阶段目标，不等同于完成 L5。

### 1.11 第六北极星：L6 Expedition Arc

本项目的第六北极星锁定为 **L6 Expedition Arc：可重复远征弧线**。

核心判定句：**项目第一次能证明“玩家有一个短程出发理由、途中风险、可见收益、回城处理和下一次出发钩子”，而不只是一次固定战斗闭环。**

L6 的完成态必须在 L4 Operational 和 L5 Playable Vertical Slice 继续全绿的前提下，用本地、可重复、非交互的方式跑通以下短程游玩路径：

```text
城镇整备 → 选择远征目标 → 配置小队/装备/补给 → 出发并推进路径
→ 遭遇/发现/战斗 → 完成目标或撤退 → 结算伤亡/战利品/资源
→ 回城处理 → 保存远征报告 → 生成下一次远征钩子
```

L6 必须至少证明：

- L5 regression：`l5_smoke` 或等价 L5 gate 继续通过，证明第六北极星没有破坏可玩闭环基线。
- expedition objective：远征必须有明确目标、目标类型、成功条件和失败/撤退条件。目标可以来自据点、资源、悬赏、侦察、护送、清剿或补给需求，但不得只是“移动到某格并打一刀”。
- preparation pressure：出发前至少存在一项可记录的准备选择，例如装备、补给、金币投入、队员状态、路线风险或目标优先级。
- multi-step arc：证据链至少覆盖三个阶段或路径片段，例如出发、接近、遭遇、结算、返程/撤退中的三项以上。
- consequence surface：结果必须改变至少两类可审计状态，例如 HP/伤势/死亡、金币、战利品、经验、据点状态、资源、背包、城镇交易或事件日志。
- town aftermath：远征后必须有一个回城处理触点，例如交易、治疗、招募、合成、卖出战利品、补给消耗或城镇菜单结算。
- visibility and report：必须输出远征摘要、关键事件序列和至少一个非空可视快照；推荐输出出发前/目标点/回城后的对比摘要。
- persistence and carryover：必须写入存档或远征报告，并用 public persistence 契约读回校验；报告中必须能看见本次远征的目标、结果和下一次远征钩子。
- one-command gate：必须存在本地命令或脚本，能在无人交互下运行整条 L6 证据链，成功输出 `L6_EXPEDITION_OK` 并以退出码表达通过或失败。
- content extensibility：第一版可以仍是 smoke，但必须把远征目标、阶段、结果或报告做成可扩展结构，避免把 L6 写死成另一个单场景演示。

L6 的扩展目标包分为硬完成线和野心梯度：

- 硬完成线：一次 L6 证据链必须证明“目标可选、出发有准备、路上有推进、遭遇有结果、回城有处理、报告可读回、下一次出发有钩子”。缺任一项不得宣称 L6 完成。
- 野心梯度：L6 允许分阶段膨胀内容，但每个阶段都必须保留本地非交互证据门，不允许只堆静态设定或口头叙事。

L6 推荐的野心梯度：

1. L6.1 Expedition Smoke Gate：建立 `l6_expedition` 和 `tools/run-l6-expedition.ps1`，证明一条远征闭环。
2. L6.2 Objective Board：远征目标板至少支持三类目标原型，例如清剿据点、侦察资源、回收战利品/补给。
3. L6.3 Route Risk：远征路径至少有风险评分、阶段推进、遭遇点或撤退判断中的两项，证明路线不是瞬移。
4. L6.4 Town Aftermath：回城后至少触发两种处理面，例如卖出战利品、治疗伤势、补给消耗、招募或装备调整。
5. L6.5 Carryover Hook：远征报告必须生成下一次目标、风险提示、资源缺口、伤员状态或城镇机会中的至少一类后续钩子。

L6 推荐的实现包：

- ExpeditionPlan：描述目标类型、地点、准备要求、风险、奖励预期、成功/失败/撤退条件。
- ExpeditionStage：描述远征阶段，例如 prepare、depart、approach、encounter、resolve、return、aftermath。
- ExpeditionOutcome：描述状态变化，例如伤亡、金币、掉落、据点状态、资源、经验、事件日志。
- ExpeditionReport：描述本次远征摘要、关键事件、可视快照、存档/报告校验和下一次钩子。
- ExpeditionGate：统一输出 `L6_EXPEDITION_OK`、关键证据摘要和失败原因。

L6 的 closeout 必须给出证据矩阵，逐项标明：L5 回归、远征目标、出发准备、多阶段推进、结果结算、回城余波、可视快照、报告/存档读回、下一次钩子、一键 gate。

L6 的非目标：

- 不要求完整战役、主线剧情或长期 Roguelike 元进程。
- 不要求复杂任务 UI、对话树、剧情演出或教程化引导。
- 不要求经济、掉落、AI、医疗和装备系统达到最终平衡。
- 不要求地图全域探索、全据点清理或 30 分钟手动试玩证明。
- 不要求图形界面精美、打包发布、联网或平台适配。
- 不要求一次性实现所有远征目标类型；先证明一条可扩展远征弧线。

L6 的第一实现游标应优先建立 `l6_expedition` 或 `tools/run-l6-expedition.ps1` 这类本地证据核心。推荐从“城镇整备 + 选择一个据点/资源目标 + 多阶段路径推进 + 遭遇结算 + 回城卖出或治疗 + 保存远征报告”开始，而不是先扩展大量静态内容、UI 或平衡表。该 gate 和证据链真正落地前，任何任务都不得宣称项目已经达到 L6。定义第六北极星本身只说明下一阶段目标，不等同于完成 L6。

### 1.12 第七北极星：L7 Living Campaign Session

本项目的第七北极星锁定为 **L7 Living Campaign Session：有记忆的可手动连续战役局**。

核心判定句：**项目第一次证明：玩家能手动进入一局连续远征，小队会受伤和成长，城镇或野外临时据点会承载基地功能，世界会记住远征结果，并用这些记忆驱动下一轮选择。**

L7 同时吃下五条轴：

- Campaign Chain：至少三次连续远征共享同一个 campaign state，每次远征都能影响下一次选择。
- Human Playable Session：存在一个真人可手动进入、可理解、可保存退出的最小游玩局。
- Squad Survival：小队状态进入决策，至少覆盖 HP/伤势/补给/装备/死亡/招募中的两类。
- Base Layer：基地系统同时支持城镇基地和野外临时据点模型；完成证据中至少真实使用其中一种，并证明另一种可被创建或选择。
- World Memory：世界记忆会保存并影响后续目标，至少覆盖据点状态、资源/路线情报、伤员/队伍状态、基地位置、目标板变化中的三类。

L7 的完成态必须同时通过两个硬门：

1. 自动证据门：`l7_campaign_smoke` 或 `tools/run-l7-campaign.ps1` 在无人交互下跑通至少三轮连续远征，成功输出 `L7_CAMPAIGN_OK`。
2. 真人可玩门：存在一条手动 session 合同，证明玩家能启动游戏、看见当前目标/小队/基地状态、做准备选择、推进远征、触发遭遇或回城处理、保存并退出。

L7 自动证据门必须跑通以下路径：

```text
创建战役 → 选择基地形态 → 远征 1 → 写入世界记忆
→ 回基地处理小队 → 远征 2 基于记忆生成新选择
→ 建立或使用野外临时据点 → 远征 3 → 保存战役状态 → 读回继续钩子
```

L7 真人可玩门必须证明：

- session entry：玩家可以用一个明确入口进入 campaign session。
- visible state：界面或终端输出能看见目标板、小队状态、基地状态和世界记忆摘要。
- meaningful choice：玩家至少能做两类准备或策略选择，例如目标选择、装备/补给、基地使用、治疗/招募、撤退/继续。
- playable loop：玩家能手动推进一次远征片段，并触发遭遇、回城处理或保存中的至少两项。
- save and resume：玩家能保存并退出，读回后仍能看见 campaign state。

L7 的硬完成线：

- 连续性：至少三次远征共享同一个 campaign state。
- 手动性：真人可手动 session 能完成准备、推进、处理、保存。
- 小队生存：至少两类小队状态影响决策或报告。
- 基地选择：城镇基地和野外临时据点都被模型支持，其中至少一个在证据链中真实使用，另一个至少能被创建、选择或报告。
- 世界记忆：至少三类世界记忆被保存，并影响下一轮目标板或风险。
- 目标板变化：后续目标不是静态列表，而是由前序结果生成、过滤、排序或标注。
- 持久化：campaign state 可保存、读回、继续。
- 一键回归：L5、L6、L7 自动门都能本地跑通。

L7 推荐的实现包：

- CampaignState：战役级状态，持有远征历史、小队状态、基地状态、世界记忆和目标板。
- CampaignMemory：记录据点清理、资源侦察、路线风险、伤员状态、墓碑/损失、基地位置和城镇机会。
- BaseState：表达城镇基地和野外临时据点，提供治疗、补给、存储、休整、任务板或撤退点能力。
- SquadSurvivalState：表达 HP、伤势、补给、装备、死亡/恢复、招募和休整需求。
- CampaignObjectiveBoard：根据 CampaignMemory 生成或排序下一轮目标。
- ManualSessionContract：描述手动入口、可见状态、输入选择、反馈、保存退出和恢复条件。
- CampaignGate：统一输出 `L7_CAMPAIGN_OK`、连续远征摘要、手动 session 合同摘要和失败原因。

L7 的非目标：

- 不要求完整战役剧情、长篇主线、结局或完整任务编辑器。
- 不要求最终 UI 美术、复杂教程、完整键位体系或 30 分钟正式试玩。
- 不要求所有基地建筑、生产链、NPC 日程、经济系统或 AI 战术都最终化。
- 不要求所有小队生存机制都完整平衡；先证明状态会影响选择。
- 不要求世界模拟全自动活起来；先证明世界记忆能驱动连续三轮选择。
- 不要求发布、联网、打包或跨平台适配。

L7 的第一实现游标应优先建立 `l7_campaign_smoke`、`tools/run-l7-campaign.ps1` 和最小手动 session 合同。该 gate 真正跑通前，任何任务都不得宣称项目已经达到 L7。定义第七北极星本身只说明下一阶段目标，不等同于完成 L7。

当前 L7 达成基线：

- `src/core/campaign.rs` 提供共享 `CampaignState`、`CampaignMemory`、`BaseState`、`SquadSurvivalState`、`CampaignObjectiveBoard` 和 `ManualSessionContract`。
- 主游戏通过 `GameEngine::initialize_campaign_session` 进入 L7 campaign session，并通过 `o`、`p`、`g`、`v` 提供目标切换、准备补给、推进远征和野外据点操作。
- `F5/F9` 通过 persistence 的 campaign addendum 保存和恢复 campaign state。
- `src/bin/l7_campaign_smoke.rs` 和 `tools/run-l7-campaign.ps1` 是 L7 自动证据门；成功输出 `L7_CAMPAIGN_OK` 时，必须同时证明 L5/L6 回归、三轮连续远征、三类以上世界记忆、城镇基地与野外临时据点、小队生存状态、目标板记忆影响、手动 session 合同和 campaign 读回。
- CURSOR-0076 之后，只有当 `tools/run-l7-campaign.ps1`、Rust 门禁和 L4 治理门禁继续通过时，才可宣称 L7 Living Campaign Session 仍处于达成态。

### 1.13 第八北极星：L8 Complete Game Envelope

本项目的第八里程碑 / 第八北极星锁定为 **L8 Complete Game Envelope：完整游戏所需的一切进入可运行、可验证、可交付的总目标**。

核心判定句：**项目第一次证明：它不只是一个可玩战役原型，而是一款完整单机游戏所需的全部关键部件都已经进入同一条可运行闭环；玩家能从主入口开始，经历引导、探索、战斗、战役、战略压力、成长、保存恢复、失败或结局，并看到足够完整的内容、界面、反馈、稳定性和发布准备证据。**

L8 比 L7 更大胆，因为它不再只扩一条系统轴。L7 证明“有记忆的连续战役局”成立；L8 要把完整游戏所需的一切纳入治理：不是要求所有内容都达到最终商业体量，而是要求每个完整游戏必需域都有可玩的第一版、明确的验收证据和继续扩容的治理入口。

L8 的目的必须落在一组具体、艰难、可验收的目标上。以下 hard purpose goals 是 L8 的真正靶心，未来任何 `L8_COMPLETE_GAME_OK` 都必须逐项报告：

1. 完整通关路径：玩家能从主入口进入新游戏或读档，经历至少三个阶段的战役弧线，并抵达一个阶段性胜利、失败或结局状态；自动门必须证明至少一条胜利/完成路径和一条失败/崩盘路径。
2. 真实游玩长度：真人验收目标为一段不少于 30 分钟的可理解游玩路径；自动证据门必须生成至少 40 个有意义的决策/事件记录，避免只跑一个短脚本冒充完整游戏。
3. 三幕结构：L8 必须具备开局求生、扩张经营、最终危机三段节奏；每一幕至少有一个独立目标、一个风险来源、一个资源或小队代价，以及一个影响下一幕的后果。
4. 自主世界压力：战略世界至少推进 12 个战略回合，包含 4 类压力源、6 次站点/路线状态变化、2 个未处理压力的恶化后果，以及 2 次玩家介入改变世界走向。
5. 内容体量下限：内容目录至少包含 5 类地形/区域语义、12 个站点或地点、8 类敌人/遭遇、24 个物品/装备/资源条目、8 类目标、12 条事件、4 个基地功能或升级、3 类结局/失败状态。
6. 艰难生存与经济：HP、伤势、死亡或招募，补给、金币、交易或治疗，装备、战利品或修理中至少三组系统会互相施压；错误选择必须可能导致资源枯竭、队伍崩盘、基地受损或任务失败。
7. 可见决策负担：玩家每轮必须能看见目标收益、风险、队伍状态、资源压力、世界压力和保存状态；关键选择不能只藏在日志里。
8. 音频/UI 占位纪律：至少 16 个音频 cue 或音乐场景、10 个 UI 面板/提示/图标/弹窗/过场位置进入 `AudioUiPlaceholderManifest`；缺失最终资源时必须有占位、期望说明、触发场景、替换路线和不影响逻辑的证明。
9. 持久化韧性：完整游戏状态至少覆盖主入口、基地、远征中、战略回合后、结局/失败前 5 类保存点；读回后必须能继续，坏档或旧档必须有明确错误或兼容策略。
10. 发布候选强度：L8 必须产出 release readiness 报告，包含版本、运行方式、完整门禁、已知问题、性能或步进预算、回滚方式和下一轮内容扩容路线；自动长流程不得依赖人工输入或调试开关。

L8 同时吃下十七条轴：

- Game Entry：主菜单、新游戏、继续游戏、设置、退出和错误提示必须存在或有等价入口。
- Onboarding：玩家第一次进入时能理解移动、目标、战斗、远征、基地、保存和战略压力的最小引导。
- Core Loop：探索、遭遇、战斗、收益、回城、整备、下一目标、保存恢复形成完整闭环。
- Living Campaign：L7 的 campaign state、小队生存、基地、世界记忆和手动 session 继续作为核心输入。
- Autonomous Strategic World：世界会在玩家不介入时推进威胁、资源、据点、路线和机会，并反推目标板。
- Content Catalog：至少覆盖地形/地点、敌人、物品/装备、目标、事件、奖励、基地功能和结局条件的可扩展内容目录。
- Quest And Narrative Arc：存在主线目标、阶段性目标、失败/胜利条件、事件文本和至少一个可达成结局。
- Progression：小队、装备、资源、基地、世界状态或战略优势中至少三类能跨局内阶段成长或恶化。
- Combat And AI：敌人、遭遇、伤害、死亡/撤退、风险、奖励和可解释 AI 行为形成可测试闭环。
- Economy And Items：金币、补给、战利品、交易、治疗、装备或制造中至少四类进入可审计流转。
- UX And Accessibility：玩家能看懂当前目标、状态、风险、输入、反馈、失败原因和保存状态；设置入口覆盖音量/显示/输入或等价选项。
- Presentation：画面、文本反馈、节奏反馈、音效/音乐占位或等价提示形成统一游戏表达，不再只是调试输出。
- Audio And UI Placeholder Contract：音频和 UI 若无法直接加入最终资源，必须用接口、图形占位或文本占位替代；占位必须附带期望音频/UI 的文字说明、触发场景和替换路线，并且不得影响游戏正常逻辑运行。
- Persistence And Profiles：新建、保存、读回、继续、失败后重开和版本兼容策略都有证据。
- Stability And Performance：长流程 smoke、错误处理、边界状态和基础性能预算可被本地检查。
- Packaging And Release Readiness：存在本地发布包或发布候选清单，包含运行说明、已知问题、版本号和回滚方式。
- Governance Evidence：所有完成态必须由一键证据门、真人验收门和 closeout ledger 同时支撑。

L8 的完成态必须同时通过四个硬门：

1. 完整游戏自动证据门：`l8_complete_game_smoke` 或 `tools/run-l8-complete-game.ps1` 在无人交互下跑通从主入口模型到结局/失败的代表性完整流程，包含 L5/L6/L7 回归、战略世界推进、内容目录抽检、保存读回、设置/入口检查、音频/UI 占位审计、稳定性摘要，并成功输出 `L8_COMPLETE_GAME_OK`。
2. 真人完整游戏门：主游戏可被玩家从入口启动，完成至少一段可理解的正式游玩路径：新游戏或读档、看见目标、完成引导、远征或战斗、基地处理、战略压力选择、保存退出、读档恢复、达成失败或阶段性结局。
3. 完整游戏内容门：内容不要求最终体量，但必须覆盖完整游戏所需类别；每类至少有一个可玩、可见、可保存或可报告的代表项，并能通过内容清单审计。
4. 发布候选门：存在本地 release readiness 报告或脚本输出，列出版本、运行方式、门禁结果、已知缺口、非目标、回滚方式和下一轮扩容路线。

L8 自动证据门必须跑通以下路径：

```text
启动主入口模型 → 新建或读入 L7 campaign state → 完成最小引导检查
→ 进入探索/远征/战斗闭环 → 获得收益或承受失败代价 → 回到基地整备
→ 推进战略世界若干回合 → 世界自动生成压力/机会 → 玩家介入或忽视
→ 更新任务/目标/内容目录状态 → 触发成长、经济、物品或基地变化
→ 保存完整游戏状态 → 读回继续 → 达成阶段性结局或失败状态
→ 输出内容矩阵、稳定性矩阵、发布候选摘要 → 输出 L8_COMPLETE_GAME_OK
```

L8 的硬完成线：

- 回归基线：L5、L6、L7 自动门继续通过。
- 主入口：主菜单或等价入口覆盖新游戏、继续、设置、退出。
- 引导：玩家能理解基础操作、目标、战斗/远征、基地和保存。
- 完整循环：探索/远征、遭遇/战斗、收益/损失、回城/整备、下一目标、保存恢复全部可走通。
- 战略世界：至少七个战略回合、三类自动事件、两次介入、三个站点或路线变化，并被完整游戏流程使用。
- 内容目录：地点、敌人、物品/装备、目标、事件、奖励、基地功能、结局条件都有代表项。
- 叙事目标：至少一个主线目标链、一个阶段性胜利或失败结局、一个可读事件日志。
- 成长与经济：至少三类成长/恶化和四类资源/物品流转被记录并影响选择。
- UI/反馈：玩家可见目标、状态、风险、输入提示、结果反馈、失败原因和保存状态。
- 音频/UI 占位：缺失的最终音频或 UI 必须有接口或图形占位、期望说明、触发场景和替换路线；占位不得参与数值结算、AI、存档判定或胜负逻辑。
- 持久化：完整游戏状态可保存、读回、继续，并保留版本兼容说明。
- 稳定性：长流程 smoke 通过，边界失败有清晰原因，基础性能或帧/步进预算有报告。
- 发布准备：本地 release readiness 报告存在，包含运行说明、版本、已知问题和回滚方式。
- 一键 gate：`tools/run-l8-complete-game.ps1` 或等价入口输出 `L8_COMPLETE_GAME_OK` 并退出码为 0。

L8 推荐的实现包：

- CompleteGameState：总状态，汇合 campaign、strategic world、content、progression、settings、save profile 和 completion flags。
- MainMenuFlow：主入口、新游戏、继续、设置、退出和错误提示。
- OnboardingFlow：最小引导步骤、提示、完成标记和跳过策略。
- StrategicWorldState：战略层状态，持有战略回合、压力源、站点、路线、事件流、介入历史和下一轮战略目标。
- ContentCatalog：地点、敌人、物品、装备、目标、事件、奖励、基地功能和结局条件清单。
- QuestArc：主线阶段、支线钩子、胜利条件、失败条件和事件日志。
- ProgressionState：小队、装备、基地、资源、世界优势或威胁的成长/恶化。
- EconomyAndInventory：金币、补给、战利品、交易、治疗、装备或制造的审计流。
- GameFeedbackSurface：目标、状态、风险、输入、结果、失败原因和保存状态的可见反馈。
- AudioUiPlaceholderManifest：记录音效、音乐、UI 面板、图标、弹窗、提示和过场占位；每个占位包含期望说明、触发场景、替换路线和“不影响逻辑”的验证。
- SettingsProfile：音量、显示、输入或等价设置。
- CompletePersistence：完整游戏状态保存、读回、迁移和继续。
- ReleaseReadinessReport：版本、运行方式、门禁结果、已知问题、非目标、回滚方式和下一路线。
- CompleteGameGate：统一输出 `L8_COMPLETE_GAME_OK`、完整流程摘要、内容矩阵、稳定性矩阵和失败原因。

L8 的非目标只允许排除完整单机游戏第一版之外的外延事项：

- 不要求联网、多人、云存档、排行榜、创意工坊、DLC、直播服务或跨平台主机认证。
- 不要求最终商业体量的全部剧情、美术、音乐、动画、UI 美术、平衡、语言本地化或发行商材料；但缺失音频/UI 必须用占位合同承接，不能空缺。
- 不要求一次性填满所有地图、敌人、装备、任务和结局；但每个完整游戏必需类别必须有可运行代表项和扩容路线。
- 不要求世界 AI 完全自由；第一版可以是确定性战略时钟，但必须产生可审计的非玩家后果并进入完整游戏流程。

L8 的第一实现游标应优先建立 `l8_complete_game_smoke`、`tools/run-l8-complete-game.ps1`、完整游戏内容矩阵、主入口/设置/引导入口、战略世界最小接入、音频/UI 占位清单、完整持久化和 release readiness 报告。该 gate 真正跑通前，任何任务都不得宣称项目已经达到 L8。定义第八北极星本身只说明下一阶段目标，不等同于完成 L8。

---

## 二、默认工作流（10 步）

每次变更按以下顺序执行：

```
1. 盘点  →  2. 安装骨架  →  3. 检查骨架  →  4. 判定模式  →  5. 定位影响范围
       →  6. 绘制拓扑切片  →  7. 选择执行深度  →  8. 在切片内执行  →  9. 模式跳转
             →  10. closeout
```

### 步骤 1：只读盘点

接入项目时，用 `inventory-topology.ps1` 盘点现实：顶层目录、源码文件数、最大文件、候选入口、已有治理文件。

### 步骤 2：安装骨架

用 `bootstrap-topological-governance.ps1` 安装模板和脚本。已有文件不会被覆盖，除非显式加 `-Force`。

### 步骤 3：检查骨架完整性

用 `check-topological-governance.ps1` 检查。字段填写后使用 `-Strict`。

### 步骤 4：判定工作模式

四种模式必选其一：

| 模式 | 使用场景 | 拓扑效果 |
|------|---------|----------|
| `refactor` | 行为应保持等价，只调整结构 | 重排既有节点和边 |
| `advance` | 新增能力或端口 | 创建或扩展节点和端口 |
| `aspect_polish` | 优化横向切面 | 分叉拓扑镜像→优化→裁剪 |
| `doc_debt_cleanup` | 清理旧路径或过期引用 | 修复地图准确性，不做功能开发 |

### 步骤 5：定位影响范围

确定：受影响的父模块、子节点、public 方法、状态 owner、外部端口、测试、文档。

### 步骤 6：绘制拓扑切片

画出本轮影响的内容：节点、边、允许的通信、禁止的横向连接、旧/新路径关系。

### 步骤 7：选择最小充分执行深度 ★

**每条任务必须声明执行深度：**

| 深度 | 适用范围 | 开销 |
|------|---------|------|
| `light` | 纯 helper / DTO / 映射 / validation / 格式化 / 日志 | 最小任务卡，简化 closeout |
| `standard` | 常规功能推进、模块内重构、单父模块变更 | 完整任务卡 + 标准 closeout |
| `heavy` | 跨父模块、状态机、锁、持久化、外部 API、安全边界、public schema | 完整任务卡 + heavy closeout + 严格门禁全过 |

**升档触发器**——light 任务命中以下任一条件，必须升为 standard 或 heavy：

- 改 public API / route / schema / event / command / capability / UI surface
- 改状态、锁、持久化、事务、权限、安全边界
- 改模块父子关系或 public owner
- 删除旧代码、旧入口、旧契约、旧测试、旧当前态文档
- 影响多个父级模块
- 无法一句话说清 rollback

### 步骤 8：在拓扑切片内执行

只在声明的 `allowed_scope` 内做变更。不得越界。

### 步骤 9：模式跳转

如果需要临时切换模式：

```
jump_from:    当前模式
jump_to:      目标模式
reason:       为什么必须跳
return_condition:  何时跳回
allowed_scope:     跳转期间的允许范围
```

### 步骤 10：closeout

证明代码、模块树、全量树、契约、测试、文档、旧路径一致。

---

## 三、必产出清单

### 3.1 计划阶段产出

- work_mode
- parent_boundary
- affected_nodes_and_edges
- public_methods_or_ports
- old_new_topology_relation
- gates
- next_step

### 3.2 closeout 阶段产出

- topology_slice_changed
- public_surface_result
- parent_child_rule_result
- full_tree_module_tree_sync_result
- tests_or_smoke_result
- old_path_status
- residual_risks

### 3.3 接入阶段产出

- inventory_summary
- files_installed_or_skipped
- scaffold_check_result
- strict_check_result（字段填写后）
- cursor_check_result
- ledger_check_result
- first_parent_node_to_fill
- first_task_card_to_use

---

## 四、Closeout 结果

`result` 必须是以下四者之一：

| 结果 | 含义 |
|------|------|
| `closed` | 全部通过，有 ledger 行，有证据 |
| `closed_with_debt` | 有已记录的残余债务 |
| `blocked` | 被未知或不可控条件阻塞 |
| `needs_mode_jump` | 需要切换到另一种模式 |

`status: closed` 时，以下字段不得为空：`old_paths`、`full_tree`、`module_tree`、`tests_or_smoke`。

---

## 五、验证流水线

项目填写真实字段后，按以下顺序运行 L4 级检查：

```powershell
# 1. 骨架完整性（-Strict 校验 schema、必填字段、父节点、真实路径、closeout 证据）
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check-topological-governance.ps1 -ProjectRoot . -Strict

# 2. 游标检查（parent_node 必须存在于项目拓扑图）
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check-topology-cursor.ps1 -ProjectRoot .

# 3. Ledger 检查（运行态不允许空白账本）
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check-topology-ledger.ps1 -ProjectRoot .

# 4. 横向直连检查（扫描任务卡、节点卡、项目拓扑、游标、closeout）
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check-forbidden-sibling-edges.ps1 -ProjectRoot .
```

注意：`check-topology-ledger.ps1 -AllowEmpty` 仅在刚 bootstrap、尚未产生第一条 closeout 时允许临时使用。

第四北极星的治理基线就是以上四项本地治理门禁全部通过。任何后续任务若改变游标、账本、拓扑图、模块 owner 或父子通信规则，closeout 必须重新给出这四项结果。任何后续任务若触碰 Rust 源码，closeout 还必须给出 `cargo fmt --check`、`cargo check`、`cargo test` 的项目级代码门禁结果。

---

## 六、幻觉阻断点

遇到以下信号**立即停止**，缩小范围，回到拓扑卡：

- 引用的文件不存在
- 声称的 public 方法搜不到
- 说"无影响"但工作模式影响了节点或边
- 说"只是文档"但实际改了接口、状态、路径或模块 owner
- 子模块直接调用 sibling
- 游标中 `parent_node` 在项目拓扑图中不存在
- 空 closeout 被当成完成态
- 用 `bot`、`trust me` 或空泛说明伪造 release-transition 例外
- 一次性问题被混入长期递归状态
- `full_tree` / `module_tree` / `tests_or_smoke` 为空但 `result` 是 `closed`

---

## 七、与相邻包的分工

| 包 | 职责 | 本包做什么 |
|----|------|-----------|
| `topological-modular-governance` | 判定哪里能动、动哪条边、谁是父级、怎么证明拓扑没坏 | ← 本包 |
| `modular-refactor` | 具体执行模块抽离、整理、保持行为等价 | 确立边界后交给它执行 |
| `heavy-scale-exploitation-governance-1` | 建完整重型治理（GP、矩阵、多级门禁） | 需要时组合使用 |

---

本文件从 `topological-modular-governance` 的 SKILL.md 提取，已移除所有平台特定引用。参考文件 `references/00-07` 提供完整的推理过程和方法论背景。
