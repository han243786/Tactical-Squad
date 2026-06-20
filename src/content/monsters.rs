//! 怪物模板 — 按深度解锁。纯数据表。

use crate::entity::weapon::WeaponKind;

pub struct MonsterTemplate {
    pub name: &'static str,
    pub min_depth: u32,
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub spd: i32,
    pub weapon: WeaponKind,
    pub description: &'static str,
}

pub fn table() -> &'static [MonsterTemplate] {
    use WeaponKind::*;
    &[
        // 深度 1-2
        MonsterTemplate {
            name: "哥布林",
            min_depth: 1,
            hp: 25,
            atk: 8,
            def: 3,
            spd: 3,
            weapon: Dagger,
            description: "弱小但成群结队",
        },
        MonsterTemplate {
            name: "森林狼",
            min_depth: 1,
            hp: 35,
            atk: 10,
            def: 4,
            spd: 6,
            weapon: Club,
            description: "敏捷的野兽",
        },
        MonsterTemplate {
            name: "石像鬼",
            min_depth: 1,
            hp: 55,
            atk: 14,
            def: 8,
            spd: 2,
            weapon: Hammer,
            description: "石化皮肤的守卫",
        },
        // 深度 3-4
        MonsterTemplate {
            name: "骷髅战士",
            min_depth: 3,
            hp: 45,
            atk: 15,
            def: 10,
            spd: 3,
            weapon: Sword,
            description: "亡者的遗骸",
        },
        MonsterTemplate {
            name: "巨型蜘蛛",
            min_depth: 3,
            hp: 40,
            atk: 12,
            def: 5,
            spd: 8,
            weapon: Spear,
            description: "快速而致命",
        },
        MonsterTemplate {
            name: "食人魔",
            min_depth: 3,
            hp: 80,
            atk: 20,
            def: 6,
            spd: 2,
            weapon: GreatAxe,
            description: "蛮力惊人",
        },
        // 深度 5-6
        MonsterTemplate {
            name: "亡灵法师",
            min_depth: 5,
            hp: 35,
            atk: 18,
            def: 4,
            spd: 4,
            weapon: Staff,
            description: "施放黑暗法术",
        },
        MonsterTemplate {
            name: "石魔像",
            min_depth: 5,
            hp: 100,
            atk: 22,
            def: 20,
            spd: 1,
            weapon: Hammer,
            description: "近乎无敌的护甲",
        },
        MonsterTemplate {
            name: "暗影刺客",
            min_depth: 5,
            hp: 30,
            atk: 25,
            def: 2,
            spd: 10,
            weapon: Dagger,
            description: "一击致命",
        },
        // 深度 7-8
        MonsterTemplate {
            name: "龙裔战士",
            min_depth: 7,
            hp: 90,
            atk: 24,
            def: 12,
            spd: 5,
            weapon: GreatSword,
            description: "龙血后裔",
        },
        MonsterTemplate {
            name: "触手怪",
            min_depth: 7,
            hp: 70,
            atk: 20,
            def: 8,
            spd: 6,
            weapon: Spear,
            description: "来自深渊裂缝",
        },
        MonsterTemplate {
            name: "灵魂收割者",
            min_depth: 7,
            hp: 60,
            atk: 28,
            def: 4,
            spd: 8,
            weapon: Sword,
            description: "收割将死者的灵魂",
        },
    ]
}

pub fn for_depth(depth: u32) -> Vec<&'static MonsterTemplate> {
    table()
        .iter()
        .filter(|m| m.min_depth <= depth && m.min_depth >= depth.saturating_sub(2))
        .collect()
}
