//! mygame1 — 单机实时制小队打怪经营游戏。
//!
//! ## 治理体系
//! 拓扑式模块化治理 (topological-modular-governance)
//! 北极星: docs/topological-governance/GOVERNANCE_RULES.md
//!
//! ## 模块拓扑
//! ```
//! core_engine (根)
//!   ├── world_gen      — 程序化世界生成
//!   ├── entity_system  — 实体/属性/物品
//!   ├── combat_system  — 战斗结算管线
//!   ├── ai_system      — 怪物行为/寻路
//!   ├── rendering      — 终端渲染
//!   ├── ui_system      — 事件队列/HUD
//!   └── persistence    — 存档/读档
//! ```
//!
//! 通信规则: 子模块通过 engine 持有的共享状态交互，严禁横向直连。

use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use mygame1::core::engine::GameEngine;
use mygame1::entity::stats::{Attributes, EntityKind};
use mygame1::entity::{item, Entity};
use mygame1::ui::Event;
use mygame1::world::generator::WorldGenerator;
use mygame1::world::{WORLD_HEIGHT, WORLD_WIDTH};
use std::io::stdout;

fn main() {
    // 设置终端标题
    let _ = execute!(
        stdout(),
        crossterm::terminal::SetTitle("mygame1 — 小队打怪经营")
    );
    eprintln!("=== mygame1 — 小队打怪经营 ===");
    eprintln!("治理: topological-modular-governance");
    eprintln!();

    // 1. 创建引擎
    let mut engine = GameEngine::new();

    // 2. 生成世界（advance: world_gen）
    let seed: u64 = 12345;
    let mut world_gen = WorldGenerator::new(seed);
    world_gen.generate(&mut engine.world);

    eprintln!(
        "世界生成完毕: {}x{} tiles, {} 资源点, seed={}",
        engine.world.width,
        engine.world.height,
        engine.world.resources.len(),
        engine.world.seed
    );

    // 3. 生成小队（advance: entity_system）
    let squad_names = ["剑士·亚瑟", "游侠·莉娜", "牧师·加鲁", "法师·艾琳"];
    for &name in &squad_names {
        let mut equipment = item::EquipmentSet::default();
        equipment.equip(item::Equipment::rusty_sword());
        equipment.equip(item::Equipment::leather_armor());

        engine.entities.spawn(Entity {
            id: 0,
            name: name.to_string(),
            kind: EntityKind::SquadMember,
            attrs: Attributes::squad_default(),
            alive: true,
            pos: (
                (WORLD_WIDTH / 2 + (name.len() as isize - 10) as usize) % WORLD_WIDTH,
                (WORLD_HEIGHT / 2 + (name.len() as isize % 6) as usize) % WORLD_HEIGHT,
            ),
            equipment,
        });
    }

    // 4. 从据点生成怪物（advance: entity_system — 怪物模板）
    let lairs = engine.world.lairs.clone(); // 避免借用冲突
    let mut monster_count = 0u32;

    for lair in &lairs {
        let (base_name, hp_range, atk, def, spd, count_range) = match lair.difficulty {
            mygame1::world::terrain::LairDifficulty::Weak => ("哥布林", (20, 30), 8, 3, 3, (2, 3)),
            mygame1::world::terrain::LairDifficulty::Medium => {
                if lair.id % 2 == 0 {
                    ("骷髅兵", (40, 50), 12, 5, 2, (2, 3))
                } else {
                    ("森林狼", (35, 45), 10, 4, 6, (2, 3))
                }
            }
            mygame1::world::terrain::LairDifficulty::Strong => {
                ("石像鬼", (55, 70), 14, 8, 2, (1, 2))
            }
        };

        let count =
            lair.id as u32 % (count_range.1 - count_range.0 + 1) as u32 + count_range.0 as u32;
        for i in 0..count {
            // 在据点周围 2 格内随机偏移
            let ox = lair
                .x
                .saturating_add((lair.id.wrapping_add(i as usize) % 5).saturating_sub(2));
            let oy = lair.y.saturating_add(
                (lair.id.wrapping_mul(3).wrapping_add(i as usize) % 5).saturating_sub(2),
            );
            let pos = if engine.world.is_passable(
                ox.min(engine.world.width - 1),
                oy.min(engine.world.height - 1),
            ) {
                (
                    ox.min(engine.world.width - 1),
                    oy.min(engine.world.height - 1),
                )
            } else {
                (lair.x, lair.y)
            };

            let hp =
                (lair.id * 7 + i as usize * 13) as i32 % (hp_range.1 - hp_range.0 + 1) + hp_range.0;
            engine.entities.spawn(Entity {
                id: 0,
                name: format!("{}·{}", base_name, ('A' as u8 + i as u8) as char),
                kind: EntityKind::Monster,
                attrs: Attributes::monster(hp, atk, def, spd),
                alive: true,
                pos,
                equipment: item::EquipmentSet::default(),
            });
            monster_count += 1;
        }
    }

    eprintln!(
        "实体: 小队 {} 人, 据点 {} 个, 怪物 {} 只",
        engine
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .count(),
        engine.world.lairs.len(),
        monster_count,
    );

    engine.initialize_campaign_session();

    // 5. 系统消息
    engine
        .event_queue
        .push(Event::Message("小队集结完毕，出发！".into()));
    engine.event_queue.push(Event::Message(format!(
        "世界种子: {}, {} 个据点, {} 个资源点",
        engine.world.seed,
        engine.world.lairs.len(),
        engine.world.resources.len()
    )));

    eprintln!("启动主循环... 按 'h' 查看帮助, 'q' 退出\n");

    // 6. 启用 raw mode，运行引擎
    enable_raw_mode().expect("Failed to enable raw mode");
    engine.run(None); // 运行直到按 'q'
    disable_raw_mode().expect("Failed to disable raw mode");

    eprintln!("\n=== 运行完毕 ===");
    eprintln!(
        "存活实体: {} (小队 {} / 怪物 {})",
        engine.entities.count(),
        engine
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .count(),
        engine
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::Monster)
            .count(),
    );
}
