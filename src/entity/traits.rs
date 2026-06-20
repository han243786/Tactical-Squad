//! CK3 式特质系统 — Phase 3 核心数据层。
//!
//! ## 拓扑定位
//! - **parent**: entity_system
//! - **purpose**: 定义所有特质类型、互斥规则、NPC 特质生成
//! - **deps**: 纯数据模块，不依赖任何其他游戏模块
//! - **used by**: entity (NPC 数据), combat (特质影响战斗), recruit (招募评估)

use rand::Rng;

// ══════════════════════════════════════════
// 先天特质 (Congenital — 出生确定，不可改变)
// ══════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntellectTrait {
    Genius,   // 天才: Int+5, XP+30%
    Smart,    // 聪明: Int+3, XP+15%
    Average,  // 普通
    Dull,     // 愚钝: Int-3, XP-15%
    Imbecile, // 智障: Int-5, 无法学新技能
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysiqueTrait {
    Strong,  // 强壮: max_hp+20, 物理伤害+10%
    Healthy, // 健康: max_hp+10
    Average, // 普通
    Sickly,  // 体弱多病: max_hp-10, 易生病
    Feeble,  // 弱不禁风: max_hp-20, 易受伤
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceTrait {
    Handsome, // 俊美: 招募费-30%
    Average,  // 普通
    Ugly,     // 丑陋: 招募费+30%
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeTrait {
    Giant,   // 巨人: max_hp+15, 近战+15%, 远程命中-10%
    Average, // 普通
    Dwarf,   // 矮小: 近战-10%, 闪避+15%, 远程+10%
}

// ══════════════════════════════════════════
// 后天特质 (Acquired — 通过经历/训练/事件获得)
// ══════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AcquiredTrait {
    // 战斗类
    SwordMaster,    // 剑术大师
    AxeMaster,      // 斧术大师
    HammerMaster,   // 锤术大师
    SpearMaster,    // 矛术大师
    BowMaster,      // 弓术大师
    CrossbowMaster, // 弩术大师
    ShieldMaster,   // 盾术大师
    DodgeMaster,    // 闪避大师
    // 知识类
    Medic,       // 医师
    Observer,    // 观察者
    Scholar,     // 博学者
    Tactician,   // 战术家
    Survivalist, // 生存专家
    // 性格类
    Brave,        // 勇敢
    Calm,         // 冷静
    Bloodthirsty, // 嗜血
    Guardian,     // 守护者
    Coward,       // 懦夫
    Greedy,       // 贪婪
    Drunkard,     // 酒鬼
    // 职业类
    Blacksmith, // 铁匠
    Cook,       // 厨师
    Hunter,     // 猎人
    Merchant,   // 商人
}

// ══════════════════════════════════════════
// 健康特质 (Health — 暂时/可恢复)
// ══════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HealthTrait {
    // 增益
    DrugBoosted, // 药物增强
    Stimulated,  // 兴奋剂
    Painkiller,  // 镇痛剂
    // 疾病
    Cold,     // 感冒
    Fever,    // 发烧
    Syphilis, // 梅毒
    Sepsis,   // 败血症
    Ptsd,     // PTSD
    // 成瘾
    AlcoholAddict, // 酒精成瘾
    DrugAddict,    // 药物成瘾
    Withdrawal,    // 戒断中
}

// ══════════════════════════════════════════
// 属性修正值
// ══════════════════════════════════════════

impl IntellectTrait {
    pub fn intelligence_bonus(&self) -> i32 {
        match self {
            Self::Genius => 5,
            Self::Smart => 3,
            Self::Average => 0,
            Self::Dull => -3,
            Self::Imbecile => -5,
        }
    }
    pub fn xp_multiplier(&self) -> f64 {
        match self {
            Self::Genius => 1.3,
            Self::Smart => 1.15,
            Self::Average => 1.0,
            Self::Dull => 0.85,
            Self::Imbecile => 0.5,
        }
    }
    pub fn can_learn(&self) -> bool {
        !matches!(self, Self::Imbecile)
    }
}

impl PhysiqueTrait {
    pub fn hp_bonus(&self) -> i32 {
        match self {
            Self::Strong => 20,
            Self::Healthy => 10,
            Self::Average => 0,
            Self::Sickly => -10,
            Self::Feeble => -20,
        }
    }
    pub fn damage_multiplier(&self) -> f64 {
        match self {
            Self::Strong => 1.10,
            _ => 1.0,
        }
    }
    pub fn illness_resist(&self) -> f64 {
        match self {
            Self::Strong => 2.0,
            Self::Healthy => 1.5,
            Self::Average => 1.0,
            Self::Sickly => 0.5,
            Self::Feeble => 0.3,
        }
    }
}

impl AppearanceTrait {
    pub fn recruit_cost_multiplier(&self) -> f64 {
        match self {
            Self::Handsome => 0.7,
            Self::Average => 1.0,
            Self::Ugly => 1.3,
        }
    }
}

impl SizeTrait {
    pub fn hp_bonus(&self) -> i32 {
        if matches!(self, Self::Giant) {
            15
        } else {
            0
        }
    }
    pub fn melee_multiplier(&self) -> f64 {
        match self {
            Self::Giant => 1.15,
            Self::Average => 1.0,
            Self::Dwarf => 0.9,
        }
    }
    pub fn ranged_hit_bonus(&self) -> i32 {
        match self {
            Self::Giant => -10,
            Self::Average => 0,
            Self::Dwarf => 10,
        }
    }
    pub fn dodge_bonus(&self) -> i32 {
        if matches!(self, Self::Dwarf) {
            15
        } else {
            0
        }
    }
}

impl AcquiredTrait {
    pub fn category(&self) -> &'static str {
        match self {
            Self::SwordMaster
            | Self::AxeMaster
            | Self::HammerMaster
            | Self::SpearMaster
            | Self::BowMaster
            | Self::CrossbowMaster
            | Self::ShieldMaster
            | Self::DodgeMaster => "combat",
            Self::Medic | Self::Observer | Self::Scholar | Self::Tactician | Self::Survivalist => {
                "knowledge"
            }
            Self::Brave
            | Self::Calm
            | Self::Bloodthirsty
            | Self::Guardian
            | Self::Coward
            | Self::Greedy
            | Self::Drunkard => "personality",
            Self::Blacksmith | Self::Cook | Self::Hunter | Self::Merchant => "profession",
        }
    }
}

// ══════════════════════════════════════════
// 互斥矩阵 (Conflict Matrix)
// ══════════════════════════════════════════

/// 检查两个后天特质是否冲突
pub fn acquired_conflict(a: AcquiredTrait, b: AcquiredTrait) -> bool {
    use AcquiredTrait::*;
    matches!(
        (a, b),
        // 性格互斥
        (Brave, Coward) | (Coward, Brave) |
        (Bloodthirsty, Calm) | (Calm, Bloodthirsty) |
        // 职业伦理冲突
        (Drunkard, Medic) | (Medic, Drunkard) |
        // 武器专精互斥
        (SwordMaster, AxeMaster) | (AxeMaster, SwordMaster) |
        (SwordMaster, HammerMaster) | (HammerMaster, SwordMaster) |
        // 商人×贪婪
        (Merchant, Greedy) | (Greedy, Merchant)
    )
}

/// 检查后天特质与先天特质是否冲突
pub fn acquired_congenital_conflict(
    a: AcquiredTrait,
    intellect: IntellectTrait,
    physique: PhysiqueTrait,
) -> bool {
    use AcquiredTrait::*;
    use IntellectTrait::*;
    use PhysiqueTrait::*;
    match a {
        Scholar | Tactician => matches!(intellect, Dull | Imbecile),
        SwordMaster | AxeMaster | HammerMaster => matches!(physique, Feeble),
        Drunkard => matches!(physique, Strong | Healthy),
        _ => false,
    }
}

// ══════════════════════════════════════════
// 特质生成器 (NPC 创建时调用)
// ══════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct TraitSet {
    pub intellect: IntellectTrait,
    pub physique: PhysiqueTrait,
    pub appearance: AppearanceTrait,
    pub size: SizeTrait,
    pub acquired: Vec<AcquiredTrait>,
    pub health: Vec<HealthTrait>,
}

/// 掷先天特质（正态分布: 50%普通, 15%正向, 10%负面）
fn roll_congenital_3way(positive: f64, negative: f64) -> f64 {
    let r: f64 = rand::thread_rng().gen();
    if r < negative {
        -1.0
    }
    // 负面
    else if r < negative + 0.5 {
        0.0
    }
    // 普通
    else if r < negative + 0.5 + positive {
        1.0
    }
    // 正向
    else if r < negative + 0.5 + positive * 2.0 {
        2.0
    }
    // 极端正向
    else {
        -2.0
    } // 极端负面
}

pub fn generate_traits(role: &str) -> TraitSet {
    use AppearanceTrait::*;
    use IntellectTrait::*;
    use PhysiqueTrait::*;
    use SizeTrait::*;

    let intellect = match roll_congenital_3way(0.15, 0.10) {
        2.0 => Genius,
        1.0 => Smart,
        0.0 => IntellectTrait::Average,
        -1.0 => Dull,
        _ => Imbecile,
    };
    let physique = match roll_congenital_3way(0.15, 0.10) {
        2.0 => Strong,
        1.0 => Healthy,
        0.0 => PhysiqueTrait::Average,
        -1.0 => Sickly,
        _ => Feeble,
    };
    let appearance = match roll_congenital_3way(0.10, 0.10) {
        1.0 | 2.0 => Handsome,
        0.0 => AppearanceTrait::Average,
        _ => Ugly,
    };
    let size = match roll_congenital_3way(0.10, 0.10) {
        1.0 | 2.0 => Giant,
        0.0 => SizeTrait::Average,
        _ => Dwarf,
    };

    // 后天特质: 根据先天可用池掷 1-3 个
    let pool = available_acquired(intellect, physique);
    let count = rand::thread_rng().gen_range(1..=3).min(pool.len());
    let mut acquired: Vec<AcquiredTrait> = Vec::new();
    let mut remaining = pool.clone();
    for _ in 0..count {
        if remaining.is_empty() {
            break;
        }
        let idx = rand::thread_rng().gen_range(0..remaining.len());
        let candidate = remaining.remove(idx);
        // 检查与已选特质的冲突
        if acquired.iter().any(|&a| acquired_conflict(a, candidate)) {
            continue;
        }
        acquired.push(candidate);
    }

    // 阵营附加: 医师角色必带 Medic, 守卫可能带 Brave
    if role == "doctor" && !acquired.contains(&AcquiredTrait::Medic) {
        acquired.push(AcquiredTrait::Medic);
    }
    if role == "guard"
        && !acquired
            .iter()
            .any(|a| matches!(a, AcquiredTrait::Brave | AcquiredTrait::Calm))
    {
        acquired.push(AcquiredTrait::Brave);
    }
    if role == "merchant" && !acquired.contains(&AcquiredTrait::Merchant) {
        acquired.push(AcquiredTrait::Merchant);
    }

    // 健康特质: 5% 概率有轻微疾病
    let mut health = Vec::new();
    if rand::thread_rng().gen_bool(0.05) {
        health.push(HealthTrait::Cold);
    }

    TraitSet {
        intellect,
        physique,
        appearance,
        size,
        acquired,
        health,
    }
}

/// 根据先天特质返回可用后天特质池
fn available_acquired(intellect: IntellectTrait, physique: PhysiqueTrait) -> Vec<AcquiredTrait> {
    use AcquiredTrait::*;
    let mut pool = vec![
        SwordMaster,
        AxeMaster,
        HammerMaster,
        SpearMaster,
        BowMaster,
        CrossbowMaster,
        ShieldMaster,
        DodgeMaster,
        Medic,
        Observer,
        Tactician,
        Survivalist,
        Brave,
        Calm,
        Bloodthirsty,
        Guardian,
        Coward,
        Greedy,
        Blacksmith,
        Cook,
        Hunter,
        Merchant,
    ];
    // 博学者需要智力
    if intellect != IntellectTrait::Dull && intellect != IntellectTrait::Imbecile {
        pool.push(Scholar);
    }
    // 酒鬼需要非强壮体质
    if physique != PhysiqueTrait::Strong && physique != PhysiqueTrait::Healthy {
        pool.push(Drunkard);
    }
    pool
}
