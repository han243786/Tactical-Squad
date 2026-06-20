//! 伤害类型 — 物理/法术分流 + 子类型。
//! 纯数据，零外部依赖。

/// 伤害大类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageClass {
    Physical,
    Magic,
}

/// 伤害子类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageKind {
    // 物理·钝器
    Blunt,  // 钝击: 锤/棍/拳
    Impact, // 冲击: 大型武器/摔落
    // 物理·利器
    Slash,  // 切割: 剑/斧刃
    Pierce, // 穿刺: 矛/箭/弩
    // 法术
    Fire,      // 火
    Ice,       // 冰
    Lightning, // 电
}

impl DamageKind {
    pub fn class(&self) -> DamageClass {
        match self {
            Self::Blunt | Self::Impact | Self::Slash | Self::Pierce => DamageClass::Physical,
            Self::Fire | Self::Ice | Self::Lightning => DamageClass::Magic,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::Blunt => "钝击",
            Self::Impact => "冲击",
            Self::Slash => "切割",
            Self::Pierce => "穿刺",
            Self::Fire => "火焰",
            Self::Ice => "冰霜",
            Self::Lightning => "闪电",
        }
    }
    /// 是否倾向于造成骨折/内出血类伤势
    pub fn is_blunt_based(&self) -> bool {
        matches!(self, Self::Blunt | Self::Impact)
    }
    /// 是否倾向于造成割伤/穿刺类伤势
    pub fn is_sharp_based(&self) -> bool {
        matches!(self, Self::Slash | Self::Pierce)
    }
    /// 是否穿透护甲（法术穿透，物理不减）
    pub fn bypasses_armor(&self) -> bool {
        matches!(self.class(), DamageClass::Magic)
    }
}

/// 伤害实例: 一次攻击的伤害数据
#[derive(Debug, Clone)]
pub struct DamageInstance {
    pub kind: DamageKind,
    pub base_damage: i32,
    pub armor_penetration: f64, // 0.0 ~ 1.0
    pub crit_multiplier: f64,   // 1.0 = 无暴击
}
