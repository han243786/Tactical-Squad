//! 身体部位系统 — 7 部位 + 命中权重 + 护甲槽映射。
//! 纯数据，零外部依赖。

/// 7 个身体部位
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyPart {
    Head,
    Chest,
    Abdomen,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

impl BodyPart {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Head => "头部",
            Self::Chest => "胸部",
            Self::Abdomen => "腹部",
            Self::LeftArm => "左臂",
            Self::RightArm => "右臂",
            Self::LeftLeg => "左腿",
            Self::RightLeg => "右腿",
        }
    }
    /// 护甲槽名称
    pub fn armor_slot(&self) -> &'static str {
        match self {
            Self::Head => "头盔",
            Self::Chest => "胸甲",
            Self::Abdomen => "腹甲",
            Self::LeftArm | Self::RightArm => "臂甲",
            Self::LeftLeg | Self::RightLeg => "腿甲",
        }
    }
    /// 是否致命部位
    pub fn is_vital(&self) -> bool {
        matches!(self, Self::Head | Self::Chest | Self::Abdomen)
    }
    /// 是否为手臂
    pub fn is_arm(&self) -> bool {
        matches!(self, Self::LeftArm | Self::RightArm)
    }
    /// 是否为腿
    pub fn is_leg(&self) -> bool {
        matches!(self, Self::LeftLeg | Self::RightLeg)
    }
}

/// 命中部位判定权重（正面攻击，总计 100）
const HIT_WEIGHTS: [(BodyPart, u32); 7] = [
    (BodyPart::Head, 10),
    (BodyPart::Chest, 25),
    (BodyPart::Abdomen, 15),
    (BodyPart::LeftArm, 15),
    (BodyPart::RightArm, 15),
    (BodyPart::LeftLeg, 10),
    (BodyPart::RightLeg, 10),
];

/// 根据权重随机命中部位
pub fn roll_body_part(rng: &mut impl rand::Rng) -> BodyPart {
    let roll: u32 = rng.gen_range(0..100);
    let mut cumulative = 0u32;
    for (part, weight) in &HIT_WEIGHTS {
        cumulative += weight;
        if roll < cumulative {
            return *part;
        }
    }
    BodyPart::Chest // fallback
}

/// 所有部位列表
pub fn all_parts() -> [BodyPart; 7] {
    [
        BodyPart::Head,
        BodyPart::Chest,
        BodyPart::Abdomen,
        BodyPart::LeftArm,
        BodyPart::RightArm,
        BodyPart::LeftLeg,
        BodyPart::RightLeg,
    ]
}
