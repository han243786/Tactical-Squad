//! 渲染模块 — 终端 ASCII 渲染 + 战争迷雾 + 位图字体。
//!
//! ## 拓扑定位
//! - **父模块**: rendering
//! - **角色**: 读取 world + entities + fog（只读），输出到终端或像素缓冲。

pub mod font;

use crate::entity::stats::EntityKind;
use crate::entity::EntityRegistry;
use crate::ui::EventQueue;
use crate::world::{FogOfWar, WorldState};

/// Render a fog-aware map snapshot without terminal colors or side effects.
pub fn render_map_snapshot(
    world: &WorldState,
    entities: &EntityRegistry,
    fog: &FogOfWar,
    cursor: Option<(usize, usize)>,
    destination: Option<(usize, usize)>,
) -> Vec<String> {
    if !world.generated {
        return Vec::new();
    }

    let mut lines = Vec::with_capacity(world.height);
    for y in 0..world.height {
        let mut line = String::with_capacity(world.width);
        for x in 0..world.width {
            let glyph = if fog.is_visible(x, y) {
                visible_cell_glyph(world, entities, cursor, destination, x, y)
            } else if fog.is_explored(x, y) {
                known_cell_glyph(world, x, y)
            } else {
                ' '
            };
            line.push(glyph);
        }
        lines.push(line);
    }
    lines
}

fn visible_cell_glyph(
    world: &WorldState,
    entities: &EntityRegistry,
    cursor: Option<(usize, usize)>,
    destination: Option<(usize, usize)>,
    x: usize,
    y: usize,
) -> char {
    if cursor == Some((x, y)) {
        return '#';
    }
    if destination == Some((x, y)) {
        return 'X';
    }
    if world
        .town
        .as_ref()
        .is_some_and(|town| town.x == x && town.y == y)
    {
        return '☗';
    }
    if world.graves.contains(&(x, y)) {
        return '†';
    }
    if let Some(entity) = entities.at_pos(x, y).next() {
        return entity_glyph(entity.kind);
    }
    known_cell_glyph(world, x, y)
}

fn known_cell_glyph(world: &WorldState, x: usize, y: usize) -> char {
    if world.graves.contains(&(x, y)) {
        return '†';
    }
    if let Some(resource) = world.resources.iter().find(|r| r.x == x && r.y == y) {
        return resource_glyph(resource.resource_type);
    }
    if let Some(lair) = world.lairs.iter().find(|l| l.x == x && l.y == y) {
        return if lair.cleared { 'x' } else { lair.kind.glyph() };
    }
    world.tile_at(x, y).map(|tile| tile.glyph).unwrap_or(' ')
}

fn entity_glyph(kind: EntityKind) -> char {
    match kind {
        EntityKind::SquadMember => '@',
        EntityKind::Monster => 'M',
        EntityKind::Npc => 'n',
    }
}

fn resource_glyph(resource_type: crate::world::terrain::ResourceType) -> char {
    match resource_type {
        crate::world::terrain::ResourceType::Gold => '$',
        crate::world::terrain::ResourceType::Crystal => '*',
        crate::world::terrain::ResourceType::Herb => '+',
        _ => '?',
    }
}

/// 终端渲染器
pub struct TerminalRenderer {
    frame_count: u64,
}

impl TerminalRenderer {
    pub fn new() -> Self {
        Self { frame_count: 0 }
    }

    /// 渲染当前帧。
    ///
    /// 三态迷雾:
    /// - 可见 (fog.is_visible): 正常字符（地形 + 实体）
    /// - 已探索 (fog.is_explored, !visible): 灰色字符（仅地形，实体不显示）
    /// - 未探索 (!fog.is_explored): 空格
    pub fn render(
        &mut self,
        world: &WorldState,
        entities: &EntityRegistry,
        events: &EventQueue,
        fog: &FogOfWar,
        _tick: u64,
        paused: bool,
        speed: u32,
        cursor_x: usize,
        cursor_y: usize,
        destination: Option<(usize, usize)>,
        gold: u32,
        inventory_count: u32,
        cleared_lairs: u32,
        depth: u32,
        show_help: bool,
        game_time: u64,
        kills: u32,
        campaign_panel: &[String],
    ) {
        self.frame_count += 1;

        // 每 3 帧渲染一次（视野受限后渲染量减少，可提高刷新率）
        if self.frame_count % 3 != 0 {
            return;
        }

        // 清屏
        print!("\x1B[2J\x1B[H");

        // 帮助面板
        if show_help {
            println!("═══ 键位帮助 (h 关闭) ═══");
            println!("  移动: 方向键移动光标, Enter 设目的地");
            println!("  时间: 空格暂停, 1/2/3/4 变速");
            println!("  城镇: r 招募(30g), b 买装备(20g), s 卖装备, c 合成升级, d 深入下层");
            println!("  物品: e 自动分配装备");
            println!("  L7 campaign: o objective, p prep, g expedition, v outpost");
            println!("  存档: F5 保存, F9 读取");
            println!("  其他: q 退出, h 帮助");
            println!();
            return;
        }

        // 地图
        if world.generated {
            for y in 0..world.height {
                for x in 0..world.width {
                    if fog.is_visible(x, y) {
                        // 光标渲染
                        if x == cursor_x && y == cursor_y {
                            print!("\x1B[7m \x1B[0m");
                            continue;
                        }
                        // 目的地标记
                        if let Some((dx, dy)) = destination {
                            if x == dx && y == dy {
                                print!("\x1B[1;33mX\x1B[0m");
                                continue;
                            }
                        }
                        // 城镇
                        if let Some(ref town) = world.town {
                            if x == town.x && y == town.y {
                                print!("\x1B[1;36m☗\x1B[0m");
                                continue;
                            }
                        }
                        // 墓碑
                        if world.graves.contains(&(x, y)) {
                            print!("\x1B[90m†\x1B[0m");
                            continue;
                        }
                        // 优先渲染实体
                        let entity_info = entities.at_pos(x, y).next().map(|e| {
                            let g = match e.kind {
                                EntityKind::SquadMember => '@',
                                EntityKind::Monster => 'M',
                                EntityKind::Npc => 'n',
                            };
                            let hp_pct = e.attrs.hp as f64 / e.total_max_hp() as f64;
                            (g, e.kind, hp_pct)
                        });

                        if let Some((g, kind, hp_pct)) = entity_info {
                            let color = if kind == EntityKind::SquadMember {
                                if hp_pct > 0.5 {
                                    "\x1B[1;32m"
                                } else if hp_pct > 0.25 {
                                    "\x1B[1;33m"
                                } else {
                                    "\x1B[1;31m"
                                }
                            } else {
                                "\x1B[1;37m"
                            };
                            print!("{}{}\x1B[0m", color, g);
                        } else {
                            // 检查资源 → 据点 → 地形
                            let res_glyph = world
                                .resources
                                .iter()
                                .find(|r| r.x == x && r.y == y)
                                .map(|r| match r.resource_type {
                                    crate::world::terrain::ResourceType::Gold => '$',
                                    crate::world::terrain::ResourceType::Crystal => '*',
                                    crate::world::terrain::ResourceType::Herb => '+',
                                    _ => '?',
                                });
                            let lair_info = world
                                .lairs
                                .iter()
                                .find(|l| l.x == x && l.y == y)
                                .map(|l| (l.kind.glyph(), l.cleared));

                            if let Some(g) = res_glyph {
                                print!("\x1B[1;32m{}\x1B[0m", g); // 亮绿资源
                            } else if let Some((g, cleared)) = lair_info {
                                if cleared {
                                    print!("\x1B[90m{}\x1B[0m", 'x');
                                } else {
                                    print!("\x1B[1;33m{}\x1B[0m", g);
                                }
                            } else {
                                print!("{}", world.tiles[y][x].glyph);
                            }
                        }
                    } else if fog.is_explored(x, y) {
                        let res_glyph =
                            world
                                .resources
                                .iter()
                                .find(|r| r.x == x && r.y == y)
                                .map(|r| match r.resource_type {
                                    crate::world::terrain::ResourceType::Gold => '$',
                                    crate::world::terrain::ResourceType::Crystal => '*',
                                    crate::world::terrain::ResourceType::Herb => '+',
                                    _ => '?',
                                });
                        let lair_info = world
                            .lairs
                            .iter()
                            .find(|l| l.x == x && l.y == y)
                            .map(|l| (l.kind.glyph(), l.cleared));
                        if world.graves.contains(&(x, y)) {
                            print!("\x1B[90m†\x1B[0m");
                        } else if let Some(g) = res_glyph {
                            print!("\x1B[90m{}\x1B[0m", g);
                        } else if let Some((g, cleared)) = lair_info {
                            if cleared {
                                print!("\x1B[90mx\x1B[0m");
                            } else {
                                print!("\x1B[90m{}\x1B[0m", g);
                            }
                        } else {
                            print!("\x1B[90m{}\x1B[0m", world.tiles[y][x].glyph);
                        }
                    } else {
                        // 未探索
                        print!(" ");
                    }
                }
                println!();
            }

            // 图例
            println!();
            println!(
                "\x1B[1;37m@\x1B[0m:队员  M:怪物  ~:海  .:滩  ,:原  T:林  ^:山  _:漠  %:沼  -:冻土"
            );
            println!("\x1B[90m灰色\x1B[0m=已探索  空白=未探索");
        } else {
            println!("[render] 世界尚未生成。");
        }

        // 实体列表 — 小队始终可见，怪物只在视野内显示
        let squad: Vec<_> = entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .collect();

        let visible_monsters: Vec<_> = entities
            .alive()
            .filter(|e| e.kind == EntityKind::Monster && fog.is_visible(e.pos.0, e.pos.1))
            .collect();

        if !squad.is_empty() {
            println!();
            println!("═══ 小队 ═══");
            for m in &squad {
                let hp_pct = m.attrs.hp as f64 / m.total_max_hp() as f64;
                let bar_len = 10;
                let filled = (hp_pct * bar_len as f64).ceil() as usize;
                let empty = bar_len - filled;
                let color = if hp_pct > 0.5 {
                    "\x1B[32m"
                } else if hp_pct > 0.25 {
                    "\x1B[33m"
                } else {
                    "\x1B[31m"
                };
                let hp_bar = format!("{}[{}{}]", color, "█".repeat(filled), "░".repeat(empty));

                let eq_names: Vec<&str> = m
                    .equipment
                    .items()
                    .iter()
                    .map(|e| e.name.as_str())
                    .collect();
                println!(
                    "  {} | Lv.{} | {}\x1B[0m {}/{} | ATK:{} DEF:{} | XP:{}/{} | [{}] | ({},{})",
                    m.name,
                    m.attrs.lvl,
                    hp_bar,
                    m.attrs.hp,
                    m.total_max_hp(),
                    m.total_attack(),
                    m.total_defense(),
                    m.attrs.xp,
                    m.attrs.xp_to_next,
                    eq_names.join(", "),
                    m.pos.0,
                    m.pos.1
                );
            }
        }

        if !visible_monsters.is_empty() {
            println!("═══ 视野内怪物 ═══");
            for m in &visible_monsters {
                println!(
                    "  {} | HP:{}/{} ATK:{} 位置:({},{})",
                    m.name, m.attrs.hp, m.attrs.max_hp, m.attrs.attack, m.pos.0, m.pos.1
                );
            }
        }

        // 战斗日志
        let combat_events: Vec<&crate::ui::Event> = events
            .recent(20)
            .filter(|e| {
                matches!(
                    e,
                    crate::ui::Event::DamageDealt { .. }
                        | crate::ui::Event::MonsterKilled { .. }
                        | crate::ui::Event::SquadLevelUp { .. }
                )
            })
            .take(3)
            .collect();
        if !combat_events.is_empty() {
            println!();
            for ev in combat_events.iter().rev() {
                println!("  \x1B[90m{}\x1B[0m", ev);
            }
        }

        // 最近事件
        let recent: Vec<_> = events.recent(5).collect();
        if !recent.is_empty() {
            println!();
            println!("═══ 事件 ═══");
            for ev in recent {
                println!("  {}", ev);
            }
        }

        // 状态栏
        if !campaign_panel.is_empty() {
            println!();
            println!("=== L7 Campaign ===");
            for line in campaign_panel {
                println!("  {line}");
            }
        }

        let speed_str = if paused {
            "\x1B[1;33m⏸ 暂停\x1B[0m".to_string()
        } else {
            format!("▶ {}x", speed)
        };

        let alive_monsters = entities
            .alive()
            .filter(|e| e.kind == EntityKind::Monster)
            .count();
        let threat = if cleared_lairs >= 6 {
            "⚠ 高危"
        } else if cleared_lairs >= 3 {
            "⚡ 警戒"
        } else {
            "● 平静"
        };
        let objective = if alive_monsters == 0
            && cleared_lairs as usize == world.lairs.len()
            && world.lairs.len() > 0
        {
            " | ✓ 本层完成! 回城 d 深入"
        } else {
            ""
        };

        println!();
        println!(
            "{} | 第{}层 {}s | 金币:{} 仓库:{}件 | 击杀:{} | {} | 据点:{}/{} 怪:{} | 小队:{}{} | 探索:{}格",
            speed_str,
            depth, game_time,
            gold,
            inventory_count,
            kills,
            threat,
            cleared_lairs, world.lairs.len(),
            alive_monsters,
            squad.len(),
            objective,
            fog.explored_count(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::item::EquipmentSet;
    use crate::entity::stats::Attributes;
    use crate::entity::Entity;
    use crate::world::terrain::{
        Biome, LairDifficulty, LairKind, MonsterLair, ResourceDeposit, ResourceType, TerrainTile,
    };
    use crate::world::Town;

    fn test_tile(glyph: char) -> TerrainTile {
        TerrainTile {
            biome: Biome::Plain,
            elevation: 0.4,
            moisture: 0.4,
            passable: true,
            resources: Vec::new(),
            glyph,
        }
    }

    fn test_world(rows: &[&str]) -> WorldState {
        let tiles: Vec<Vec<TerrainTile>> = rows
            .iter()
            .map(|row| row.chars().map(test_tile).collect())
            .collect();

        WorldState {
            width: rows.first().map(|row| row.chars().count()).unwrap_or(0),
            height: rows.len(),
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

    fn spawn(registry: &mut EntityRegistry, kind: EntityKind, pos: (usize, usize)) {
        let attrs = match kind {
            EntityKind::SquadMember | EntityKind::Npc => Attributes::squad_default(),
            EntityKind::Monster => Attributes::monster(10, 2, 1, 1),
        };
        registry.spawn(Entity {
            id: 0,
            name: kind.name().to_string(),
            kind,
            attrs,
            alive: true,
            pos,
            equipment: EquipmentSet::default(),
        });
    }

    #[test]
    fn render_map_snapshot_respects_visible_explored_and_hidden_tiles() {
        let world = test_world(&[".,^"]);
        let entities = EntityRegistry::default();
        let mut fog = FogOfWar::new(3, 1);
        fog.update_visibility(&[(0, 0, 0)]);
        fog.update_visibility(&[(1, 0, 0)]);

        let snapshot = render_map_snapshot(&world, &entities, &fog, None, None);

        assert_eq!(snapshot, vec!["., ".to_string()]);
    }

    #[test]
    fn render_map_snapshot_uses_visible_priority_order() {
        let mut world = test_world(&["....."]);
        world.town = Some(Town {
            name: "Test Town".into(),
            x: 2,
            y: 0,
            npcs: Vec::new(),
        });
        world.graves.push((3, 0));

        let mut entities = EntityRegistry::default();
        spawn(&mut entities, EntityKind::Monster, (4, 0));

        let mut fog = FogOfWar::new(5, 1);
        fog.update_visibility(&[(2, 0, 10)]);

        let snapshot = render_map_snapshot(&world, &entities, &fog, Some((0, 0)), Some((1, 0)));

        assert_eq!(snapshot, vec!["#X☗†M".to_string()]);
    }

    #[test]
    fn render_map_snapshot_hides_entities_on_explored_only_tiles() {
        let world = test_world(&[".,"]);
        let mut entities = EntityRegistry::default();
        spawn(&mut entities, EntityKind::Monster, (0, 0));
        spawn(&mut entities, EntityKind::SquadMember, (1, 0));

        let mut fog = FogOfWar::new(2, 1);
        fog.update_visibility(&[(0, 0, 0)]);
        fog.update_visibility(&[(1, 0, 0)]);

        let snapshot = render_map_snapshot(&world, &entities, &fog, None, None);

        assert_eq!(snapshot, vec![".@".to_string()]);
    }

    #[test]
    fn render_map_snapshot_renders_resources_and_lairs() {
        let mut world = test_world(&["...."]);
        world.resources.push(ResourceDeposit {
            resource_type: ResourceType::Gold,
            x: 0,
            y: 0,
            amount: 10,
        });
        world.lairs.push(MonsterLair {
            id: 0,
            kind: LairKind::Camp,
            x: 1,
            y: 0,
            difficulty: LairDifficulty::Weak,
            cleared: false,
            discovered: false,
        });
        world.lairs.push(MonsterLair {
            id: 1,
            kind: LairKind::Cave,
            x: 2,
            y: 0,
            difficulty: LairDifficulty::Medium,
            cleared: true,
            discovered: true,
        });

        let entities = EntityRegistry::default();
        let mut fog = FogOfWar::new(4, 1);
        fog.update_visibility(&[(0, 0, 10)]);

        let snapshot = render_map_snapshot(&world, &entities, &fog, None, None);

        assert_eq!(snapshot, vec!["$▲x.".to_string()]);
    }
}
