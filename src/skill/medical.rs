//! 医疗技能 — 急救/止血/包扎判定函数。
//! 纯函数，引用 injury + body_part 数据，不修改任何现有模块。

use crate::combat::injury::{Injury, Severity};
use rand::Rng;

/// 急救结果
#[derive(Debug, Clone)]
pub enum MedicalResult {
    Success(String),
    Partial(String),
    Failure(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MedicalTriage {
    Routine,
    Urgent,
    Emergency,
    Surgical,
}

/// 止血: 对割伤/刺伤进行包扎，停止持续流血。
/// medical_skill: 0-20
pub fn stop_bleeding(injury: &mut Injury, medical_skill: u32, has_bandage: bool) -> MedicalResult {
    if !injury.kind.needs_immediate_care() {
        return MedicalResult::Failure("此伤势不需要止血".into());
    }
    if injury.severity >= Severity::Severe {
        return MedicalResult::Failure("伤势过重，简单包扎无效".into());
    }
    if !has_bandage {
        return MedicalResult::Failure("没有包扎材料".into());
    }
    let success_chance = (medical_skill as f64 * 10.0).min(90.0);
    if rand::thread_rng().gen::<f64>() * 100.0 < success_chance {
        injury.ticks_remaining = (injury.ticks_remaining as f64 * 0.3) as u32;
        MedicalResult::Success(format!("{} 止血成功", injury.body_part.name()))
    } else {
        MedicalResult::Partial("止血部分成功，仍需后续治疗".into())
    }
}

/// 包扎: 小额回血
pub fn bandage_hp(medical_skill: u32) -> i32 {
    (medical_skill as i32 * 2).max(3)
}

/// 检查伤势是否需要截肢（败血症/严重感染，Phase 3 骨架）
pub fn needs_amputation(injury: &Injury) -> bool {
    injury.severity >= Severity::Critical
        && (injury.body_part.is_arm() || injury.body_part.is_leg())
}

/// 医疗分诊等级。纯规则，不修改伤势本身。
pub fn triage_level(injury: &Injury) -> MedicalTriage {
    if needs_amputation(injury) {
        return MedicalTriage::Surgical;
    }

    if injury.severity >= Severity::Critical {
        return MedicalTriage::Emergency;
    }

    if injury.severity >= Severity::Severe || injury.kind.needs_immediate_care() {
        return MedicalTriage::Urgent;
    }

    MedicalTriage::Routine
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::injury::{InjuryKind, Severity};
    use crate::entity::body_part::BodyPart;

    fn injury(body_part: BodyPart, kind: InjuryKind, severity: Severity) -> Injury {
        Injury {
            body_part,
            kind,
            severity,
            ticks_remaining: 0,
        }
    }

    #[test]
    fn amputation_requires_critical_limb_injury() {
        let severe_leg = injury(BodyPart::LeftLeg, InjuryKind::Fracture, Severity::Severe);
        let critical_chest = injury(BodyPart::Chest, InjuryKind::Cut, Severity::Critical);
        let critical_arm = injury(BodyPart::RightArm, InjuryKind::Cut, Severity::Critical);

        assert!(!needs_amputation(&severe_leg));
        assert!(!needs_amputation(&critical_chest));
        assert!(needs_amputation(&critical_arm));
    }

    #[test]
    fn triage_marks_critical_limb_as_surgical() {
        let wound = injury(BodyPart::LeftArm, InjuryKind::Cut, Severity::Critical);

        assert_eq!(triage_level(&wound), MedicalTriage::Surgical);
    }

    #[test]
    fn triage_marks_critical_vital_as_emergency() {
        let wound = injury(BodyPart::Abdomen, InjuryKind::Stab, Severity::Critical);

        assert_eq!(triage_level(&wound), MedicalTriage::Emergency);
    }

    #[test]
    fn triage_marks_bleeding_or_severe_wounds_as_urgent() {
        let bleeding = injury(BodyPart::Chest, InjuryKind::Cut, Severity::Minor);
        let severe_bruise = injury(BodyPart::Chest, InjuryKind::Bruise, Severity::Severe);

        assert_eq!(triage_level(&bleeding), MedicalTriage::Urgent);
        assert_eq!(triage_level(&severe_bruise), MedicalTriage::Urgent);
    }

    #[test]
    fn triage_marks_minor_non_bleeding_wounds_as_routine() {
        let wound = injury(BodyPart::Chest, InjuryKind::Bruise, Severity::Minor);

        assert_eq!(triage_level(&wound), MedicalTriage::Routine);
    }

    #[test]
    fn bandage_hp_has_minimum_floor() {
        assert_eq!(bandage_hp(0), 3);
        assert_eq!(bandage_hp(4), 8);
    }
}
