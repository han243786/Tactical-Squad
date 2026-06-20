//! 七段命中判定链 — 纯函数，无状态。
//! 引用 body_part + weapon + damage_type + injury 数据。

use crate::combat::injury::{self, Injury};
use crate::entity::body_part::{self, BodyPart};
use crate::entity::weapon::{WeaponClass, WeaponStats};
use rand::Rng;

/// 命中结果
#[derive(Debug, Clone)]
pub struct HitResult {
    pub hit: bool,
    pub blocked: bool,
    pub body_part: BodyPart,
    pub raw_damage: i32,
    pub armor_reduced: i32,
    pub final_damage: i32,
    pub crit: bool,
    pub injury: Option<Injury>,
    pub attacker_name: String,
    pub defender_name: String,
}

/// 部位护甲值（外部传入，每个部位独立）
pub type ArmorValues = [(BodyPart, i32); 7];

/// 七段命中链
pub fn resolve_attack(
    attacker_skill: i32,
    defender_skill: i32,
    weapon: &WeaponStats,
    armor: &ArmorValues,
    defender_max_hp: i32,
    has_shield: bool,
    attacker_name: &str,
    defender_name: &str,
) -> HitResult {
    let mut rng = rand::thread_rng();

    // 1. 命中判定 (d100 + 攻方修正 - 守方修正)
    let roll: i32 = rng.gen_range(1..=100);
    let hit_chance = 50 + (attacker_skill - defender_skill) + weapon.hit_mod;
    let hit = roll <= hit_chance;

    if !hit {
        return HitResult {
            hit: false,
            blocked: false,
            body_part: BodyPart::Chest,
            raw_damage: 0,
            armor_reduced: 0,
            final_damage: 0,
            crit: false,
            injury: None,
            attacker_name: attacker_name.into(),
            defender_name: defender_name.into(),
        };
    }

    // 2. 盾牌格挡
    let blocked = if has_shield && weapon.class == WeaponClass::Melee {
        rng.gen_bool(0.20) // 基础 20% 格挡率
    } else {
        false
    };

    if blocked {
        return HitResult {
            hit: true,
            blocked: true,
            body_part: BodyPart::Chest,
            raw_damage: 0,
            armor_reduced: 0,
            final_damage: 0,
            crit: false,
            injury: None,
            attacker_name: attacker_name.into(),
            defender_name: defender_name.into(),
        };
    }

    // 3. 部位判定
    let body_part = body_part::roll_body_part(&mut rng);

    // 4. 基础伤害（含暴击判定）
    let crit = rng.gen_bool(0.05);
    let crit_mult = if crit { weapon.crit_mult } else { 1.0 };
    let raw_damage = (weapon.base_damage as f64 * crit_mult) as i32;

    // 5. 护甲减免
    let armor_value = armor
        .iter()
        .find(|(p, _)| *p == body_part)
        .map(|(_, v)| *v)
        .unwrap_or(0);
    let effective_pen = weapon.armor_pen;
    let armor_after_pen = (armor_value as f64 * (1.0 - effective_pen)) as i32;
    let armor_reduced = raw_damage.min(armor_after_pen);
    let final_damage = (raw_damage - armor_after_pen).max(1);

    // 6. 法术穿透（如有）
    let final_damage = if weapon.damage_kind.bypasses_armor() {
        raw_damage // 法术无视护甲
    } else {
        final_damage
    };

    // 7. 受伤判定
    let injury = if final_damage > 0 {
        injury::determine_injury(weapon.damage_kind, body_part, final_damage, defender_max_hp)
    } else {
        None
    };

    HitResult {
        hit: true,
        blocked: false,
        body_part,
        raw_damage,
        armor_reduced,
        final_damage,
        crit,
        injury,
        attacker_name: attacker_name.into(),
        defender_name: defender_name.into(),
    }
}
