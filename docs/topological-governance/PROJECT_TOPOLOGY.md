# Project Topology — mygame1

本文件是 mygame1 的项目级拓扑地图，说明项目如何组织为模块网络。

---

## 1. Topology Summary

```text
global_root:    mygame1
main_parents:
  - core_engine      游戏循环、时钟、ECS 骨架
  - world_gen        程序化世界生成（地形/生物群系/资源）
  - entity_system    实体管理（小队/怪物/NPC/属性/物品）
  - combat_system    战斗系统（结算/伤害/技能/状态效果）
  - skill_system     医疗、技能判定和分诊规则
  - ai_system        AI 行为（寻路/怪物行为/阵营关系）
  - rendering        渲染层（输出/显示）
  - ui_system        UI（菜单/HUD/交互提示）
  - interaction_system  城镇、交易、菜单交互规则
  - persistence      存档/读档
  - code_quality_system  Rust 格式、警告、测试和质量门禁

active_work_modes:
  - advance          初期以推进模式为主，搭建各父模块
  - refactor         模块成形后用重构模式整理边界
  - aspect_polish    打磨阶段优化横向切面（如性能、UX 连贯性）
  - doc_debt_cleanup 维护阶段清理旧路径和过期文档
```

---

## 2. Top-Level Nodes

| Node | Purpose | Owner | Main Paths | Status |
| --- | --- | --- | --- | --- |
| core_engine | 游戏主循环、固定时间步、ECS 注册与调度、资源生命周期 | TBD | src/core/ | active |
| world_gen | 程序化世界生成：噪声层→地形→生物群系→资源分布→POI | TBD | src/world/ | active |
| entity_system | 实体定义、属性面板、物品、小队编成、怪物模板 | TBD | src/entity/ | active |
| combat_system | 战斗结算管线：命中→伤害→状态效果→死亡/战利品 | TBD | src/combat/ | active |
| skill_system | 医疗、技能判定和分诊规则 | TBD | src/skill/ | active |
| ai_system | 寻路网格、怪物行为决策、阵营关系、巡逻/追击/逃跑 | TBD | src/ai/ | active |
| rendering | 将世界状态渲染为可显示输出（终端/窗口/像素缓冲） | TBD | src/render/ | active |
| ui_system | 菜单栈、HUD 面板、小队管理界面、日志/消息 | TBD | src/ui/ | active |
| interaction_system | 城镇菜单、交易价格和玩家交互规则 | TBD | src/interaction/ | active |
| persistence | 游戏状态序列化/反序列化、存档文件管理、迁移兼容 | TBD | src/save/ | active |
| governance_system | 拓扑治理文档、游标、账本和检查脚本 | TBD | docs/topological-governance/, tools/ | active |
| code_quality_system | Rust 格式、编译警告、测试和 L4 项目级质量门禁 | TBD | src/, Cargo.toml, Cargo.lock | active |

---

## 3. Parent-Child Communication Rules

**开发态硬规则：**

```
子模块之间不得横向直连。
所有跨子模块通信必须走父级 facade、登记契约、adapter、事件、注册表或 public 接口。
```

具体到 mygame1：

- `core_engine` 是所有父模块的调度根。各系统通过 `core_engine` 注册、获取 tick、发布/订阅事件。
- `entity_system` 不直接调用 `combat_system`。战斗由 `core_engine` 在 tick 中按阶段调度：读取实体状态 → 交给 combat 结算 → 写回实体状态。
- `skill_system` 使用 `combat_system` 暴露的 public 伤势类型做纯规则判定，不持有实体或世界状态。
- `world_gen` 产出世界数据，`ai_system` 读取世界数据做寻路。两者不直接通信，世界数据通过 `core_engine` 持有的世界状态共享。
- `rendering` 读取各系统状态只读视图，不写入。
- `ui_system` 通过事件队列与游戏逻辑交互，不直接调用游戏模块的内部方法。
- `interaction_system` 提供交易、城镇菜单等纯规则；`core_engine` 负责调用这些 public 规则并持有金币、仓库、实体等状态副作用。
- `persistence` 通过 `core_engine` 暴露的序列化接口读写状态，不直接访问各模块内部。

---

## 4. Governance North Star

| Asset | Purpose | Path |
| --- | --- | --- |
| **北极星规则** ★ | **最高优先级执行手册。所有变更必读。** | `docs/topological-governance/GOVERNANCE_RULES.md` |
| Fourth North Star | L4 Operational：治理门禁 + 代码变更门禁全绿才算完成态 | `docs/topological-governance/GOVERNANCE_RULES.md#19-第四北极星l4-operational` |
| Fifth North Star | L5 Playable Vertical Slice：确定性可玩闭环，用一条本地非交互证据链证明最小游戏切片 | `docs/topological-governance/GOVERNANCE_RULES.md#110-第五北极星l5-playable-vertical-slice` |
| Sixth North Star | L6 Expedition Arc：可重复远征弧线，用一条本地非交互证据链证明短程出发、风险、收益、回城和下一次出发钩子 | `docs/topological-governance/GOVERNANCE_RULES.md#111-第六北极星l6-expedition-arc` |
| Seventh North Star | L7 Living Campaign Session：有记忆的可手动连续战役局，同时证明连续远征链、手动局、小队生存、基地层和世界记忆 | `docs/topological-governance/GOVERNANCE_RULES.md#112-第七北极星l7-living-campaign-session` |
| Eighth Milestone | L8 Complete Game Envelope：完整游戏所需的一切进入可运行、可验证、可交付的总目标 | `docs/topological-governance/GOVERNANCE_RULES.md#113-第八北极星l8-complete-game-envelope` |
| Full tree | 物理文件地图 | `docs/topological-governance/PROJECT_TOPOLOGY.md` (本节即为全量树起点) |
| Module tree | 逻辑白箱模块网络 | `docs/topological-governance/` 下的 `TOPOLOGY_MODULE_NODE.md` 文件群 |
| Work mode router | 任务入口路由 | `docs/topological-governance/WORK_MODE_ROUTER.md` |
| Closeout ledger | 拓扑一致性证明账本 | `docs/topological-governance/topology-ledger.ndjson` |
| Governance start protocol | 启动协议 | `docs/topological-governance/AI_START_PROMPT.md` |

## 4.1 Hot Assets

| Asset | Why Hot | Owner |
| --- | --- | --- |
| `docs/topological-governance/CURRENT_CURSOR.yaml` | 当前执行节奏和允许工作范围 | `governance_system` |
| `docs/topological-governance/topology-ledger.ndjson` | closeout 证据账本，供治理脚本读取 | `governance_system` |
| `tools/check-*.ps1` | 治理门禁脚本 | `governance_system` |
| `src/` | Rust 代码质量门禁的真实对象 | `code_quality_system` |

## 5. Execution Depth Policy

每次任务必须声明执行深度，详见 `GOVERNANCE_RULES.md` 第二步第 7 条。

| 深度 | 本项目的典型场景 |
|------|-----------------|
| `light` | 日志宏、错误类型定义、序列化 helper、常量调整 |
| `standard` | 单父模块内功能推进、模块内重构、新增子节点 |
| `heavy` | 跨父模块通信协议、状态机变更、存档格式、战斗管线契约、安全边界 |

---

## 6. Known Cold Docs

| Doc | Why Cold | Replacement Entry |
| --- | --- | --- |
| `references/07-paper-topological-modular-governance.md` | 方法论长文，仅供背景参考 | 日常入口用 `00-operating-model.md` |

---

## 7. Known Old Path Debt

| Path | Current Status | Cleanup Plan |
| --- | --- | --- |
| `topology-ledger.ndjson` | legacy root ledger，含早期混合格式记录 | 保留为历史材料；当前脚本读取 `docs/topological-governance/topology-ledger.ndjson` |

---

## 8. 首轮推进计划 (advance mode)

按拓扑优先级，第一轮推进创建以下模块：

```
1. core_engine     — src/core/     (游戏循环骨架)
2. world_gen       — src/world/    (世界生成器)
3. entity_system   — src/entity/   (实体定义)
4. rendering       — src/render/   (最小可显示)
```

这是最小可运行切片：有引擎、有世界、有实体、能看到东西。

## 9. 下一阶段北极星 (L5 Playable Vertical Slice)

第五北极星的目标是从“所有父节点 active 且 L4 门禁全绿”推进到“本地一条非交互证据链证明最小可玩闭环”。

核心玩家路径：

```text
生成世界 → 生成小队 → 发现或接近目标 → 发生战斗 → 产生结果
→ 输出画面快照 → 记录事件 → 写入存档 → 校验存档
```

下一阶段优先实现：

1. fixed scenario：固定 seed、固定 tick 数、固定初始小队和敌对目标。
2. gameplay evidence：覆盖移动或接敌、战斗结算、伤害/死亡/奖励/状态变化中的至少一项。
3. visibility proof：输出非空渲染快照和事件日志摘要。
4. persistence touchpoint：写入一次存档并校验读档头部。
5. one-command gate：用 `l5_smoke` 或 `tools/run-l5-smoke.ps1` 作为本地 smoke gate。

L5 暂不追求完整教程、长期平衡、图形精美、联网发布或最终形态系统；它追求的是一段可证明、可重复、可退出的游戏胚胎。

当前 L5 落地入口：

- `src/bin/l5_smoke.rs`：固定 seed 生成世界，生成小队和敌对目标，移动接敌，结算战斗，输出 `render_map_snapshot` 快照摘要，记录事件序列，写入并读回存档头。
- `tools/run-l5-smoke.ps1`：本地一键非交互 smoke gate，成功时输出 `L5_SMOKE_OK` 并返回 0。
- 证据基线：路径 `start(41,20) -> moved(40,20) -> target(39,20)`，战斗结果 `damage:true death:true monster_killed:true target_dead:true`，快照 `lines:40 non_blank:197`，存档头 `tick:1 gold:10`。

## 10. 第六北极星路线 (L6 Expedition Arc)

第六北极星的目标是从“一条固定可玩闭环”推进到“一段可重复远征弧线”。L5 证明了游戏胚胎能跑通；L6 要证明这个胚胎已经有短程游玩的动机、节奏和余味。

核心玩家路径：

```text
城镇整备 → 选择远征目标 → 配置小队/装备/补给 → 出发并推进路径
→ 遭遇/发现/战斗 → 完成目标或撤退 → 结算伤亡/战利品/资源
→ 回城处理 → 保存远征报告 → 生成下一次远征钩子
```

L6 的内容支柱：

1. 远征目标板：至少能表达一个目标的类型、地点、成功条件、失败/撤退条件和奖励预期。
2. 出发准备：至少一项准备选择会被记录并影响远征证据，例如装备、补给、队员状态、路线风险或金币投入。
3. 多阶段推进：远征必须经过三个以上阶段，不再只是单步接敌。
4. 结果结算：至少两类状态发生变化，例如伤势/HP、金币、掉落、经验、据点状态、资源、背包或事件日志。
5. 回城余波：远征结束后必须有城镇、交易、治疗、招募、合成、卖出或补给处理中的至少一个触点。
6. 留痕与继承：存档或远征报告必须能读回本次目标、结果和下一次远征钩子。

L6 扩展目标蓝图：

| 层级 | 目标 | 证明方式 |
| --- | --- | --- |
| L6.1 | 一条远征 smoke gate | `L6_EXPEDITION_OK`，包含目标、准备、三阶段推进、遭遇、回城、报告 |
| L6.2 | 目标板从 1 类扩到 3 类 | 目标报告列出目标类型、风险、奖励和成功条件 |
| L6.3 | 路线风险可见 | 报告列出路径阶段、风险评分、遭遇或撤退判断 |
| L6.4 | 回城余波变厚 | 报告列出卖出、治疗、补给、招募、装备调整中的至少两项 |
| L6.5 | 下一次出发钩子 | 报告读回后能看到下一目标、资源缺口、伤员状态或城镇机会 |

L6 实现包拆分：

- ExpeditionPlan：目标类型、位置、准备要求、风险、奖励、成功/失败/撤退条件。
- ExpeditionStage：prepare、depart、approach、encounter、resolve、return、aftermath 等阶段枚举。
- ExpeditionOutcome：HP/伤势/死亡、金币、掉落、经验、据点状态、资源、背包、事件日志等状态变化摘要。
- ExpeditionReport：远征摘要、关键事件序列、快照窗口、存档/报告校验、下一次远征钩子。
- ExpeditionGate：命令输出与失败原因统一入口。

L6 证据矩阵：

| 验收项 | 必须看见的证据 |
| --- | --- |
| L5 回归 | `l5_smoke` 或等价 gate 仍通过 |
| 远征目标 | 目标类型、地点、成功条件、失败/撤退条件 |
| 出发准备 | 装备、补给、金币、队员状态、路线风险或目标优先级中的至少一项 |
| 多阶段推进 | 三个以上阶段或路径片段 |
| 结果结算 | 两类以上可审计状态变化 |
| 回城余波 | 城镇、交易、治疗、招募、合成、卖出或补给处理触点 |
| 可视证明 | 至少一个非空快照和关键事件序列 |
| 留痕继承 | 存档或报告可读回，含目标、结果和下一次钩子 |
| 一键 gate | `L6_EXPEDITION_OK` 和退出码 0 |

建议第一实现路线：

1. `l6_expedition`：新增本地非交互证据 runner，成功输出 `L6_EXPEDITION_OK`。
2. `tools/run-l6-expedition.ps1`：新增一键 gate，并保留 L5 gate 作为回归基线。
3. ExpeditionPlan：固定 seed 下从世界状态选择一个目标，记录目标类型、位置、风险和预期奖励。
4. ExpeditionReport：记录准备、路径阶段、遭遇、结算、回城处理、存档校验和下一次远征钩子。
5. 最小玩法触点：优先串起据点/资源目标、装备或补给选择、一次遭遇结算、一次回城交易/治疗/卖出，以及一次持久化读回。

L6 暂不追求完整战役、任务 UI、剧情演出、长期平衡、联网发布或所有目标类型；它追求的是“玩家为什么出发、如何承受风险、拿到什么、回来后发生什么、为什么还想再出去”的第一条可证明弧线。

当前 L6 落地入口：

- `src/bin/l6_expedition.rs`：本地非交互远征证据 runner，内含 `ExpeditionPlan`、`ExpeditionStage`、`ExpeditionOutcome`、`ExpeditionReport` 和 `ExpeditionGate` 形态，成功输出 `L6_EXPEDITION_OK`。
- `tools/run-l6-expedition.ps1`：一键 gate，先运行 L5 smoke 回归，再运行 L6 expedition gate，成功时同时输出 `L5_SMOKE_OK` 和 `L6_EXPEDITION_OK`。
- 证据基线：目标板 `ClearLair, ScoutResource, RecoverSupply`；选中目标 `ClearLair@41,10`；准备投入 `精良钢剑 / 64 gold / 3 supplies`；路线 `prepare>depart>approach>encounter>resolve>return>aftermath`，`steps:10 risk:17`；战斗 `damage/death/monster_killed/target_dead` 全 true；结果 `gold:140->111`、`hp:100->91`；回城余波 `sale:20 treatment:20 heal:91->110`；快照 `lines:40 non_blank:253`；存档头 `tick:17 gold:111`；下一钩子 `ScoutResource@42,24 risk:4 gold:111 hp:110`。
- 留痕文件：`target/l6_expedition/l6_expedition_save.txt` 和 `target/l6_expedition/l6_expedition_report.txt`。报告可读回 `selected_objective`、`route`、`town_aftermath`、`save_header` 和 `next_hook`。

## 11. 第七北极星路线 (L7 Living Campaign Session)

第七北极星的目标是从“一段可重复远征弧线”推进到“有记忆的可手动连续战役局”。L6 证明了一次远征能成立；L7 要证明玩家可以进入一段连续游玩结构，世界会记住，队伍会承受，小基地会起作用，下一轮选择会因此改变。

核心玩家路径：

```text
创建战役 → 选择基地形态 → 看见目标板/小队/基地/世界记忆
→ 手动做准备选择 → 推进远征 1 → 世界记忆变化
→ 回基地处理小队 → 远征 2 基于记忆生成新选择
→ 建立或使用野外临时据点 → 远征 3 → 保存战役状态 → 读回继续
```

L7 同时吃下五条轴：

1. 连续远征链：至少三次远征共享同一个 campaign state。
2. 真人可手动局：玩家能用明确入口手动进入、选择、推进、处理、保存。
3. 小队生存经营：HP、伤势、补给、装备、死亡/恢复、招募中至少两类影响选择或报告。
4. 基地系统：城镇基地和野外临时据点都被模型支持；基地提供治疗、补给、存储、休整、任务板或撤退点中的若干能力。
5. 世界记忆：据点状态、资源侦察、路线风险、伤员状态、基地位置、城镇机会和目标板变化会被保存并驱动下一轮选择。

L7 的双门验收：

| 门 | 目标 | 证明方式 |
| --- | --- | --- |
| 自动证据门 | 连续三轮远征链和世界记忆 | `l7_campaign_smoke` 或 `tools/run-l7-campaign.ps1` 输出 `L7_CAMPAIGN_OK` |
| 真人可玩门 | 玩家能手动完成一段 session | 手动 session 合同记录入口、可见状态、选择、反馈、保存退出和读回 |

L7 硬完成线：

| 验收项 | 必须看见的证据 |
| --- | --- |
| L5/L6 回归 | `tools/run-l6-expedition.ps1` 或等价回归门仍通过 |
| 三轮连续性 | 至少三次远征共享同一个 campaign state |
| 手动 session | 玩家能启动、看状态、做选择、推进、处理、保存 |
| 小队生存 | 至少两类小队状态影响目标、准备、基地处理或报告 |
| 基地选择 | 城镇基地和野外临时据点均被模型支持，至少一个真实使用 |
| 世界记忆 | 三类以上记忆被保存并影响下一轮目标板或风险 |
| 目标板变化 | 后续目标由前序结果生成、过滤、排序或标注 |
| 持久化 | campaign state 保存、读回、继续 |
| 一键 gate | `L7_CAMPAIGN_OK` 和退出码 0 |

建议第一实现路线：

1. `CampaignState`：持有远征历史、小队状态、基地状态、世界记忆和目标板。
2. `CampaignMemory`：记录据点清理、资源侦察、路线风险、伤员状态、墓碑/损失、基地位置和城镇机会。
3. `BaseState`：支持城镇基地和野外临时据点，提供治疗、补给、存储、休整、任务板或撤退点能力。
4. `CampaignObjectiveBoard`：根据 CampaignMemory 生成或排序下一轮目标。
5. `l7_campaign_smoke`：本地非交互证据 runner，跑通三轮连续远征链并输出 `L7_CAMPAIGN_OK`。
6. `tools/run-l7-campaign.ps1`：一键 gate，先跑 L5/L6 回归，再跑 L7 campaign gate。
7. `ManualSessionContract`：记录手动入口、可见状态、输入选择、反馈、保存退出和恢复条件。

L7 暂不追求完整战役剧情、最终 UI 美术、完整任务编辑器、复杂基地生产链、全量世界模拟、30 分钟正式试玩、发布打包或联网；它追求的是“人能进入一局，做连续选择，世界记住结果，并把这些记忆推回下一轮玩法”的第一条可证明战役结构。

当前 L7 落地入口：

- `src/core/campaign.rs`：共享战役核心，包含 `CampaignState`、`CampaignMemory`、`BaseState`、`SquadSurvivalState`、`CampaignObjectiveBoard`、`ManualSessionContract` 和三轮远征推进规则。
- `src/core/engine.rs`：主游戏内接入 L7，可通过 `o` 切换目标、`p` 准备补给、`g` 推进一次战役远征片段、`v` 建立或使用野外临时据点；F5/F9 会保存和恢复 campaign state。
- `src/render/mod.rs`：显示 L7 campaign HUD，包含目标板、小队生存、基地和世界记忆摘要。
- `src/save/mod.rs`：通过 campaign addendum 保存/读取战役状态，并保持旧 `save_state` 调用兼容。
- `src/bin/l7_campaign_smoke.rs`：本地非交互证据 runner，跑通三轮连续远征并输出 `L7_CAMPAIGN_OK`。
- `tools/run-l7-campaign.ps1`：一键 gate，先运行 L5/L6 回归，再运行 L7 campaign gate。

当前 L7 证据基线：

- 自动门输出 `L7_CAMPAIGN_OK`，并记录三轮连续远征、六类世界记忆、城镇基地与野外临时据点、小队 HP/补给/装备/招募状态、记忆影响目标板、campaign 存档读回和手动 session 合同。
- 真人可玩门并入主游戏，玩家能进入 campaign session、看见 L7 HUD、执行目标选择/准备/远征/据点操作，并通过 F5/F9 保存恢复。
- L7 的持续达成依赖 `tools/run-l7-campaign.ps1`、Rust 门禁和 L4 治理门禁继续全绿。

## 12. 第八北极星路线 (L8 Complete Game Envelope)

第八北极星的目标是从“有记忆的连续战役局”推进到“完整游戏所需的一切进入同一条可运行、可验证、可交付的闭环”。L7 证明玩家能连续做选择，世界能记住；L8 要证明这个项目已经具备一款完整单机游戏的全部关键部件。

核心玩家路径：

```text
主入口 → 新游戏或继续 → 最小引导 → 探索/远征/战斗 → 收益或失败代价
→ 回城/基地整备 → 战略世界推进压力 → 玩家介入或忽视
→ 成长、经济、任务和内容状态变化 → 保存退出 → 读档恢复
→ 阶段性胜利、失败或结局 → 发布候选报告
```

L8 的艰难目的目标：

| 目标 | 具体下限 | 证明方式 |
| --- | --- | --- |
| 完整通关路径 | 至少一条胜利/完成路径和一条失败/崩盘路径 | `L8_COMPLETE_GAME_OK` 报告两类 terminal state |
| 真实游玩长度 | 真人不少于 30 分钟；自动门不少于 40 个有意义决策/事件 | 真人验收记录和自动 transcript |
| 三幕结构 | 开局求生、扩张经营、最终危机，每幕有目标、风险、代价、后果 | QuestArc 和事件日志 |
| 自主世界压力 | 12 个战略回合、4 类压力源、6 次站点/路线变化、2 个未处理恶化后果、2 次介入 | strategic world evidence matrix |
| 内容体量 | 5 类区域、12 个站点、8 类敌人、24 个物品/装备/资源、8 类目标、12 条事件、4 个基地功能、3 类结局/失败 | ContentCatalog 审计 |
| 生存与经济压力 | HP/伤亡/招募、补给/金币/治疗、装备/战利品/修理中至少三组互相施压 | 状态变化和失败原因报告 |
| 可见决策负担 | 目标收益、风险、队伍、资源、世界压力、保存状态都可见 | UI/反馈证据 |
| 音频/UI 占位纪律 | 16 个音频 cue 或音乐场景，10 个 UI 面板/提示/图标/弹窗/过场位置 | AudioUiPlaceholderManifest |
| 持久化韧性 | 主入口、基地、远征中、战略回合后、结局/失败前 5 类保存点 | save/load round trip |
| 发布候选强度 | 版本、运行方式、门禁、已知问题、性能或步进预算、回滚、扩容路线 | release readiness 报告 |

L8 的内容支柱：

1. 主入口：主菜单、新游戏、继续游戏、设置、退出和错误提示。
2. 引导：基础操作、目标、战斗/远征、基地、保存和战略压力能被玩家理解。
3. 核心循环：探索、遭遇、战斗、收益、回城、整备、下一目标、保存恢复完整闭环。
4. L7 继承：campaign state、小队生存、基地、世界记忆和手动 session 继续作为核心输入。
5. 自主战略世界：世界在玩家不介入时也推进威胁、资源、据点、路线和机会。
6. 内容目录：地点、敌人、物品/装备、目标、事件、奖励、基地功能和结局条件都有代表项。
7. 叙事与目标：主线阶段、支线钩子、胜利条件、失败条件和事件日志。
8. 成长与经济：小队、装备、基地、资源、世界优势或威胁能跨阶段变化。
9. UX 与表现：目标、状态、风险、输入、结果、失败原因、保存状态和音画反馈可见。
10. 音频/UI 占位合同：最终音频或 UI 暂时无法添加时，必须有接口、图形占位或文本占位，并附带期望说明、触发场景、替换路线；占位不得影响游戏正常逻辑运行。
11. 持久化、稳定性与发布准备：完整状态读写、长流程 smoke、已知问题、版本和回滚方式都有证据。

L8 的四门验收：

| 门 | 目标 | 证明方式 |
| --- | --- | --- |
| 完整游戏自动证据门 | 从入口模型到阶段性结局/失败的代表性完整流程 | `l8_complete_game_smoke` 或 `tools/run-l8-complete-game.ps1` 输出 `L8_COMPLETE_GAME_OK` |
| 真人完整游戏门 | 玩家能从主入口完成一段可理解的正式游玩路径 | 主游戏入口、引导、战斗/远征、基地、战略压力、保存读回、阶段性结局 |
| 完整游戏内容门 | 完整游戏所需类别都有可运行代表项和扩容路线 | 内容矩阵、音频/UI 占位矩阵和审计报告 |
| 发布候选门 | 版本、运行方式、门禁、已知问题、非目标、回滚和下一路线清楚 | release readiness 报告 |

L8 硬完成线：

| 验收项 | 必须看见的证据 |
| --- | --- |
| 回归基线 | L5、L6、L7 自动门继续通过 |
| 主入口 | 新游戏、继续、设置、退出或等价入口 |
| 引导 | 玩家能理解基础操作、目标、战斗/远征、基地和保存 |
| 完整循环 | 探索/远征、遭遇/战斗、收益/损失、回城/整备、下一目标、保存恢复 |
| 战略世界 | 七个战略回合、三类自动事件、两次介入、三个站点或路线变化 |
| 内容目录 | 地点、敌人、物品/装备、目标、事件、奖励、基地功能、结局条件 |
| 叙事目标 | 主线目标链、阶段性胜利或失败结局、可读事件日志 |
| 成长与经济 | 三类成长/恶化和四类资源/物品流转影响选择 |
| UI/反馈 | 目标、状态、风险、输入提示、结果反馈、失败原因、保存状态可见 |
| 音频/UI 占位 | 缺失最终资源时，有接口或图形占位、期望说明、触发场景、替换路线，且不参与数值结算、AI、存档判定或胜负逻辑 |
| 持久化 | 完整游戏状态保存、读回、继续，含版本兼容说明 |
| 稳定性 | 长流程 smoke、边界失败原因、基础性能或步进预算报告 |
| 发布准备 | release readiness 报告含运行说明、版本、已知问题和回滚方式 |
| 一键 gate | `L8_COMPLETE_GAME_OK` 和退出码 0 |

建议第一实现路线：

1. `CompleteGameState`：汇合 campaign、strategic world、content、progression、settings、save profile 和 completion flags。
2. `MainMenuFlow`：主入口、新游戏、继续、设置、退出和错误提示。
3. `OnboardingFlow`：最小引导步骤、提示、完成标记和跳过策略。
4. `StrategicWorldState`：战略回合、压力源、站点、路线、事件流、介入历史和战略目标。
5. `ContentCatalog`：地点、敌人、物品、装备、目标、事件、奖励、基地功能和结局条件清单。
6. `QuestArc`：主线阶段、支线钩子、胜利条件、失败条件和事件日志。
7. `ProgressionState` 与 `EconomyAndInventory`：成长、恶化、金币、补给、战利品、交易、治疗和装备流转。
8. `AudioUiPlaceholderManifest`：音效、音乐、UI 面板、图标、弹窗、提示和过场占位清单，记录期望说明、触发场景、替换路线和“不影响逻辑”的验证。
9. `CompletePersistence`：完整游戏状态保存、读回、迁移和继续。
10. `ReleaseReadinessReport`：版本、运行方式、门禁结果、已知问题、非目标、回滚方式和下一路线。
11. `l8_complete_game_smoke` 与 `tools/run-l8-complete-game.ps1`：一键完整游戏 gate，成功输出 `L8_COMPLETE_GAME_OK`。

L8 不把联网、多人、云存档、排行榜、创意工坊、DLC、直播服务或跨平台主机认证纳入第一版完成线；也不要求最终商业体量的全部剧情、美术、音乐、动画、UI 美术、平衡、语言本地化或发行商材料。但除了这些外延事项，完整单机游戏所需类别都必须有可运行代表项、验收证据和扩容路线；缺失的音频/UI 必须由占位合同承接，不能让占位干扰游戏逻辑。

当前 L8 状态：

- 第八北极星已由 CURSOR-0077 铺设为完整游戏总目标。
- L8 尚未达成；在 `l8_complete_game_smoke` / `tools/run-l8-complete-game.ps1`、真人完整游戏门、内容门、音频/UI 占位审计和发布候选门跑通前，不得宣称项目达到 L8。
