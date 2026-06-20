//! 战争迷雾 — world_gen 叶子节点。
//!
//! ## 白箱节点
//! - **parent**: world_gen
//! - **purpose**: 记录已探索和当前可见的地图格子
//! - **inputs**: 小队成员位置 + 视野范围 [(x, y, vision_range)]
//! - **outputs**: is_visible() / is_explored() 查询
//! - **state_owner**: core_engine（持有 FogOfWar 实例）
//! - **side_effects**: 无（纯数据，不触发事件）
//! - **children**: 无（叶子节点）
//! - **allowed_edges**: 无外部依赖。不引用 entity_system 的任何类型。

/// 战争迷雾 — 由 core_engine 持有，每 tick 更新。
#[derive(Debug, Clone)]
pub struct FogOfWar {
    width: usize,
    height: usize,
    explored: Vec<Vec<bool>>,
    visible: Vec<Vec<bool>>,
}

impl FogOfWar {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            explored: vec![vec![false; width]; height],
            visible: vec![vec![false; width]; height],
        }
    }

    /// 根据观测者位置和视野范围重新计算可见性。
    /// 参数: `observers` — [(x, y, vision_range)]
    pub fn update_visibility(&mut self, observers: &[(usize, usize, u32)]) {
        for row in &mut self.visible {
            row.fill(false);
        }
        for &(cx, cy, vision_range) in observers {
            let vr = vision_range as isize;
            let (cx_i, cy_i) = (cx as isize, cy as isize);
            for dy in -vr..=vr {
                for dx in -vr..=vr {
                    let nx = cx_i + dx;
                    let ny = cy_i + dy;
                    if nx >= 0 && ny >= 0 && nx < self.width as isize && ny < self.height as isize {
                        if dx * dx + dy * dy <= vr * vr {
                            let (nx, ny) = (nx as usize, ny as usize);
                            self.visible[ny][nx] = true;
                            self.explored[ny][nx] = true;
                        }
                    }
                }
            }
        }
    }

    pub fn is_visible(&self, x: usize, y: usize) -> bool {
        self.visible
            .get(y)
            .and_then(|row| row.get(x))
            .copied()
            .unwrap_or(false)
    }

    pub fn is_explored(&self, x: usize, y: usize) -> bool {
        self.explored
            .get(y)
            .and_then(|row| row.get(x))
            .copied()
            .unwrap_or(false)
    }

    pub fn explored_count(&self) -> usize {
        self.explored
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&b| b)
            .count()
    }

    /// 返回 explored 网格的引用（存档用）
    pub fn explored_grid(&self) -> &[Vec<bool>] {
        &self.explored
    }

    /// 标记单个格子为已探索（读档用）
    pub fn mark_explored(&mut self, x: usize, y: usize) {
        if y < self.height && x < self.width {
            self.explored[y][x] = true;
        }
    }
}
