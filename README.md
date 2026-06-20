# mygame1

单机实时制小队打怪经营游戏。纯 Rust 方案，无成熟游戏引擎。

## 技术路线

- 语言：Rust (stable)
- 渲染：待定（终端 / 像素缓冲 / wgpu，随开发推进决定）
- 世界生成：程序化生成，保证地形、地貌、资源完整性
- 游戏核心：经营小队，讨伐怪物，实时时钟推进

## 项目治理

本项目采用 **拓扑式模块化治理**（topological-modular-governance）。

每次代码变更必须：
1. 先判定工作模式（refactor / advance / aspect_polish / doc_debt_cleanup）
2. 填写拓扑任务卡
3. 遵守父子通信规则（禁止子模块横向直连）
4. Closeout 时证明拓扑一致性

治理文档入口：`docs/topological-governance/AI_START_PROMPT.md`
项目拓扑总图：`docs/topological-governance/PROJECT_TOPOLOGY.md`

## 快速开始

```bash
cargo run
```

## 模块拓扑

```
core_engine → world_gen, entity_system, combat_system, ai_system, rendering, ui_system, persistence
```

详见 `docs/topological-governance/PROJECT_TOPOLOGY.md`。
