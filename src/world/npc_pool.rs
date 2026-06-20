//! NPC 池 — 城镇 NPC 生成器。
//! 引用 traits 生成器 + body_part + weapon 数据。
//! 薄层：只做生成，不管理运行时状态。

use crate::entity::traits::{self, TraitSet};
use rand::Rng;

/// 城镇 NPC 模板（生成时用，不是运行时 Entity）
#[derive(Debug, Clone)]
pub struct NpcTemplate {
    pub name: String,
    pub role: &'static str, // doctor, guard, merchant, civilian
    pub traits: TraitSet,
    pub medical_skill: u32,
    pub melee_skill: u32,
    pub recruit_cost: u32,
    pub description: String,
}

/// 生成城镇所有 NPC
pub fn generate_town_npcs(town_name: &str) -> Vec<NpcTemplate> {
    let mut npcs = Vec::new();

    // 1-2 医师
    let doctor_count = 1 + rand::thread_rng().gen_range(0..=1);
    for i in 0..doctor_count {
        let traits = traits::generate_traits("doctor");
        let med = 8 + rand::thread_rng().gen_range(0..8);
        npcs.push(NpcTemplate {
            name: format!("{}·医师{}", town_name, ('A' as u8 + i as u8) as char),
            role: "doctor",
            medical_skill: med,
            melee_skill: 3 + rand::thread_rng().gen_range(0..5),
            recruit_cost: (med as u32 * 15 + 30),
            description: format!(
                "{}的医师。医术{}。",
                town_name,
                if med > 12 { "高超" } else { "尚可" }
            ),
            traits,
        });
    }

    // 2-3 守卫
    let guard_count = 2 + rand::thread_rng().gen_range(0..=1);
    for i in 0..guard_count {
        let traits = traits::generate_traits("guard");
        npcs.push(NpcTemplate {
            name: format!("{}·守卫{}", town_name, ('A' as u8 + i as u8) as char),
            role: "guard",
            medical_skill: 1 + rand::thread_rng().gen_range(0..3),
            melee_skill: 10 + rand::thread_rng().gen_range(0..8),
            recruit_cost: 80,
            description: format!("{}的守卫。", town_name),
            traits,
        });
    }

    // 1 商人
    let traits = traits::generate_traits("merchant");
    npcs.push(NpcTemplate {
        name: format!("{}·商人", town_name),
        role: "merchant",
        medical_skill: 2,
        melee_skill: 5,
        recruit_cost: 50,
        description: format!("{}的旅行商人。", town_name),
        traits,
    });

    // 2-5 平民
    let civ_count = 2 + rand::thread_rng().gen_range(0..=3);
    for i in 0..civ_count {
        let traits = traits::generate_traits("civilian");
        npcs.push(NpcTemplate {
            name: format!("{}·居民{}", town_name, ('A' as u8 + i as u8) as char),
            role: "civilian",
            medical_skill: rand::thread_rng().gen_range(0..5),
            melee_skill: rand::thread_rng().gen_range(1..8),
            recruit_cost: 20 + rand::thread_rng().gen_range(0..30),
            description: format!("{}的普通居民。", town_name),
            traits,
        });
    }

    npcs
}
