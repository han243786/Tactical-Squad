//! 装备系统 — Kenshi 式装备槽位。
//!
//! ## 拓扑定位
//! - **parent**: entity_system
//! - **purpose**: 装备数据结构。每件装备有独立属性加成。

/// 装备槽位
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquipmentSlot {
    Weapon,
    Armor,
    Accessory,
}

/// 装备品质
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    Common,
    Uncommon,
    Rare,
}

impl Quality {
    pub fn multiplier(&self) -> f64 {
        match self {
            Quality::Common => 1.0,
            Quality::Uncommon => 1.5,
            Quality::Rare => 2.0,
        }
    }
    pub fn prefix(&self) -> &'static str {
        match self {
            Quality::Common => "",
            Quality::Uncommon => "精良",
            Quality::Rare => "传说",
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Quality::Common => Some(Quality::Uncommon),
            Quality::Uncommon => Some(Quality::Rare),
            Quality::Rare => None,
        }
    }
}

/// 一件装备
#[derive(Debug, Clone)]
pub struct Equipment {
    pub name: String,
    pub slot: EquipmentSlot,
    pub quality: Quality,
    pub atk_bonus: i32,
    pub def_bonus: i32,
    pub hp_bonus: i32,
}

impl Equipment {
    pub fn rusty_sword() -> Self {
        Self {
            name: "锈剑".into(),
            slot: EquipmentSlot::Weapon,
            quality: Quality::Common,
            atk_bonus: 5,
            def_bonus: 0,
            hp_bonus: 0,
        }
    }
    pub fn leather_armor() -> Self {
        Self {
            name: "皮甲".into(),
            slot: EquipmentSlot::Armor,
            quality: Quality::Common,
            atk_bonus: 0,
            def_bonus: 3,
            hp_bonus: 10,
        }
    }
    pub fn steel_sword(q: Quality) -> Self {
        let m = q.multiplier();
        let name = format!("{}钢剑", q.prefix());
        Self {
            name,
            slot: EquipmentSlot::Weapon,
            quality: q,
            atk_bonus: (12.0 * m) as i32,
            def_bonus: 0,
            hp_bonus: 0,
        }
    }
    pub fn plate_armor(q: Quality) -> Self {
        let m = q.multiplier();
        let name = format!("{}板甲", q.prefix());
        Self {
            name,
            slot: EquipmentSlot::Armor,
            quality: q,
            atk_bonus: 0,
            def_bonus: (8.0 * m) as i32,
            hp_bonus: (30.0 * m) as i32,
        }
    }
    pub fn ring_of_power(q: Quality) -> Self {
        let m = q.multiplier();
        let name = format!("{}力量戒指", q.prefix());
        Self {
            name,
            slot: EquipmentSlot::Accessory,
            quality: q,
            atk_bonus: (3.0 * m) as i32,
            def_bonus: (2.0 * m) as i32,
            hp_bonus: (5.0 * m) as i32,
        }
    }

    /// 随机品质（稀有度随深度增加）
    pub fn random_quality(depth: u32) -> Quality {
        let roll: f64 = rand::random();
        let rare_chance = (0.05 + depth as f64 * 0.03).min(0.30);
        let uncommon_chance = (0.20 + depth as f64 * 0.05).min(0.50);
        if roll < rare_chance {
            Quality::Rare
        } else if roll < rare_chance + uncommon_chance {
            Quality::Uncommon
        } else {
            Quality::Common
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CraftError {
    QualityMismatch,
    MaxQuality,
}

/// 合成两件同品质装备，产出下一品质装备。
///
/// 规则归属 entity_system；调用方负责仓库扣除、返还和消息等副作用。
pub fn craft_pair(first: &Equipment, second: &Equipment) -> Result<Equipment, CraftError> {
    if first.quality != second.quality {
        return Err(CraftError::QualityMismatch);
    }

    let new_quality = first.quality.next().ok_or(CraftError::MaxQuality)?;
    let multiplier = new_quality.multiplier();

    Ok(Equipment {
        name: format!("{}合成装备", new_quality.prefix()),
        slot: first.slot,
        quality: new_quality,
        atk_bonus: ((first.atk_bonus + second.atk_bonus) as f64 * 0.7 * multiplier) as i32,
        def_bonus: ((first.def_bonus + second.def_bonus) as f64 * 0.7 * multiplier) as i32,
        hp_bonus: ((first.hp_bonus + second.hp_bonus) as f64 * 0.7 * multiplier) as i32,
    })
}

/// 装备集合 — 每个槽位最多一件。
#[derive(Debug, Clone, Default)]
pub struct EquipmentSet {
    weapon: Option<Equipment>,
    armor: Option<Equipment>,
    accessory: Option<Equipment>,
}

impl EquipmentSet {
    /// 装备一件物品（替换同槽位旧装备）
    pub fn equip(&mut self, item: Equipment) -> Option<Equipment> {
        match item.slot {
            EquipmentSlot::Weapon => {
                let old = self.weapon.take();
                self.weapon = Some(item);
                old
            }
            EquipmentSlot::Armor => {
                let old = self.armor.take();
                self.armor = Some(item);
                old
            }
            EquipmentSlot::Accessory => {
                let old = self.accessory.take();
                self.accessory = Some(item);
                old
            }
        }
    }

    /// 所有装备的总攻击加成
    pub fn total_atk(&self) -> i32 {
        self.weapon.as_ref().map(|e| e.atk_bonus).unwrap_or(0)
            + self.armor.as_ref().map(|e| e.atk_bonus).unwrap_or(0)
            + self.accessory.as_ref().map(|e| e.atk_bonus).unwrap_or(0)
    }

    /// 所有装备的总防御加成
    pub fn total_def(&self) -> i32 {
        self.weapon.as_ref().map(|e| e.def_bonus).unwrap_or(0)
            + self.armor.as_ref().map(|e| e.def_bonus).unwrap_or(0)
            + self.accessory.as_ref().map(|e| e.def_bonus).unwrap_or(0)
    }

    /// 所有装备的总生命加成
    pub fn total_hp(&self) -> i32 {
        self.weapon.as_ref().map(|e| e.hp_bonus).unwrap_or(0)
            + self.armor.as_ref().map(|e| e.hp_bonus).unwrap_or(0)
            + self.accessory.as_ref().map(|e| e.hp_bonus).unwrap_or(0)
    }

    /// 装备列表（用于显示）
    pub fn items(&self) -> Vec<&Equipment> {
        [
            self.weapon.as_ref(),
            self.armor.as_ref(),
            self.accessory.as_ref(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// 共享仓库 — Kenshi 式小队共用的物品存储。
#[derive(Debug, Clone, Default)]
pub struct Inventory {
    items: Vec<Equipment>,
}

impl Inventory {
    pub fn add(&mut self, item: Equipment) {
        self.items.push(item);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn items(&self) -> &[Equipment] {
        &self.items
    }

    pub fn take_first(&mut self) -> Option<Equipment> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.items.remove(0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn craft_pair_upgrades_matching_quality_and_scales_stats() {
        let first = Equipment::steel_sword(Quality::Common);
        let second = Equipment::plate_armor(Quality::Common);

        let crafted = craft_pair(&first, &second).expect("matching quality should craft");

        assert_eq!(crafted.quality, Quality::Uncommon);
        assert_eq!(crafted.slot, EquipmentSlot::Weapon);
        assert_eq!(crafted.atk_bonus, 12);
        assert_eq!(crafted.def_bonus, 8);
        assert_eq!(crafted.hp_bonus, 31);
    }

    #[test]
    fn craft_pair_rejects_quality_mismatch() {
        let first = Equipment::steel_sword(Quality::Common);
        let second = Equipment::plate_armor(Quality::Uncommon);

        assert!(matches!(
            craft_pair(&first, &second),
            Err(CraftError::QualityMismatch)
        ));
    }

    #[test]
    fn craft_pair_rejects_max_quality() {
        let first = Equipment::steel_sword(Quality::Rare);
        let second = Equipment::plate_armor(Quality::Rare);

        assert!(matches!(
            craft_pair(&first, &second),
            Err(CraftError::MaxQuality)
        ));
    }

    #[test]
    fn equipment_set_returns_replaced_slot_item() {
        let mut set = EquipmentSet::default();
        assert!(set.equip(Equipment::rusty_sword()).is_none());

        let replaced = set
            .equip(Equipment::steel_sword(Quality::Common))
            .expect("second weapon should replace first weapon");

        assert_eq!(replaced.name, "锈剑");
        assert_eq!(set.total_atk(), 12);
    }
}
