//! Boss 数据 — 深度 10 最终战。

use crate::entity::stats::Attributes;
use crate::entity::weapon::WeaponKind;

pub struct BossTemplate {
    pub name: &'static str,
    pub hp: i32, pub atk: i32, pub def: i32, pub spd: i32,
    pub weapon: WeaponKind,
    pub spawn_at_75: &'static str,  // 75% HP 召唤
    pub spawn_at_50: &'static str,  // 50% HP 召唤
    pub spawn_at_25: &'static str,  // 25% HP 召唤
}

pub fn abyss_heart() -> BossTemplate {
    BossTemplate {
        name: "深渊之心",
        hp: 500, atk: 30, def: 15, spd: 3,
        weapon: WeaponKind::Staff,
        spawn_at_75: "灵魂收割者",
        spawn_at_50: "龙裔战士",
        spawn_at_25: "暗影刺客",
    }
}
