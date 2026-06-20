//! 伤势系统 — 类型×严重度矩阵 + 效果计算。
//! 纯数据 + 判定函数。引用 body_part + damage_type，不修改任何现有模块。

use crate::combat::damage_type::DamageKind;
use crate::entity::body_part::BodyPart;
use rand::Rng;

/// 伤势严重度
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Minor,    // Lv1 轻微
    Moderate, // Lv2 中度
    Severe,   // Lv3 重度
    Critical, // Lv4 致命
}

impl Severity {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Minor => "轻微",
            Self::Moderate => "中度",
            Self::Severe => "重度",
            Self::Critical => "致命",
        }
    }
    pub fn hp_damage_per_tick(&self) -> i32 {
        match self {
            Self::Minor => 1,
            Self::Moderate => 3,
            Self::Severe => 8,
            Self::Critical => 20,
        }
    }
    pub fn heal_difficulty(&self) -> i32 {
        match self {
            Self::Minor => 1,
            Self::Moderate => 3,
            Self::Severe => 8,
            Self::Critical => 15,
        }
    }
}

/// 伤势类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjuryKind {
    Bruise,        // 瘀伤
    Fracture,      // 骨折
    Cut,           // 割伤
    Stab,          // 刺伤
    Burn,          // 烧伤
    InternalBleed, // 内出血
}

impl InjuryKind {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Bruise => "瘀伤",
            Self::Fracture => "骨折",
            Self::Cut => "割伤",
            Self::Stab => "刺伤",
            Self::Burn => "烧伤",
            Self::InternalBleed => "内出血",
        }
    }
    /// 是否需要急救（止血/包扎）
    pub fn needs_immediate_care(&self) -> bool {
        matches!(self, Self::Cut | Self::Stab | Self::InternalBleed)
    }
    /// 是否持续掉血
    pub fn causes_bleeding(&self) -> bool {
        matches!(self, Self::Cut | Self::Stab | Self::InternalBleed)
    }
}

/// 一条具体伤势
#[derive(Debug, Clone)]
pub struct Injury {
    pub body_part: BodyPart,
    pub kind: InjuryKind,
    pub severity: Severity,
    pub ticks_remaining: u32, // 自然恢复所需 tick 数（0 = 永久，需治疗）
}

impl Injury {
    /// 伤势的战斗减益
    pub fn combat_penalty(&self) -> (i32, i32) {
        // (attack_penalty, defense_penalty)
        use BodyPart::*;
        use Severity::*;
        let m = match self.severity {
            Minor => 1,
            Moderate => 3,
            Severe => 8,
            Critical => 15,
        };
        match self.body_part {
            Head => (m * 3, m * 2),
            Chest | Abdomen => (m, m * 2),
            LeftArm | RightArm => (m * 3, 0),
            LeftLeg | RightLeg => (0, m * 3),
        }
    }
    /// 移动速度惩罚
    pub fn move_penalty(&self) -> f64 {
        if self.body_part.is_leg() {
            match self.severity {
                Severity::Minor => 0.9,
                Severity::Moderate => 0.7,
                Severity::Severe => 0.4,
                Severity::Critical => 0.1,
            }
        } else {
            1.0
        }
    }
}

/// 造成伤势所需的最低伤害。至少 5 点，或目标最大生命的 15%。
pub fn injury_threshold(max_hp: i32) -> i32 {
    ((max_hp.max(1) as f64 * 0.15) as i32).max(5)
}

/// 根据伤害量和最大生命值判定伤势严重度。
pub fn severity_from_damage(damage_dealt: i32, max_hp: i32) -> Option<Severity> {
    if damage_dealt < injury_threshold(max_hp) {
        return None;
    }

    let ratio = damage_dealt as f64 / max_hp.max(1) as f64;
    Some(if ratio > 0.8 {
        Severity::Critical
    } else if ratio > 0.5 {
        Severity::Severe
    } else if ratio > 0.25 {
        Severity::Moderate
    } else {
        Severity::Minor
    })
}

/// 自然恢复 tick 数。0 表示永久伤势，需要治疗。
pub fn recovery_ticks_for_severity(severity: Severity) -> u32 {
    match severity {
        Severity::Minor => 600,     // ~10 秒
        Severity::Moderate => 3600, // ~60 秒
        Severity::Severe => 0,      // 永久，需治疗
        Severity::Critical => 0,
    }
}

/// 伤势判定: 根据伤害类型和伤害量决定伤势类型和严重度
pub fn determine_injury(
    dmg_kind: DamageKind,
    body_part: BodyPart,
    damage_dealt: i32,
    max_hp: i32,
) -> Option<Injury> {
    let severity = severity_from_damage(damage_dealt, max_hp)?;

    // 掷受伤概率: 伤害比例越高越可能受伤
    let ratio = damage_dealt as f64 / max_hp.max(1) as f64;
    let prob = (ratio * 3.0).min(0.95);
    if rand::thread_rng().gen::<f64>() > prob {
        return None;
    }

    // 确定伤势类型
    let kind = match dmg_kind {
        DamageKind::Blunt | DamageKind::Impact => {
            if rand::thread_rng().gen_bool(0.4) {
                InjuryKind::Fracture
            } else if rand::thread_rng().gen_bool(0.2) {
                InjuryKind::InternalBleed
            } else {
                InjuryKind::Bruise
            }
        }
        DamageKind::Slash => {
            if rand::thread_rng().gen_bool(0.15) {
                InjuryKind::Fracture
            } else {
                InjuryKind::Cut
            }
        }
        DamageKind::Pierce => {
            if rand::thread_rng().gen_bool(0.3) {
                InjuryKind::InternalBleed
            } else {
                InjuryKind::Stab
            }
        }
        DamageKind::Fire | DamageKind::Ice | DamageKind::Lightning => InjuryKind::Burn,
    };

    let ticks = recovery_ticks_for_severity(severity);

    Some(Injury {
        body_part,
        kind,
        severity,
        ticks_remaining: ticks,
    })
}

/// 严重度医学级联名称
pub fn severity_name(kind: InjuryKind, severity: Severity) -> &'static str {
    use InjuryKind::*;
    use Severity::*;
    match (kind, severity) {
        (Bruise, Minor) => "瘀伤",
        (Bruise, Moderate) => "深层瘀伤",
        (Bruise, Severe) => "肌肉撕裂",
        (Bruise, Critical) => "内出血",
        (Fracture, Minor) => "骨裂",
        (Fracture, Moderate) => "骨折",
        (Fracture, Severe) => "粉碎骨折",
        (Fracture, Critical) => "开放性骨折",
        (Cut, Minor) => "割伤",
        (Cut, Moderate) => "深割伤",
        (Cut, Severe) => "肌腱断裂",
        (Cut, Critical) => "肢体残缺",
        (Stab, Minor) => "刺伤",
        (Stab, Moderate) => "深刺伤",
        (Stab, Severe) => "穿透伤",
        (Stab, Critical) => "器官穿孔",
        (Burn, Minor) => "轻度灼伤",
        (Burn, Moderate) => "中度烧伤",
        (Burn, Severe) => "深度烧伤",
        (Burn, Critical) => "碳化",
        (InternalBleed, _) => "内出血",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injury_threshold_has_minimum_floor_and_percent_scaling() {
        assert_eq!(injury_threshold(20), 5);
        assert_eq!(injury_threshold(100), 15);
        assert_eq!(injury_threshold(200), 30);
        assert_eq!(injury_threshold(0), 5);
    }

    #[test]
    fn severity_from_damage_rejects_below_threshold() {
        assert_eq!(severity_from_damage(4, 100), None);
        assert_eq!(severity_from_damage(14, 100), None);
    }

    #[test]
    fn severity_from_damage_maps_damage_ratios() {
        assert_eq!(severity_from_damage(15, 100), Some(Severity::Minor));
        assert_eq!(severity_from_damage(26, 100), Some(Severity::Moderate));
        assert_eq!(severity_from_damage(51, 100), Some(Severity::Severe));
        assert_eq!(severity_from_damage(81, 100), Some(Severity::Critical));
    }

    #[test]
    fn recovery_ticks_match_severity_contract() {
        assert_eq!(recovery_ticks_for_severity(Severity::Minor), 600);
        assert_eq!(recovery_ticks_for_severity(Severity::Moderate), 3600);
        assert_eq!(recovery_ticks_for_severity(Severity::Severe), 0);
        assert_eq!(recovery_ticks_for_severity(Severity::Critical), 0);
    }

    #[test]
    fn injury_penalties_depend_on_body_part_and_severity() {
        let arm = Injury {
            body_part: BodyPart::LeftArm,
            kind: InjuryKind::Fracture,
            severity: Severity::Severe,
            ticks_remaining: 0,
        };
        let leg = Injury {
            body_part: BodyPart::LeftLeg,
            kind: InjuryKind::Fracture,
            severity: Severity::Moderate,
            ticks_remaining: 0,
        };

        assert_eq!(arm.combat_penalty(), (24, 0));
        assert_eq!(leg.combat_penalty(), (0, 9));
        assert_eq!(leg.move_penalty(), 0.7);
    }
}
