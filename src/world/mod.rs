//! 世界模块 — 程序化地图生成。
//!
//! ## 拓扑定位
//! - **父模块**: world_gen
//! - **角色**: 产出 WorldState（地形、生物群系、资源、据点、迷雾）。
//! - **通信规则**: 世界数据由 core_engine 持有。其他子系统通过引擎读取。

pub mod fog;
pub mod generator;
pub mod npc_pool;
pub mod terrain;

pub use fog::FogOfWar;

use terrain::{MonsterLair, ResourceDeposit, TerrainTile};

/// 城镇 — 安全区 POI + NPC 容器。
#[derive(Debug, Clone)]
pub struct Town {
    pub name: String,
    pub x: usize,
    pub y: usize,
    pub npcs: Vec<crate::world::npc_pool::NpcTemplate>,
}

pub const WORLD_WIDTH: usize = 80;
pub const WORLD_HEIGHT: usize = 40;

/// 世界状态 — 由 core_engine 持有。
#[derive(Debug, Clone)]
pub struct WorldState {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Vec<TerrainTile>>,
    pub resources: Vec<ResourceDeposit>,
    pub seed: u64,
    pub generated: bool,
    pub lairs: Vec<MonsterLair>,
    pub town: Option<Town>,
    pub depth: u32,
    pub graves: Vec<(usize, usize)>,
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            width: WORLD_WIDTH,
            height: WORLD_HEIGHT,
            tiles: Vec::new(),
            resources: Vec::new(),
            seed: 0,
            generated: false,
            lairs: Vec::new(),
            town: None,
            depth: 1,
            graves: Vec::new(),
        }
    }
}

impl WorldState {
    pub fn tile_at(&self, x: usize, y: usize) -> Option<&TerrainTile> {
        self.tiles.get(y).and_then(|row| row.get(x))
    }

    pub fn is_passable(&self, x: usize, y: usize) -> bool {
        self.tile_at(x, y).map(|t| t.passable).unwrap_or(false)
    }

    pub fn passable_tiles(&self) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if self.is_passable(x, y) {
                    result.push((x, y));
                }
            }
        }
        result
    }
}

pub fn update(world: &mut WorldState, _dt: f64, _tick: u64) {
    if !world.generated {
        return;
    }
}
