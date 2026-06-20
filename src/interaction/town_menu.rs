//! 城镇交互菜单 — 医师治疗/守卫招募/商人交易的接口函数。
//! 纯函数，不修改 UI 层。

use crate::world::npc_pool::NpcTemplate;

/// 治疗费用计算
pub fn heal_cost(_npc: &NpcTemplate, severity: u32) -> u32 {
    match severity {
        1..=2 => 10 * severity,
        3 => 50,
        4 => 200,
        _ => 999,
    }
}

/// 治疗成功率 (medical_skill)
pub fn heal_success_chance(npc: &NpcTemplate, severity: u32) -> f64 {
    match severity {
        1..=2 => 1.0,
        3 => (npc.medical_skill as f64 * 8.0).min(90.0) / 100.0,
        4 => (npc.medical_skill as f64 * 5.0).min(75.0) / 100.0,
        _ => 0.0,
    }
}

/// 招募费用（受外貌特质影响）
pub fn recruit_cost(npc: &NpcTemplate) -> u32 {
    (npc.recruit_cost as f64 * npc.traits.appearance.recruit_cost_multiplier()) as u32
}
