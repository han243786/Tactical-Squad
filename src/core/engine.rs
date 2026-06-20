//! 游戏引擎 — 全局根调度器。
//!
//! ## 拓扑定位
//! - **父模块**: core_engine（根本身，无上级）
//! - **角色**: 持有所有子系统共享状态，每 tick 按序调度子系统。
//! - **通信规则**: 子模块不直接通信。引擎持有 WorldState 和 EntityRegistry，
//!   子系统通过引擎获取只读视图或可变引用。

use std::time::{Duration, Instant};

use crossterm::event::{self, Event as CrosstermEvent, KeyCode};

use crate::core::campaign::CampaignState;
use crate::entity::stats::{Attributes, EntityKind};
use crate::entity::{Entity, EntityRegistry};
use crate::render::TerminalRenderer;
use crate::ui::{Event, EventQueue};
use crate::world::{FogOfWar, WorldState};

pub const DEFAULT_TICK_RATE: u32 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    Stopped,
    Running,
    ShuttingDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineClockSnapshot {
    pub state: EngineState,
    pub tick_rate: u32,
    pub tick_count: u64,
    pub elapsed_game_time: Duration,
    pub paused: bool,
    pub game_speed: u32,
}

/// 游戏引擎 — 全局根节点。
///
/// 固定时间步 + 累加器。每 tick 调度顺序：
/// `ai → combat → entity → world → ui → render`
pub struct GameEngine {
    state: EngineState,
    tick_rate: u32,
    tick_duration: Duration,
    tick_count: u64,
    elapsed_game_time: Duration,
    last_frame: Instant,

    // ── 时间控制 ──
    pub paused: bool,
    pub game_speed: u32,

    // ── 玩家输入 ──
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub squad_destination: Option<(usize, usize)>,
    pub squad_gold: u32,
    pub inventory: crate::entity::item::Inventory,
    pub show_help: bool,
    pub monsters_killed: u32,
    pub command_queue: crate::combat::command::CommandQueue,
    pub campaign: CampaignState,

    // ── 共享状态（引擎持有，子系统通过引擎访问）──
    pub world: WorldState,
    pub entities: EntityRegistry,
    pub fog: FogOfWar,

    // ── 子系统 ──
    pub event_queue: EventQueue,
    renderer: TerminalRenderer,
}

impl GameEngine {
    pub fn new() -> Self {
        let tick_rate = DEFAULT_TICK_RATE;
        Self {
            state: EngineState::Stopped,
            paused: false,
            game_speed: 1,
            cursor_x: crate::world::WORLD_WIDTH / 2,
            cursor_y: crate::world::WORLD_HEIGHT / 2,
            squad_destination: None,
            squad_gold: 50,
            inventory: crate::entity::item::Inventory::default(),
            show_help: false,
            monsters_killed: 0,
            command_queue: crate::combat::command::CommandQueue::default(),
            campaign: CampaignState::new("l7-uninitialized", "frontier", None),
            tick_rate,
            tick_duration: Duration::from_secs_f64(1.0 / tick_rate as f64),
            tick_count: 0,
            elapsed_game_time: Duration::ZERO,
            last_frame: Instant::now(),
            world: WorldState::default(),
            entities: EntityRegistry::default(),
            fog: FogOfWar::new(crate::world::WORLD_WIDTH, crate::world::WORLD_HEIGHT),
            event_queue: EventQueue::new(),
            renderer: TerminalRenderer::new(),
        }
    }

    pub fn with_tick_rate(tick_rate: u32) -> Self {
        assert!(tick_rate > 0, "tick_rate must be positive");
        let mut engine = Self::new();
        engine.tick_rate = tick_rate;
        engine.tick_duration = Duration::from_secs_f64(1.0 / tick_rate as f64);
        engine
    }

    /// 启动主循环。
    pub fn run(&mut self, max_ticks: Option<u64>) {
        self.state = EngineState::Running;
        self.last_frame = Instant::now();
        let tick_limit = max_ticks.unwrap_or(u64::MAX);

        eprintln!(
            "[core_engine] 启动。tick_rate={} Hz, tick={:.2}ms",
            self.tick_rate,
            self.tick_duration.as_secs_f64() * 1000.0
        );

        let mut accumulator = Duration::ZERO;

        while self.state == EngineState::Running {
            let frame_start = Instant::now();
            let frame_delta = frame_start - self.last_frame;
            self.last_frame = frame_start;

            // 时间控制：暂停时冻结累加器；变速时乘以速度系数
            if !self.paused {
                accumulator +=
                    Duration::from_secs_f64(frame_delta.as_secs_f64() * self.game_speed as f64);
            }

            while accumulator >= self.tick_duration && self.state == EngineState::Running {
                self.tick();
                accumulator -= self.tick_duration;

                if self.tick_count >= tick_limit {
                    self.shutdown();
                    break;
                }
            }

            // 渲染（每帧一次，非固定步）
            let _interp = accumulator.as_secs_f64() / self.tick_duration.as_secs_f64();
            self.render();

            // 键盘输入轮询（非阻塞，1ms 超时）
            if event::poll(Duration::from_millis(1)).unwrap_or(false) {
                if let Ok(CrosstermEvent::Key(key)) = event::read() {
                    match key.code {
                        KeyCode::Char('q') => self.shutdown(),
                        KeyCode::Char(' ') => {
                            self.paused = !self.paused;
                            eprintln!("[input] {}", if self.paused { "暂停" } else { "恢复" });
                        }
                        KeyCode::Char('1') => {
                            self.game_speed = 1;
                            eprintln!("[input] 速度: 1x");
                        }
                        KeyCode::Char('2') => {
                            self.game_speed = 2;
                            eprintln!("[input] 速度: 2x");
                        }
                        KeyCode::Char('3') => {
                            self.game_speed = 4;
                            eprintln!("[input] 速度: 4x");
                        }
                        KeyCode::Char('4') => {
                            self.game_speed = 8;
                            eprintln!("[input] 速度: 8x");
                        }
                        KeyCode::Up => {
                            if self.cursor_y > 0 {
                                self.cursor_y -= 1;
                            }
                        }
                        KeyCode::Down => {
                            if self.cursor_y + 1 < self.world.height {
                                self.cursor_y += 1;
                            }
                        }
                        KeyCode::Left => {
                            if self.cursor_x > 0 {
                                self.cursor_x -= 1;
                            }
                        }
                        KeyCode::Right => {
                            if self.cursor_x + 1 < self.world.width {
                                self.cursor_x += 1;
                            }
                        }
                        KeyCode::Enter => {
                            if self.world.is_passable(self.cursor_x, self.cursor_y) {
                                self.squad_destination = Some((self.cursor_x, self.cursor_y));
                                eprintln!("[input] 目的地: ({}, {})", self.cursor_x, self.cursor_y);
                            }
                        }
                        KeyCode::Char('r') => self.try_recruit(),
                        KeyCode::Char('b') => self.try_buy_equipment(),
                        KeyCode::Char('e') => self.auto_equip_from_inventory(),
                        KeyCode::Char('d') => self.venture_deeper(),
                        KeyCode::Char('s') => self.sell_equipment(),
                        KeyCode::Char('h') => self.show_help = !self.show_help,
                        KeyCode::Char('c') => self.craft_equipment(),
                        KeyCode::Char('o') => self.campaign_select_next_objective(),
                        KeyCode::Char('p') => self.campaign_prepare_supplies(),
                        KeyCode::Char('g') => self.campaign_advance_expedition(),
                        KeyCode::Char('v') => self.campaign_build_or_use_outpost(),
                        KeyCode::F(5) => self.save_game(),
                        KeyCode::F(9) => self.load_game(),
                        _ => {}
                    }
                }
            }
        }

        eprintln!(
            "[core_engine] 退出。总 tick={}, 游戏时间={:.2}s",
            self.tick_count,
            self.elapsed_game_time.as_secs_f64()
        );
    }

    /// 执行一个逻辑帧。
    ///
    /// 调度顺序严格：ai → move → combat → entity → world → ui
    pub fn tick(&mut self) {
        self.tick_count += 1;
        self.elapsed_game_time += self.tick_duration;

        let dt = self.tick_duration.as_secs_f64();

        // 1. AI 决策
        crate::ai::process(
            &self.world,
            &self.entities,
            &mut self.event_queue,
            self.tick_count,
        );
        // 1.5. 消费玩家指令
        self.process_commands();
        // 2. 资源收集
        self.collect_resources();
        // 3. 小队移动
        self.process_squad_movement();
        // 4. 事件移动处理
        self.process_moves();
        // 5. 战斗结算
        crate::combat::process(&mut self.entities, &mut self.event_queue, self.tick_count);
        // 6. XP/金币/装备分配
        self.process_xp_awards();
        // 7. 实体更新
        crate::entity::update(&mut self.entities, dt, &mut self.event_queue);
        // 8. 死亡墓碑
        self.process_deaths();
        // 9. 城镇治疗
        self.town_heal();
        // 10. 世界更新
        crate::world::update(&mut self.world, dt, self.tick_count);
        // 11. UI 处理
        crate::ui::process(&mut self.event_queue, self.tick_count);
        // 12. 据点清理检测
        self.check_lair_clearing();
        // 13. 胜利/失败检测
        self.check_win_lose();
        // 14. 发现检测
        self.check_discoveries();
        // 15. 战争迷雾
        self.update_fog_of_war();

        // 日志：每 120 tick 输出摘要
        if self.tick_count % 120 == 0 {
            eprintln!(
                "[{}] tick={} time={:.0}s squad={} monsters={} gold={} kills={} depth={}",
                if self.paused { "⏸" } else { "▶" },
                self.tick_count,
                self.elapsed_game_time.as_secs_f64(),
                self.entities
                    .alive()
                    .filter(|e| e.kind == EntityKind::SquadMember)
                    .count(),
                self.entities
                    .alive()
                    .filter(|e| e.kind == EntityKind::Monster)
                    .count(),
                self.squad_gold,
                self.monsters_killed,
                self.world.depth,
            );
        }
    }

    /// 渲染当前帧。
    fn render(&mut self) {
        let campaign_panel = self.campaign.hud_lines();
        self.renderer.render(
            &self.world,
            &self.entities,
            &self.event_queue,
            &self.fog,
            self.tick_count,
            self.paused,
            self.game_speed,
            self.cursor_x,
            self.cursor_y,
            self.squad_destination,
            self.squad_gold,
            self.inventory.len() as u32,
            self.cleared_lair_count() as u32,
            self.world.depth,
            self.show_help,
            self.elapsed_game_time.as_secs(),
            self.monsters_killed,
            &campaign_panel,
        );
    }

    /// 处理 EntityMove 事件，更新实体在 EntityRegistry 中的位置。
    fn process_moves(&mut self) {
        use crate::ui::Event;

        let mut moves: Vec<(u64, (usize, usize))> = Vec::new();

        self.event_queue.drain_filter(|event| {
            if let Event::EntityMove { entity_id, to, .. } = event {
                moves.push((*entity_id, *to));
                true
            } else {
                false
            }
        });

        for (entity_id, new_pos) in moves {
            if let Some(entity) = self.entities.get_mut(entity_id) {
                entity.pos = new_pos;
            }
        }
    }

    /// 到达目的地后将队员散开到相邻格子。
    fn spread_squad_formation(&mut self, dest: (usize, usize)) {
        // 收集队员 ID 和目标位置
        let squad_ids: Vec<u64> = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .map(|e| e.id)
            .collect();

        let offsets = [
            (0, 0),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ];
        for (i, &id) in squad_ids.iter().enumerate() {
            let (ox, oy) = offsets[i % offsets.len()];
            let nx = (dest.0 as isize + ox).clamp(0, self.world.width as isize - 1) as usize;
            let ny = (dest.1 as isize + oy).clamp(0, self.world.height as isize - 1) as usize;
            if self.world.is_passable(nx, ny) {
                if let Some(entity) = self.entities.get_mut(id) {
                    entity.pos = (nx, ny);
                }
            }
        }
    }

    /// 消费玩家指令队列。
    fn process_commands(&mut self) {
        use crate::combat::command::PlayerCommand;
        use crate::ui::Event;

        for cmd in self.command_queue.drain() {
            match cmd {
                PlayerCommand::AttackTarget {
                    attacker_id,
                    target_id,
                } => {
                    if let Some(target) = self.entities.get(target_id) {
                        let tpos = target.pos;
                        // 如果不在攻击范围，先寻路
                        if let Some(attacker) = self.entities.get(attacker_id) {
                            let dist = ((attacker.pos.0 as isize - tpos.0 as isize).pow(2)
                                + (attacker.pos.1 as isize - tpos.1 as isize).pow(2))
                                as f64;
                            if dist > 2.25 {
                                // > 1.5 格
                                if let Some(next) =
                                    crate::ai::find_path_step(&self.world, attacker.pos, tpos)
                                {
                                    self.event_queue.push(Event::EntityMove {
                                        entity_id: attacker_id,
                                        from: attacker.pos,
                                        to: next,
                                    });
                                }
                            }
                        }
                        // 攻击
                        self.event_queue.push(Event::Attack {
                            attacker_id,
                            defender_id: target_id,
                        });
                    }
                }
                PlayerCommand::HealTarget {
                    medic_id,
                    wounded_id,
                } => {
                    if let Some(wounded) = self.entities.get(wounded_id) {
                        let wpos = wounded.pos;
                        if let Some(medic) = self.entities.get(medic_id) {
                            let dist = ((medic.pos.0 as isize - wpos.0 as isize).pow(2)
                                + (medic.pos.1 as isize - wpos.1 as isize).pow(2))
                                as f64;
                            if dist > 2.25 {
                                if let Some(next) =
                                    crate::ai::find_path_step(&self.world, medic.pos, wpos)
                                {
                                    self.event_queue.push(Event::EntityMove {
                                        entity_id: medic_id,
                                        from: medic.pos,
                                        to: next,
                                    });
                                }
                            } else {
                                // 在范围内: 急救
                                let heal = crate::skill::medical::bandage_hp(5); // 默认医疗技能 5
                                if let Some(w) = self.entities.get_mut(wounded_id) {
                                    w.attrs.hp = (w.attrs.hp + heal).min(w.total_max_hp());
                                    self.event_queue
                                        .push(Event::Message(format!("急救: +{} HP", heal)));
                                }
                            }
                        }
                    }
                }
                PlayerCommand::MoveTo { entity_id, x, y } => {
                    if let Some(entity) = self.entities.get(entity_id) {
                        if let Some(next) =
                            crate::ai::find_path_step(&self.world, entity.pos, (x, y))
                        {
                            self.event_queue.push(Event::EntityMove {
                                entity_id,
                                from: entity.pos,
                                to: next,
                            });
                        }
                    }
                }
            }
        }
    }

    /// 小队移动：如果有 squad_destination，每个队员向目标 BFS 寻路一步。
    /// 到达目的地后清除 destination。
    pub fn initialize_campaign_session(&mut self) {
        self.campaign = CampaignState::from_world(&self.world);
        self.campaign.sync_from_runtime(
            &self.world,
            &self.entities,
            self.squad_gold,
            self.inventory.len(),
        );
        self.event_queue
            .push(Event::Message("L7 campaign session ready".into()));
    }

    pub fn campaign_select_next_objective(&mut self) {
        self.campaign.sync_from_runtime(
            &self.world,
            &self.entities,
            self.squad_gold,
            self.inventory.len(),
        );
        let message = self.campaign.select_next_objective();
        self.event_queue
            .push(Event::Message(format!("L7 objective {message}")));
    }

    pub fn campaign_prepare_supplies(&mut self) {
        self.campaign.sync_from_runtime(
            &self.world,
            &self.entities,
            self.squad_gold,
            self.inventory.len(),
        );
        let message = self.campaign.prepare_supplies(&mut self.squad_gold);
        self.event_queue
            .push(Event::Message(format!("L7 preparation {message}")));
    }

    pub fn campaign_build_or_use_outpost(&mut self) {
        let position =
            if self.world.generated && self.world.is_passable(self.cursor_x, self.cursor_y) {
                (self.cursor_x, self.cursor_y)
            } else {
                self.world
                    .town
                    .as_ref()
                    .map(|town| (town.x, town.y))
                    .unwrap_or((
                        crate::world::WORLD_WIDTH / 2,
                        crate::world::WORLD_HEIGHT / 2,
                    ))
            };
        let message = self.campaign.establish_or_use_outpost(position);
        self.event_queue
            .push(Event::Message(format!("L7 base {message}")));
    }

    pub fn campaign_advance_expedition(&mut self) {
        self.campaign.sync_from_runtime(
            &self.world,
            &self.entities,
            self.squad_gold,
            self.inventory.len(),
        );
        match self.campaign.advance_expedition(
            &mut self.world,
            &mut self.entities,
            &mut self.squad_gold,
            &mut self.event_queue,
        ) {
            Ok(record) => {
                self.event_queue.push(Event::Message(format!(
                    "L7 expedition advanced: {}",
                    record.summary()
                )));
            }
            Err(error) => {
                self.event_queue
                    .push(Event::Message(format!("L7 expedition blocked: {error}")));
            }
        }
    }

    fn process_squad_movement(&mut self) {
        use crate::ui::Event;

        let dest = match self.squad_destination {
            Some(d) => d,
            None => return,
        };

        let squad_ids: Vec<(u64, (usize, usize))> = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .map(|e| (e.id, e.pos))
            .collect();

        let mut all_arrived = true;

        for (id, pos) in squad_ids {
            if pos == dest {
                continue;
            }
            all_arrived = false;

            if let Some(next) = crate::ai::find_path_step(&self.world, pos, dest) {
                self.event_queue.push(Event::EntityMove {
                    entity_id: id,
                    from: pos,
                    to: next,
                });
            }
        }

        if all_arrived {
            let final_dest = dest;
            self.squad_destination = None;
            self.spread_squad_formation(final_dest);
            eprintln!("[input] 小队已到达目的地");
        }
    }

    /// 消费 MonsterKilled 事件，给所有活着的 SquadMember 分配 XP + 装备掉落。
    fn process_xp_awards(&mut self) {
        use crate::ui::Event;

        let mut total_xp = 0u32;
        let mut dropped_equipment: Vec<crate::entity::item::Equipment> = Vec::new();

        let mut gold_earned = 0u32;
        self.event_queue.drain_filter(|event| {
            if let Event::MonsterKilled {
                gold,
                equipment_drop,
                ..
            } = event
            {
                total_xp += 20;
                gold_earned += *gold;
                if let Some(eq) = equipment_drop.clone() {
                    dropped_equipment.push(eq);
                }
                self.monsters_killed += 1;
                true
            } else {
                false
            }
        });
        self.squad_gold += gold_earned;

        // 分配 XP
        if total_xp > 0 {
            let xp_per_member = total_xp;
            for entity in self.entities.alive_mut() {
                if entity.kind == EntityKind::SquadMember {
                    if entity.attrs.add_xp(xp_per_member) {
                        self.event_queue.push(crate::ui::Event::SquadLevelUp {
                            name: entity.name.clone(),
                            new_lvl: entity.attrs.lvl,
                        });
                    }
                }
            }
        }

        // 装备掉落进入共享仓库
        for eq in dropped_equipment {
            let eq_name = eq.name.clone();
            self.inventory.add(eq);
            self.event_queue.push(Event::Message(format!(
                "获得装备: {} (已存入仓库)",
                eq_name
            )));
        }
    }

    /// F5 存档
    fn save_game(&mut self) {
        self.campaign.sync_from_runtime(
            &self.world,
            &self.entities,
            self.squad_gold,
            self.inventory.len(),
        );

        let entities_raw: Vec<String> = self
            .entities
            .all()
            .iter()
            .map(|e| {
                let eq_names: Vec<String> = e
                    .equipment
                    .items()
                    .iter()
                    .map(|eq| {
                        format!(
                            "{}|{}|{}|{}",
                            eq.name, eq.atk_bonus, eq.def_bonus, eq.hp_bonus
                        )
                    })
                    .collect();
                format!(
                    "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                    e.name,
                    match e.kind {
                        EntityKind::SquadMember => "S",
                        EntityKind::Monster => "M",
                        EntityKind::Npc => "N",
                    },
                    e.attrs.hp,
                    e.attrs.max_hp,
                    e.attrs.attack,
                    e.attrs.defense,
                    e.attrs.speed,
                    e.attrs.lvl,
                    e.attrs.xp,
                    e.attrs.xp_to_next,
                    e.pos.0,
                    e.pos.1,
                    if e.alive { "1" } else { "0" },
                    eq_names.join(",")
                )
            })
            .collect();

        let inventory_raw: Vec<String> = self
            .inventory
            .items()
            .iter()
            .map(|eq| {
                format!(
                    "{}|{}|{}|{}",
                    eq.name, eq.atk_bonus, eq.def_bonus, eq.hp_bonus
                )
            })
            .collect();

        let lairs_cleared: Vec<(usize, bool)> =
            self.world.lairs.iter().map(|l| (l.id, l.cleared)).collect();

        let campaign_raw = self.campaign.serialize_lines();

        match crate::save::save_state_with_campaign(
            crate::save::default_save_path(),
            self.world.seed,
            self.world.depth,
            self.tick_count,
            self.elapsed_game_time.as_secs_f64(),
            self.squad_gold,
            &self.fog.explored_grid(),
            &lairs_cleared,
            &entities_raw,
            &inventory_raw,
            &campaign_raw,
        ) {
            Ok(()) => eprintln!("[save] 存档成功"),
            Err(e) => eprintln!("[save] 存档失败: {}", e),
        }
    }

    /// F9 读档
    fn load_game(&mut self) {
        let lines = match crate::save::load_state(crate::save::default_save_path()) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("[load] 读档失败: {}", e);
                return;
            }
        };

        // 解析存档行
        let mut world_seed = 0u64;
        let campaign_raw = crate::save::campaign_lines(&lines);
        let mut gold = 0u32;
        let mut explored_cells: Vec<(usize, usize)> = Vec::new();
        let mut lair_states: Vec<(usize, bool)> = Vec::new();
        let mut entity_lines: Vec<String> = Vec::new();
        let mut inventory_items: Vec<(String, i32, i32, i32)> = Vec::new();

        for line in &lines {
            if let Some(v) = line.strip_prefix("world_seed: ") {
                world_seed = v.parse().unwrap_or(0);
            } else if let Some(v) = line.strip_prefix("depth: ") {
                self.world.depth = v.parse().unwrap_or(1);
            } else if let Some(v) = line.strip_prefix("gold: ") {
                gold = v.parse().unwrap_or(0);
            } else if let Some(v) = line.strip_prefix("explored: ") {
                if !v.is_empty() {
                    explored_cells = v
                        .split(' ')
                        .filter_map(|p| {
                            let mut parts = p.split(',');
                            Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
                        })
                        .collect();
                }
            } else if let Some(v) = line.strip_prefix("lairs: ") {
                lair_states = v
                    .split(' ')
                    .filter_map(|p| {
                        let mut parts = p.split(':');
                        Some((parts.next()?.parse().ok()?, parts.next()? == "1"))
                    })
                    .collect();
            } else if let Some(v) = line.strip_prefix("entity: ") {
                entity_lines.push(v.to_string());
            } else if let Some(v) = line.strip_prefix("inventory: ") {
                let parts: Vec<&str> = v.split('|').collect();
                if parts.len() >= 4 {
                    inventory_items.push((
                        parts[0].to_string(),
                        parts[1].parse().unwrap_or(0),
                        parts[2].parse().unwrap_or(0),
                        parts[3].parse().unwrap_or(0),
                    ));
                }
            }
        }

        // 恢复世界（重新生成）
        let mut world_gen = crate::world::generator::WorldGenerator::new(world_seed);
        world_gen.generate(&mut self.world);

        // 恢复迷雾
        for (x, y) in explored_cells {
            if x < self.world.width && y < self.world.height {
                self.fog.mark_explored(x, y);
            }
        }

        // 恢复据点状态
        for (id, cleared) in lair_states {
            if let Some(lair) = self.world.lairs.iter_mut().find(|l| l.id == id) {
                lair.cleared = cleared;
            }
        }

        // 清空旧实体，恢复新实体
        self.entities = EntityRegistry::default();
        for line in &entity_lines {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() < 14 {
                continue;
            }
            let kind = match parts[1] {
                "M" => EntityKind::Monster,
                "S" => EntityKind::SquadMember,
                _ => EntityKind::Npc,
            };
            let mut attrs = Attributes::squad_default();
            attrs.hp = parts[2].parse().unwrap_or(100);
            attrs.max_hp = parts[3].parse().unwrap_or(100);
            attrs.attack = parts[4].parse().unwrap_or(15);
            attrs.defense = parts[5].parse().unwrap_or(10);
            attrs.speed = parts[6].parse().unwrap_or(5);
            attrs.lvl = parts[7].parse().unwrap_or(1);
            attrs.xp = parts[8].parse().unwrap_or(0);
            attrs.xp_to_next = parts[9].parse().unwrap_or(100);

            let mut equipment = crate::entity::item::EquipmentSet::default();
            if parts.len() > 13 && !parts[13].is_empty() {
                for eq_str in parts[13].split(',') {
                    let ep: Vec<&str> = eq_str.split('|').collect();
                    if ep.len() >= 4 {
                        let eq = crate::entity::item::Equipment {
                            name: ep[0].to_string(),
                            slot: crate::entity::item::EquipmentSlot::Accessory,
                            quality: crate::entity::item::Quality::Common,
                            atk_bonus: ep[1].parse().unwrap_or(0),
                            def_bonus: ep[2].parse().unwrap_or(0),
                            hp_bonus: ep[3].parse().unwrap_or(0),
                        };
                        equipment.equip(eq);
                    }
                }
            }

            self.entities.spawn(Entity {
                id: 0,
                name: parts[0].to_string(),
                kind,
                attrs,
                alive: parts[12] == "1",
                pos: (
                    parts[10].parse().unwrap_or(0),
                    parts[11].parse().unwrap_or(0),
                ),
                equipment,
            });
        }

        // 恢复仓库
        self.inventory = crate::entity::item::Inventory::default();
        for (name, atk, def, hp) in &inventory_items {
            self.inventory.add(crate::entity::item::Equipment {
                name: name.clone(),
                slot: crate::entity::item::EquipmentSlot::Accessory,
                quality: crate::entity::item::Quality::Common,
                atk_bonus: *atk,
                def_bonus: *def,
                hp_bonus: *hp,
            });
        }

        self.squad_gold = gold;
        self.campaign = crate::core::campaign::CampaignState::from_save_lines(&campaign_raw)
            .unwrap_or_else(|| crate::core::campaign::CampaignState::from_world(&self.world));
        self.campaign.sync_from_runtime(
            &self.world,
            &self.entities,
            self.squad_gold,
            self.inventory.len(),
        );
        self.event_queue
            .push(crate::ui::Event::Message("读档成功！".into()));
        eprintln!("[load] 读档成功");
    }

    /// 在城镇招募新队员：金币 >= 30，任意队员在城镇 3 格内。
    fn try_recruit(&mut self) {
        let town = match &self.world.town {
            Some(t) => (t.x, t.y),
            None => {
                eprintln!("[recruit] 没有城镇");
                return;
            }
        };

        let near_town = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .any(|e| {
                let dx = e.pos.0 as isize - town.0 as isize;
                let dy = e.pos.1 as isize - town.1 as isize;
                dx * dx + dy * dy <= 3 * 3
            });

        if !near_town {
            eprintln!("[recruit] 需要在城镇附近");
            return;
        }

        const RECRUIT_COST: u32 = 30;
        if self.squad_gold < RECRUIT_COST {
            eprintln!(
                "[recruit] 金币不足 (需要 {}, 当前 {})",
                RECRUIT_COST, self.squad_gold
            );
            return;
        }

        self.squad_gold -= RECRUIT_COST;

        let names = [
            "新兵·铁锤",
            "新兵·风语",
            "新兵·石盾",
            "新兵·影刃",
            "新兵·霜月",
        ];
        let name = names[self.tick_count as usize % names.len()];

        let mut equipment = crate::entity::item::EquipmentSet::default();
        equipment.equip(crate::entity::item::Equipment::rusty_sword());
        equipment.equip(crate::entity::item::Equipment::leather_armor());

        let mut attrs = crate::entity::stats::Attributes::squad_default();
        // 随机属性 ±10%
        let variation = |base: i32| -> i32 {
            let delta = (base as f64 * 0.1) as i32;
            base + (self.tick_count as i32 % (delta * 2 + 1)) - delta
        };
        attrs.max_hp = variation(attrs.max_hp);
        attrs.hp = attrs.max_hp;
        attrs.attack = variation(attrs.attack);
        attrs.defense = variation(attrs.defense);

        self.entities.spawn(crate::entity::Entity {
            id: 0,
            name: name.to_string(),
            kind: EntityKind::SquadMember,
            attrs,
            alive: true,
            pos: (town.0, town.1),
            equipment,
        });

        self.event_queue.push(crate::ui::Event::Message(format!(
            "{} 加入了小队！(-{} 金币)",
            name, RECRUIT_COST
        )));
    }

    /// 城镇治疗：附近队友每 tick 回血。
    fn town_heal(&mut self) {
        let town = match &self.world.town {
            Some(t) => (t.x, t.y),
            None => return,
        };
        for entity in self.entities.alive_mut() {
            if entity.kind != EntityKind::SquadMember {
                continue;
            }
            let dx = entity.pos.0 as isize - town.0 as isize;
            let dy = entity.pos.1 as isize - town.1 as isize;
            if dx * dx + dy * dy <= 3 * 3 {
                let heal = 2 + self.world.depth as i32;
                entity.attrs.hp = (entity.attrs.hp + heal).min(entity.total_max_hp());
            }
        }
    }

    /// 在城镇购买装备：花费 20 金币，从仓库取随机装备给队员。
    fn try_buy_equipment(&mut self) {
        let town = match &self.world.town {
            Some(t) => (t.x, t.y),
            None => {
                eprintln!("[shop] 没有城镇");
                return;
            }
        };
        let near_town = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .any(|e| {
                let dx = e.pos.0 as isize - town.0 as isize;
                let dy = e.pos.1 as isize - town.1 as isize;
                dx * dx + dy * dy <= 3 * 3
            });
        if !near_town {
            eprintln!("[shop] 需要在城镇附近");
            return;
        }

        const BUY_COST: u32 = 20;
        if self.squad_gold < BUY_COST {
            eprintln!("[shop] 金币不足");
            return;
        }
        if self.inventory.len() == 0 {
            eprintln!("[shop] 仓库为空");
            return;
        }

        self.squad_gold -= BUY_COST;
        let eq = match self.inventory.take_first() {
            Some(e) => e,
            None => {
                self.squad_gold += BUY_COST;
                return;
            }
        };
        if let Some(entity) = self
            .entities
            .alive_mut()
            .find(|e| e.kind == EntityKind::SquadMember)
        {
            let eq_name = eq.name.clone();
            entity.equipment.equip(eq);
            self.event_queue.push(crate::ui::Event::Message(format!(
                "{} 装备了 {} (-{} 金币)",
                entity.name, eq_name, BUY_COST
            )));
        }
    }

    /// 仓库装备自动分配给装备最差的队员。
    fn auto_equip_from_inventory(&mut self) {
        // 先收集所有仓库物品
        let mut items: Vec<crate::entity::item::Equipment> = Vec::new();
        while let Some(eq) = self.inventory.take_first() {
            items.push(eq);
        }

        let mut distributed = 0u32;
        for eq in items {
            let eq_name = eq.name.clone();
            // 找总属性最低的活着的队员
            let target_id = self
                .entities
                .alive()
                .filter(|e| e.kind == EntityKind::SquadMember)
                .min_by_key(|e| e.total_attack() + e.total_defense() + e.total_max_hp())
                .map(|e| e.id);

            if let Some(id) = target_id {
                if let Some(entity) = self.entities.get_mut(id) {
                    entity.equipment.equip(eq);
                    distributed += 1;
                    self.event_queue.push(crate::ui::Event::Message(format!(
                        "{} 装备了 {}",
                        entity.name, eq_name
                    )));
                }
            }
        }
        eprintln!("[equip] 分配了 {} 件装备", distributed);
    }

    /// 制造：合并仓库两件同品质装备升级。
    fn craft_equipment(&mut self) {
        use crate::entity::item::{craft_pair, CraftError};

        if self.inventory.len() < 2 {
            eprintln!("[craft] 需要至少 2 件装备");
            return;
        }

        // 取前两件
        let eq1 = self.inventory.take_first().unwrap();
        let eq2 = self.inventory.take_first().unwrap();

        match craft_pair(&eq1, &eq2) {
            Ok(new_eq) => {
                self.inventory.add(new_eq);
                self.event_queue
                    .push(crate::ui::Event::Message("合成成功！装备品质提升！".into()));
            }
            Err(CraftError::QualityMismatch) => {
                self.inventory.add(eq1);
                self.inventory.add(eq2);
                eprintln!("[craft] 两件装备品质不同，无法合成");
            }
            Err(CraftError::MaxQuality) => {
                self.inventory.add(eq1);
                self.inventory.add(eq2);
                eprintln!("[craft] 传说已是最高品质");
            }
        }
    }

    /// 在城镇出售仓库第一件装备。
    fn sell_equipment(&mut self) {
        let town = match &self.world.town {
            Some(t) => (t.x, t.y),
            None => {
                eprintln!("[sell] 没有城镇");
                return;
            }
        };
        let near_town = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .any(|e| {
                let dx = e.pos.0 as isize - town.0 as isize;
                let dy = e.pos.1 as isize - town.1 as isize;
                dx * dx + dy * dy <= 3 * 3
            });
        if !near_town {
            eprintln!("[sell] 需要在城镇附近");
            return;
        }

        if let Some(eq) = self.inventory.take_first() {
            let value = crate::interaction::trade::sell_price(&eq);
            self.squad_gold += value;
            self.event_queue.push(crate::ui::Event::Message(format!(
                "出售 {} (+{} 金币)",
                eq.name, value
            )));
        } else {
            eprintln!("[sell] 仓库为空");
        }
    }

    /// 进入更深层：保留小队，重新生成世界。
    fn venture_deeper(&mut self) {
        let town = match &self.world.town {
            Some(t) => (t.x, t.y),
            None => {
                eprintln!("[depth] 没有城镇");
                return;
            }
        };
        let near_town = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .any(|e| {
                let dx = e.pos.0 as isize - town.0 as isize;
                let dy = e.pos.1 as isize - town.1 as isize;
                dx * dx + dy * dy <= 3 * 3
            });
        if !near_town {
            eprintln!("[depth] 需要在城镇附近");
            return;
        }

        let all_cleared = self.world.lairs.iter().all(|l| l.cleared);
        let no_monsters = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::Monster)
            .count()
            == 0;
        if !all_cleared || !no_monsters {
            eprintln!("[depth] 需要清完所有据点和怪物才能深入");
            return;
        }

        let new_depth = self.world.depth + 1;
        let new_seed = self.world.seed.wrapping_add(new_depth as u64 * 7777);

        // 保存小队数据
        let squad_snapshot: Vec<crate::entity::Entity> = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .cloned()
            .collect();

        // 清空所有实体
        self.entities = EntityRegistry::default();

        // 重新生成世界
        let mut world_gen = crate::world::generator::WorldGenerator::new(new_seed);
        self.world = crate::world::WorldState::default();
        world_gen.generate(&mut self.world);
        self.world.depth = new_depth;

        // 恢复小队（放置到新城镇位置）
        let town_pos = self
            .world
            .town
            .as_ref()
            .map(|t| (t.x, t.y))
            .unwrap_or((40, 20));
        for mut member in squad_snapshot {
            member.pos = town_pos;
            self.entities.spawn(member);
        }

        // 生成怪物（带深度加成）
        self.spawn_monsters_for_depth();
        // 额外游荡怪物
        self.spawn_wandering_monsters();

        // 重置迷雾
        self.fog = FogOfWar::new(self.world.width, self.world.height);

        self.event_queue.push(crate::ui::Event::Message(format!(
            "进入第 {} 层... 世界已重置",
            new_depth
        )));
        eprintln!("[depth] 进入第 {} 层, seed={}", new_depth, new_seed);
    }

    /// 生成游荡怪物（不绑定据点）。
    fn spawn_wandering_monsters(&mut self) {
        let count = 2 + self.world.depth as usize * 2;
        let passable = self.world.passable_tiles();
        let depth_bonus = self.world.depth.saturating_sub(1) as i32;
        for i in 0..count {
            let pos = passable[(i * 73 + self.world.seed as usize) % passable.len()];
            let hp = 20 + depth_bonus * 8;
            self.entities.spawn(Entity {
                id: 0,
                name: format!("流浪者·{}", ('α' as u8 + i as u8) as char),
                kind: EntityKind::Monster,
                attrs: Attributes::monster(hp, 6 + depth_bonus, 2 + depth_bonus / 2, 4),
                alive: true,
                pos,
                equipment: crate::entity::item::EquipmentSet::default(),
            });
        }
    }

    /// 根据深度生成怪物（属性随深度增长）。
    fn spawn_monsters_for_depth(&mut self) {
        let depth_bonus = (self.world.depth.saturating_sub(1)) as i32;
        let lairs = self.world.lairs.clone();
        for lair in &lairs {
            let (base_name, hp_base, atk, def, spd, count) = match lair.difficulty {
                crate::world::terrain::LairDifficulty::Weak => {
                    ("哥布林", 25, 8, 3, 3, 2 + lair.id % 2)
                }
                crate::world::terrain::LairDifficulty::Medium => {
                    if lair.id % 2 == 0 {
                        ("骷髅兵", 45, 12, 5, 2, 2 + lair.id % 2)
                    } else {
                        ("森林狼", 40, 10, 4, 6, 2 + lair.id % 2)
                    }
                }
                crate::world::terrain::LairDifficulty::Strong => {
                    ("石像鬼", 60, 14, 8, 2, 1 + lair.id % 2)
                }
            };
            for i in 0..count {
                let hp = hp_base + depth_bonus * 10;
                let atk = atk + depth_bonus * 2;
                let def = def + depth_bonus;
                let ox = lair
                    .x
                    .saturating_add((lair.id + i) % 5)
                    .saturating_sub(2)
                    .min(self.world.width - 1);
                let oy = lair
                    .y
                    .saturating_add((lair.id * 3 + i) % 5)
                    .saturating_sub(2)
                    .min(self.world.height - 1);
                self.entities.spawn(Entity {
                    id: 0,
                    name: format!("{}·{}", base_name, ('A' as u8 + i as u8) as char),
                    kind: EntityKind::Monster,
                    attrs: Attributes::monster(hp, atk, def, spd),
                    alive: true,
                    pos: (ox, oy),
                    equipment: crate::entity::item::EquipmentSet::default(),
                });
            }
        }
    }

    /// 发现检测：首次看到据点或城镇时通知。
    fn check_discoveries(&mut self) {
        for lair in &mut self.world.lairs {
            if !lair.discovered && self.fog.is_visible(lair.x, lair.y) {
                lair.discovered = true;
                self.event_queue.push(crate::ui::Event::Message(format!(
                    "发现{}（{}）",
                    lair.kind.name(),
                    lair.difficulty.name()
                )));
            }
        }
    }

    /// 处理队员死亡：在地图上留下墓碑。
    fn process_deaths(&mut self) {
        use crate::ui::Event;
        self.event_queue.drain_filter(|event| {
            if let Event::EntityDied { id, .. } = event {
                if let Some(entity) = self.entities.get(*id) {
                    if entity.kind == EntityKind::SquadMember {
                        self.world.graves.push(entity.pos);
                    }
                }
                true
            } else {
                false
            }
        });
    }

    /// 队员踩到资源格自动收集。
    fn collect_resources(&mut self) {
        let squad_positions: Vec<(usize, usize)> = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .map(|e| e.pos)
            .collect();

        let mut collected = 0u32;
        self.world.resources.retain(|r| {
            let on_it = squad_positions.iter().any(|&(x, y)| x == r.x && y == r.y);
            if on_it {
                let value = (r.amount / 5).max(5).min(15);
                self.squad_gold += value as u32;
                collected += value as u32;
                false // 移除
            } else {
                true
            }
        });

        if collected > 0 {
            self.event_queue.push(crate::ui::Event::Message(format!(
                "收集到资源 (+{} 金币)",
                collected
            )));
        }
    }

    /// 胜利/失败检测。
    fn check_win_lose(&mut self) {
        let all_cleared = self.world.lairs.iter().all(|l| l.cleared);
        let squad_alive = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .count();

        if all_cleared && self.tick_count % 30 == 0 {
            self.event_queue.push(crate::ui::Event::Message(
                "🏆 所有据点已清理！胜利！".into(),
            ));
        }
        if squad_alive == 0 && self.tick_count % 30 == 0 {
            self.event_queue
                .push(crate::ui::Event::Message("💀 全军覆没...".into()));
        }
    }

    /// 已清理据点数
    fn cleared_lair_count(&self) -> usize {
        self.world.lairs.iter().filter(|l| l.cleared).count()
    }

    /// 检测据点是否已清理（范围内无活怪物）。
    fn check_lair_clearing(&mut self) {
        for lair in &mut self.world.lairs {
            if lair.cleared {
                continue;
            }
            let has_monsters = self
                .entities
                .alive()
                .filter(|e| e.kind == EntityKind::Monster)
                .any(|e| {
                    let dx = e.pos.0 as isize - lair.x as isize;
                    let dy = e.pos.1 as isize - lair.y as isize;
                    dx * dx + dy * dy <= 5 * 5
                });
            if !has_monsters {
                lair.cleared = true;
                self.event_queue.push(crate::ui::Event::Message(format!(
                    "{} ({},{}) 已清理！",
                    lair.kind.name(),
                    lair.x,
                    lair.y
                )));
            }
        }
    }

    /// 更新战争迷雾：从所有活着的 SquadMember 提取位置和视野范围，
    /// 传给 FogOfWar 计算当前可见性。
    ///
    /// 这是父子通信的标准模式：
    /// - FogOfWar（world_gen 子节点）不依赖 Entity 类型
    /// - Entity 数据（entity_system 子节点）不感知迷雾
    /// - core_engine（父模块）在两者间做数据转换
    fn update_fog_of_war(&mut self) {
        let observers: Vec<(usize, usize, u32)> = self
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .map(|e| (e.pos.0, e.pos.1, e.attrs.vision_range))
            .collect();

        self.fog.update_visibility(&observers);
    }

    pub fn shutdown(&mut self) {
        self.state = EngineState::ShuttingDown;
    }

    // ─── 查询接口 ───

    pub fn state(&self) -> EngineState {
        self.state
    }
    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }
    pub fn elapsed_game_time(&self) -> Duration {
        self.elapsed_game_time
    }
    pub fn tick_rate(&self) -> u32 {
        self.tick_rate
    }
    pub fn clock_snapshot(&self) -> EngineClockSnapshot {
        EngineClockSnapshot {
            state: self.state,
            tick_rate: self.tick_rate,
            tick_count: self.tick_count,
            elapsed_game_time: self.elapsed_game_time,
            paused: self.paused,
            game_speed: self.game_speed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::item::{Equipment, EquipmentSet};
    use crate::world::generator::WorldGenerator;

    #[test]
    fn clock_snapshot_reports_default_engine_clock() {
        let engine = GameEngine::new();

        assert_eq!(
            engine.clock_snapshot(),
            EngineClockSnapshot {
                state: EngineState::Stopped,
                tick_rate: DEFAULT_TICK_RATE,
                tick_count: 0,
                elapsed_game_time: Duration::ZERO,
                paused: false,
                game_speed: 1,
            }
        );
    }

    #[test]
    fn clock_snapshot_reports_custom_tick_rate() {
        let engine = GameEngine::with_tick_rate(20);

        assert_eq!(engine.clock_snapshot().tick_rate, 20);
        assert_eq!(engine.tick_rate(), 20);
    }

    #[test]
    fn tick_advances_clock_snapshot_count_and_elapsed_time() {
        let mut engine = GameEngine::with_tick_rate(20);

        engine.tick();

        let snapshot = engine.clock_snapshot();
        assert_eq!(snapshot.tick_count, 1);
        assert_eq!(snapshot.elapsed_game_time, Duration::from_secs_f64(0.05));
    }

    #[test]
    fn shutdown_updates_clock_snapshot_state() {
        let mut engine = GameEngine::new();

        engine.shutdown();

        assert_eq!(engine.clock_snapshot().state, EngineState::ShuttingDown);
    }

    fn engine_with_l7_campaign() -> GameEngine {
        let mut engine = GameEngine::new();
        WorldGenerator::new(20_260_621).generate(&mut engine.world);
        let town_pos = engine
            .world
            .town
            .as_ref()
            .map(|town| (town.x, town.y))
            .unwrap_or((40, 20));
        let mut equipment = EquipmentSet::default();
        equipment.equip(Equipment::rusty_sword());
        equipment.equip(Equipment::leather_armor());
        engine.entities.spawn(Entity {
            id: 0,
            name: "L7 Manual Squad".into(),
            kind: EntityKind::SquadMember,
            attrs: Attributes::squad_default(),
            alive: true,
            pos: town_pos,
            equipment,
        });
        engine.cursor_x = town_pos.0;
        engine.cursor_y = town_pos.1;
        engine.initialize_campaign_session();
        engine
    }

    #[test]
    fn campaign_key_bound_methods_change_campaign_state() {
        let mut engine = engine_with_l7_campaign();
        let initial_selection = engine.campaign.objective_board.selected_index;
        let initial_gold = engine.squad_gold;

        engine.campaign_select_next_objective();
        engine.campaign_prepare_supplies();
        engine.campaign_build_or_use_outpost();
        engine.campaign_advance_expedition();

        assert_ne!(
            engine.campaign.objective_board.selected_index,
            initial_selection
        );
        assert!(engine.squad_gold < initial_gold || !engine.campaign.history.is_empty());
        assert!(engine.campaign.base.field_outpost.is_some());
        assert_eq!(engine.campaign.history.len(), 1);
        assert!(engine
            .event_queue
            .recent(20)
            .any(|event| matches!(event, Event::Message(message) if message.contains("L7"))));
    }
}
