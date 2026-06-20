//! 地形定义 — Tile、生物群系、资源类型。
//!
//! 设计原则：地形完整性。每种 tile 明确的可通行性、资源潜力和生物群系归属。

use std::fmt;

/// 生物群系
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Biome {
    Ocean,
    Beach,
    Plain,
    Forest,
    Mountain,
    Desert,
    Swamp,
    Tundra,
}

impl Biome {
    /// 生物群系名称（中文）
    pub fn name(&self) -> &'static str {
        match self {
            Biome::Ocean => "海洋",
            Biome::Beach => "沙滩",
            Biome::Plain => "平原",
            Biome::Forest => "森林",
            Biome::Mountain => "山地",
            Biome::Desert => "沙漠",
            Biome::Swamp => "沼泽",
            Biome::Tundra => "冻土",
        }
    }

    /// 基础移动消耗系数
    pub fn move_cost(&self) -> f64 {
        match self {
            Biome::Ocean => f64::INFINITY, // 不可通行
            Biome::Beach => 1.2,
            Biome::Plain => 1.0,
            Biome::Forest => 1.3,
            Biome::Mountain => 2.0,
            Biome::Desert => 1.2,
            Biome::Swamp => 1.8,
            Biome::Tundra => 1.4,
        }
    }
}

/// 资源类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    Wood,
    Stone,
    Iron,
    Herb,
    Food,
    Gold,
    Crystal,
}

impl ResourceType {
    pub fn name(&self) -> &'static str {
        match self {
            ResourceType::Wood => "木材",
            ResourceType::Stone => "石材",
            ResourceType::Iron => "铁矿",
            ResourceType::Herb => "草药",
            ResourceType::Food => "食物",
            ResourceType::Gold => "金矿",
            ResourceType::Crystal => "水晶",
        }
    }
}

/// 资源矿藏
#[derive(Debug, Clone)]
pub struct ResourceDeposit {
    pub resource_type: ResourceType,
    pub x: usize,
    pub y: usize,
    pub amount: u32,
}

/// 地形格
#[derive(Debug, Clone)]
pub struct TerrainTile {
    pub biome: Biome,
    pub elevation: f64, // 0.0 (海平面) ~ 1.0 (最高峰)
    pub moisture: f64,  // 0.0 (干旱) ~ 1.0 (潮湿)
    pub passable: bool,
    pub resources: Vec<ResourceType>,
    pub glyph: char,
}

impl Default for TerrainTile {
    fn default() -> Self {
        Self {
            biome: Biome::Ocean,
            elevation: 0.0,
            moisture: 0.5,
            passable: false,
            resources: Vec::new(),
            glyph: '~',
        }
    }
}

impl fmt::Display for TerrainTile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.glyph)
    }
}

// ═══════════════════════════════════════════════════════════
// 怪物据点类型 — world_gen 子节点
// ═══════════════════════════════════════════════════════════

/// 据点类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LairKind {
    Cave,
    Ruin,
    Camp,
}

impl LairKind {
    pub fn name(&self) -> &'static str {
        match self {
            LairKind::Cave => "洞穴",
            LairKind::Ruin => "废墟",
            LairKind::Camp => "营地",
        }
    }

    pub fn glyph(&self) -> char {
        match self {
            LairKind::Cave => '○',
            LairKind::Ruin => '▥',
            LairKind::Camp => '▲',
        }
    }
}

/// 据点难度
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LairDifficulty {
    Weak,
    Medium,
    Strong,
}

impl LairDifficulty {
    pub fn name(&self) -> &'static str {
        match self {
            LairDifficulty::Weak => "弱",
            LairDifficulty::Medium => "中",
            LairDifficulty::Strong => "强",
        }
    }
}

/// 怪物据点 — 地图上的 POI 标记。
/// 不包含实际怪物 Entity（由引擎在启动时根据据点创建）。
#[derive(Debug, Clone)]
pub struct MonsterLair {
    pub id: usize,
    pub kind: LairKind,
    pub x: usize,
    pub y: usize,
    pub difficulty: LairDifficulty,
    pub cleared: bool,
    pub discovered: bool,
}
