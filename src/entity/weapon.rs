//! 武器特性数据 — 14 种武器 (10 近战 + 4 远程)。
//! 纯数据表，零外部依赖。

use crate::combat::damage_type::DamageKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Sword,
    GreatSword,
    Axe,
    GreatAxe,
    Hammer,
    Spear,
    Dagger,
    Club,
    Staff,
    Shield,
    Bow,
    Crossbow,
    ThrowingAxe,
    ThrowingSpear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponClass {
    Melee,
    Ranged,
}

#[derive(Debug, Clone)]
pub struct WeaponStats {
    pub kind: WeaponKind,
    pub class: WeaponClass,
    pub name: &'static str,
    pub base_damage: i32,
    pub armor_pen: f64, // 0.0~1.0 穿甲比例
    pub hit_mod: i32,   // 命中修正 (%)
    pub crit_mult: f64, // 暴击倍率
    pub range: i32,     // 射程(格), 近战=1
    pub damage_kind: DamageKind,
    pub special: &'static str, // 特性描述
}

impl WeaponStats {
    pub fn table() -> &'static [WeaponStats; 14] {
        use DamageKind::*;
        use WeaponClass::*;
        use WeaponKind::*;
        &[
            WeaponStats {
                kind: Sword,
                class: Melee,
                name: "剑",
                base_damage: 12,
                armor_pen: 0.15,
                hit_mod: 15,
                crit_mult: 1.5,
                range: 1,
                damage_kind: Slash,
                special: "均衡,可刺可砍",
            },
            WeaponStats {
                kind: GreatSword,
                class: Melee,
                name: "双手巨剑",
                base_damage: 24,
                armor_pen: 0.20,
                hit_mod: -10,
                crit_mult: 2.0,
                range: 2,
                damage_kind: Slash,
                special: "横扫多目标",
            },
            WeaponStats {
                kind: Axe,
                class: Melee,
                name: "斧",
                base_damage: 16,
                armor_pen: 0.30,
                hit_mod: -10,
                crit_mult: 1.5,
                range: 1,
                damage_kind: Slash,
                special: "护甲伤害+40%",
            },
            WeaponStats {
                kind: GreatAxe,
                class: Melee,
                name: "双手战斧",
                base_damage: 30,
                armor_pen: 0.40,
                hit_mod: -20,
                crit_mult: 2.5,
                range: 1,
                damage_kind: Slash,
                special: "毁灭性打击",
            },
            WeaponStats {
                kind: Hammer,
                class: Melee,
                name: "锤",
                base_damage: 14,
                armor_pen: 0.50,
                hit_mod: -20,
                crit_mult: 1.5,
                range: 1,
                damage_kind: Blunt,
                special: "无视30%护甲,骨折倾向",
            },
            WeaponStats {
                kind: Spear,
                class: Melee,
                name: "矛",
                base_damage: 10,
                armor_pen: 0.25,
                hit_mod: 10,
                crit_mult: 1.5,
                range: 2,
                damage_kind: Pierce,
                special: "+1格范围,可投掷",
            },
            WeaponStats {
                kind: Dagger,
                class: Melee,
                name: "匕首",
                base_damage: 6,
                armor_pen: 0.05,
                hit_mod: 25,
                crit_mult: 3.0,
                range: 1,
                damage_kind: Pierce,
                special: "暴击×3",
            },
            WeaponStats {
                kind: Club,
                class: Melee,
                name: "棍棒",
                base_damage: 8,
                armor_pen: 0.0,
                hit_mod: 20,
                crit_mult: 1.0,
                range: 1,
                damage_kind: Blunt,
                special: "非致命(击晕)",
            },
            WeaponStats {
                kind: Staff,
                class: Melee,
                name: "法杖",
                base_damage: 6,
                armor_pen: 0.0,
                hit_mod: 0,
                crit_mult: 1.0,
                range: 1,
                damage_kind: Blunt,
                special: "施法媒介",
            },
            WeaponStats {
                kind: Shield,
                class: Melee,
                name: "盾",
                base_damage: 4,
                armor_pen: 0.0,
                hit_mod: 0,
                crit_mult: 1.0,
                range: 1,
                damage_kind: Blunt,
                special: "格挡,可盾击",
            },
            WeaponStats {
                kind: Bow,
                class: Ranged,
                name: "弓",
                base_damage: 12,
                armor_pen: 0.10,
                hit_mod: -5,
                crit_mult: 1.5,
                range: 8,
                damage_kind: Pierce,
                special: "需力量",
            },
            WeaponStats {
                kind: Crossbow,
                class: Ranged,
                name: "弩",
                base_damage: 18,
                armor_pen: 0.40,
                hit_mod: 10,
                crit_mult: 2.0,
                range: 6,
                damage_kind: Pierce,
                special: "高穿甲,装填慢",
            },
            WeaponStats {
                kind: ThrowingAxe,
                class: Ranged,
                name: "投掷斧",
                base_damage: 14,
                armor_pen: 0.20,
                hit_mod: -15,
                crit_mult: 1.5,
                range: 3,
                damage_kind: Slash,
                special: "单发",
            },
            WeaponStats {
                kind: ThrowingSpear,
                class: Ranged,
                name: "投掷矛",
                base_damage: 20,
                armor_pen: 0.35,
                hit_mod: -20,
                crit_mult: 2.0,
                range: 3,
                damage_kind: Pierce,
                special: "单发高穿甲",
            },
        ]
    }
}
