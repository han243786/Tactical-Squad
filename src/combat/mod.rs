//! 战斗系统 — 战斗结算管线。
//!
//! ## 拓扑定位
//! - **父模块**: combat_system
//! - **角色**: 消费事件队列中的 Attack 事件，计算命中→伤害→状态效果→战利品。
//! - **通信规则**: 不直接读 AI 或实体系统。通过 engine 传入的 EntityRegistry 和 EventQueue 操作。

pub mod command;
pub mod damage_type;
pub mod hit_chain;
pub mod injury;

use crate::entity::body_part::BodyPart;
use crate::entity::item::Equipment;
use crate::entity::stats::EntityKind;
use crate::entity::weapon::WeaponStats;
use crate::entity::EntityRegistry;
use crate::ui::{Event, EventQueue};
use rand::Rng;

/// 处理战斗事件。调用 hit_chain 七段命中链。
pub fn process(entities: &mut EntityRegistry, events: &mut EventQueue, _tick: u64) {
    let mut attacks: Vec<(u64, u64)> = Vec::new();
    events.drain_filter(|event| {
        if let Event::Attack {
            attacker_id,
            defender_id,
            ..
        } = event
        {
            attacks.push((*attacker_id, *defender_id));
            true
        } else {
            false
        }
    });

    let dummy_armor: [(BodyPart, i32); 7] = [
        (BodyPart::Head, 5),
        (BodyPart::Chest, 8),
        (BodyPart::Abdomen, 5),
        (BodyPart::LeftArm, 4),
        (BodyPart::RightArm, 4),
        (BodyPart::LeftLeg, 4),
        (BodyPart::RightLeg, 4),
    ];
    let sword = &WeaponStats::table()[0]; // 默认剑

    for (attacker_id, defender_id) in attacks {
        let (atk_skill, atk_name) = if let Some(a) = entities.get(attacker_id) {
            (a.total_attack(), a.name.clone())
        } else {
            continue;
        };
        let (def_skill, def_max_hp, def_name) = if let Some(d) = entities.get(defender_id) {
            (d.total_defense(), d.total_max_hp(), d.name.clone())
        } else {
            continue;
        };

        let result = hit_chain::resolve_attack(
            atk_skill,
            def_skill,
            sword,
            &dummy_armor,
            def_max_hp,
            false,
            &atk_name,
            &def_name,
        );

        if !result.hit || result.blocked {
            continue;
        }

        if let Some(defender) = entities.get_mut(defender_id) {
            defender.attrs.take_damage_raw(result.final_damage);
            events.push(Event::DamageDealt {
                attacker_id,
                defender_id,
                damage: result.final_damage,
                crit: result.crit,
            });

            if defender.attrs.hp <= 0 {
                let name = defender.name.clone();
                let kind = defender.kind;

                events.push(Event::EntityDied {
                    id: defender_id,
                    name: name.clone(),
                });

                if kind == EntityKind::Monster {
                    let gold = match defender.attrs.lvl {
                        0..=1 => 10,
                        2..=3 => 25,
                        _ => 50,
                    };
                    let drop_rate = 0.25 + defender.attrs.lvl as f64 * 0.05;
                    let equipment_drop = if rand::thread_rng().gen_bool(drop_rate.min(0.60)) {
                        let q = Equipment::random_quality(defender.attrs.lvl as u32);
                        let roll: f64 = rand::thread_rng().gen();
                        Some(if roll < 0.4 {
                            Equipment::ring_of_power(q)
                        } else if roll < 0.7 {
                            Equipment::steel_sword(q)
                        } else {
                            Equipment::plate_armor(q)
                        })
                    } else {
                        None
                    };
                    events.push(Event::MonsterKilled {
                        name,
                        gold,
                        equipment_drop,
                    });
                }
            }
        }
    }
}
