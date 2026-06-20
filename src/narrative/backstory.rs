//! 从特质组合生成角色背景短文。

use crate::entity::traits::TraitSet;
use crate::entity::traits::{AcquiredTrait, IntellectTrait, PhysiqueTrait};

pub fn generate(traits: &TraitSet, name: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();

    // 先天描述
    match traits.intellect {
        IntellectTrait::Genius => parts.push("天赋异禀"),
        IntellectTrait::Smart => parts.push("头脑聪慧"),
        IntellectTrait::Imbecile => parts.push("智力低下"),
        _ => {}
    }
    match traits.physique {
        PhysiqueTrait::Strong => parts.push("体格强壮"),
        PhysiqueTrait::Feeble => parts.push("体弱多病"),
        _ => {}
    }

    // 职业描述
    if traits.acquired.contains(&AcquiredTrait::Medic) {
        parts.push("曾是战地医师");
    }
    if traits.acquired.contains(&AcquiredTrait::Blacksmith) {
        parts.push("曾是铁匠学徒");
    }
    if traits.acquired.contains(&AcquiredTrait::Hunter) {
        parts.push("曾是猎人");
    }
    if traits.acquired.contains(&AcquiredTrait::Merchant) {
        parts.push("曾是行商");
    }
    if traits.acquired.contains(&AcquiredTrait::Brave) {
        parts.push("以勇气著称");
    }
    if traits.acquired.contains(&AcquiredTrait::Coward) {
        parts.push("胆小如鼠");
    }
    if traits.acquired.contains(&AcquiredTrait::Drunkard) {
        parts.push("嗜酒如命");
    }
    if traits.acquired.contains(&AcquiredTrait::Greedy) {
        parts.push("贪得无厌");
    }

    if parts.is_empty() {
        format!("{}是一个普通的冒险者。", name)
    } else {
        format!("{}——{}。", name, parts.join("，"))
    }
}
