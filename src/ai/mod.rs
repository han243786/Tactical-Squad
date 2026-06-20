//! AI 系统 — 怪物行为、寻路、阵营关系。
//!
//! ## 拓扑定位
//! - **父模块**: ai_system
//! - **角色**: 读取 world + entities（只读），产出动作事件。
//! - **通信规则**: 不直接调用 world_gen 或 entity_system。
//!   通过 engine 传入的 &WorldState 和 &EntityRegistry 只读访问。
//!   产出写入 EventQueue。

use crate::entity::stats::EntityKind;
use crate::entity::{EntityId, EntityRegistry};
use crate::ui::{Event, EventQueue};
use crate::world::WorldState;

/// 简单寻路：BFS 找到从 src 到 dst 的下一步。
/// 返回 (next_x, next_y) 或 None（无法到达）。
pub fn find_path_step(
    world: &WorldState,
    src: (usize, usize),
    dst: (usize, usize),
) -> Option<(usize, usize)> {
    let (sx, sy) = src;
    let (dx, dy) = dst;
    let w = world.width;
    let h = world.height;

    if sx >= w || sy >= h || dx >= w || dy >= h {
        return None;
    }
    if !world.is_passable(sx, sy) || !world.is_passable(dx, dy) {
        return None;
    }
    if src == dst {
        return Some(src);
    }

    let mut visited = vec![vec![false; w]; h];
    let mut prev = vec![vec![None; w]; h];
    let mut queue = std::collections::VecDeque::new();

    visited[sy][sx] = true;
    queue.push_back((sx, sy));

    let directions: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

    while let Some((cx, cy)) = queue.pop_front() {
        if (cx, cy) == dst {
            // 回溯到第一步
            let mut cur = dst;
            loop {
                let parent = prev[cur.1][cur.0];
                if parent.is_none() {
                    return Some(cur);
                }
                if parent == Some(src) {
                    return Some(cur);
                }
                cur = parent.unwrap();
            }
        }

        for (dx, dy) in &directions {
            let nx = cx as isize + dx;
            let ny = cy as isize + dy;
            if nx >= 0 && ny >= 0 && nx < w as isize && ny < h as isize {
                let (nx, ny) = (nx as usize, ny as usize);
                if !visited[ny][nx] && world.is_passable(nx, ny) {
                    visited[ny][nx] = true;
                    prev[ny][nx] = Some((cx, cy));
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    None // 无法到达
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::terrain::{Biome, TerrainTile};

    fn test_world(width: usize, height: usize, blocked: &[(usize, usize)]) -> WorldState {
        let mut tiles = vec![
            vec![
                TerrainTile {
                    biome: Biome::Plain,
                    elevation: 0.4,
                    moisture: 0.4,
                    passable: true,
                    resources: Vec::new(),
                    glyph: ',',
                };
                width
            ];
            height
        ];

        for &(x, y) in blocked {
            tiles[y][x].passable = false;
            tiles[y][x].biome = Biome::Ocean;
            tiles[y][x].glyph = '~';
        }

        WorldState {
            width,
            height,
            tiles,
            resources: Vec::new(),
            seed: 0,
            generated: true,
            lairs: Vec::new(),
            town: None,
            depth: 1,
            graves: Vec::new(),
        }
    }

    #[test]
    fn find_path_step_returns_source_when_already_at_destination() {
        let world = test_world(5, 5, &[]);

        assert_eq!(find_path_step(&world, (2, 2), (2, 2)), Some((2, 2)));
    }

    #[test]
    fn find_path_step_returns_first_bfs_step_for_reachable_target() {
        let world = test_world(5, 5, &[]);

        assert_eq!(find_path_step(&world, (1, 1), (3, 1)), Some((2, 1)));
    }

    #[test]
    fn find_path_step_routes_around_blocked_tiles() {
        let world = test_world(5, 5, &[(2, 1)]);

        assert_eq!(find_path_step(&world, (1, 1), (3, 1)), Some((1, 0)));
    }

    #[test]
    fn find_path_step_returns_none_for_unreachable_target() {
        let world = test_world(3, 3, &[(1, 0), (1, 1), (1, 2)]);

        assert_eq!(find_path_step(&world, (0, 1), (2, 1)), None);
    }

    #[test]
    fn find_path_step_returns_none_for_invalid_or_blocked_endpoints() {
        let world = test_world(3, 3, &[(1, 1)]);

        assert_eq!(find_path_step(&world, (3, 0), (2, 0)), None);
        assert_eq!(find_path_step(&world, (0, 0), (3, 0)), None);
        assert_eq!(find_path_step(&world, (1, 1), (2, 0)), None);
        assert_eq!(find_path_step(&world, (0, 0), (1, 1)), None);
    }
}

/// AI 处理入口 — 每 tick 由 engine 调用。
///
/// 对每个怪物实体：如果玩家小队在视野内，尝试追击并攻击；
/// 否则随机巡逻（骨架阶段用随机移动）。
pub fn process(world: &WorldState, entities: &EntityRegistry, events: &mut EventQueue, tick: u64) {
    if tick % 2 != 0 {
        return; // 怪物每 2 tick 行动一次
    }

    // 找到所有小队成员位置
    let squad_positions: Vec<(usize, usize)> = entities
        .alive()
        .filter(|e| e.kind == EntityKind::SquadMember)
        .map(|e| e.pos)
        .collect();

    let monster_ids: Vec<EntityId> = entities
        .alive()
        .filter(|e| e.kind == EntityKind::Monster)
        .map(|e| e.id)
        .collect();

    for monster_id in monster_ids {
        let monster = match entities.get(monster_id) {
            Some(m) => m,
            None => continue,
        };
        let monster_pos = monster.pos;
        let vision = monster.attrs.vision_range as usize;
        let atk_range = monster.attrs.attack_range as usize;
        let monster_name = monster.name.clone();
        let hp_pct = monster.attrs.hp as f64 / monster.attrs.max_hp as f64;
        let fleeing = monster_name.starts_with("哥布林") && hp_pct < 0.30;

        // 寻找视野内最近的小队成员
        let mut nearest: Option<(usize, usize, f64)> = None;
        for &(sx, sy) in &squad_positions {
            let dx = sx as isize - monster_pos.0 as isize;
            let dy = sy as isize - monster_pos.1 as isize;
            let dist_sq = (dx * dx + dy * dy) as f64;
            let dist = dist_sq.sqrt();

            if dist <= vision as f64 {
                if nearest.is_none() || dist < nearest.unwrap().2 {
                    nearest = Some((sx, sy, dist));
                }
            }
        }

        if let Some((target_x, target_y, dist)) = nearest {
            let target_id = entities
                .at_pos(target_x, target_y)
                .filter(|e| e.kind == EntityKind::SquadMember)
                .map(|e| e.id)
                .next();

            if fleeing {
                let fx = (monster_pos.0 as isize * 2 - target_x as isize)
                    .clamp(0, world.width as isize - 1) as usize;
                let fy = (monster_pos.1 as isize * 2 - target_y as isize)
                    .clamp(0, world.height as isize - 1) as usize;
                if let Some((nx, ny)) = find_path_step(world, monster_pos, (fx, fy)) {
                    events.push(Event::EntityMove {
                        entity_id: monster_id,
                        from: monster_pos,
                        to: (nx, ny),
                    });
                }
            } else if dist <= atk_range as f64 {
                if let Some(tid) = target_id {
                    events.push(Event::Attack {
                        attacker_id: monster_id,
                        defender_id: tid,
                    });
                }
            } else {
                if let Some((nx, ny)) = find_path_step(world, monster_pos, (target_x, target_y)) {
                    events.push(Event::EntityMove {
                        entity_id: monster_id,
                        from: monster_pos,
                        to: (nx, ny),
                    });
                }
            }
        }
        // 游荡怪物: 每 5 tick 随机移动一格
        if tick % 5 == 0 && nearest.is_none() && !fleeing {
            let dirs = [(0isize, 1isize), (0, -1), (1, 0), (-1, 0)];
            let d = dirs[(tick as usize + monster_id as usize) % 4];
            let nx = (monster_pos.0 as isize + d.0).clamp(0, world.width as isize - 1) as usize;
            let ny = (monster_pos.1 as isize + d.1).clamp(0, world.height as isize - 1) as usize;
            if world.is_passable(nx, ny) {
                events.push(Event::EntityMove {
                    entity_id: monster_id,
                    from: monster_pos,
                    to: (nx, ny),
                });
            }
        }
    }
}
