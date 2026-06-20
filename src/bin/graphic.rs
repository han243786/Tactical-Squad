//! mygame1 图形版 — Phase 2 像素渲染。
//! 渲染层纯数据→像素，零游戏逻辑。

use minifb::{Key, MouseButton, Window, WindowOptions};
use mygame1::core::engine::GameEngine;
use mygame1::entity::stats::{Attributes, EntityKind};
use mygame1::entity::{item, Entity};
use mygame1::render::font;
use mygame1::world::generator::WorldGenerator;
use mygame1::world::terrain::Biome;
use mygame1::world::{FogOfWar, WORLD_HEIGHT, WORLD_WIDTH};
use std::time::Instant;

const TS: i32 = 16;
const PW: i32 = 230;
const MW: i32 = WORLD_WIDTH as i32 * TS;
const MH: i32 = WORLD_HEIGHT as i32 * TS;
const WW: usize = (MW + PW) as usize;
const WH: usize = MH as usize;
const STATUS_H: i32 = 14;

fn biome_c(b: Biome) -> u32 {
    match b {
        Biome::Ocean => 0x1a5276,
        Biome::Beach => 0xd4ac0d,
        Biome::Plain => 0x27ae60,
        Biome::Forest => 0x1e8449,
        Biome::Mountain => 0x717d7e,
        Biome::Desert => 0xc2a040,
        Biome::Swamp => 0x5d6d3a,
        Biome::Tundra => 0xbdc3c7,
    }
}
fn ent_c(k: EntityKind) -> u32 {
    match k {
        EntityKind::SquadMember => 0x2980b9,
        EntityKind::Monster => 0xc0392b,
        EntityKind::Npc => 0x8e44ad,
    }
}
fn dim(c: u32, f: u32) -> u32 {
    ((((c >> 16) & 0xFF) * f / 256) << 16)
        | ((((c >> 8) & 0xFF) * f / 256) << 8)
        | ((c & 0xFF) * f / 256)
}

struct Cam {
    x: f32,
    y: f32,
    tx: f32,
    ty: f32,
}
impl Cam {
    fn new() -> Self {
        Self {
            x: MW as f32 / 2.,
            y: MH as f32 / 2.,
            tx: MW as f32 / 2.,
            ty: MH as f32 / 2.,
        }
    }
    fn follow(&mut self, wx: f32, wy: f32) {
        self.tx = wx * TS as f32 + TS as f32 / 2. - MW as f32 / 2.;
        self.ty = wy * TS as f32 + TS as f32 / 2. - MH as f32 / 2.;
    }
    fn update(&mut self, dt: f32) {
        let s = 8. * dt;
        self.x += (self.tx - self.x) * s.min(1.);
        self.y += (self.ty - self.y) * s.min(1.);
        self.x = self
            .x
            .clamp(0., (WORLD_WIDTH * TS as usize) as f32 - MW as f32);
        self.y = self
            .y
            .clamp(0., (WORLD_HEIGHT * TS as usize) as f32 - MH as f32);
    }
    fn to_tile(&self, sx: f32, sy: f32) -> (usize, usize) {
        (
            ((sx + self.x) / TS as f32).floor() as usize,
            ((sy + self.y) / TS as f32).floor() as usize,
        )
    }
}

fn rect(buf: &mut [u32], px: i32, py: i32, w: i32, h: i32, c: u32) {
    let ww = WW as i32;
    let wh = WH as i32;
    for dy in 0.max(-py)..h.min(wh - py) {
        for dx in 0.max(-px)..w.min(ww - px) {
            let i = ((py + dy) as usize) * WW + ((px + dx) as usize);
            if i < buf.len() {
                buf[i] = c;
            }
        }
    }
}

fn tile(buf: &mut [u32], cam: &Cam, tx: usize, ty: usize, c: u32) {
    rect(
        buf,
        tx as i32 * TS - cam.x as i32,
        ty as i32 * TS - cam.y as i32,
        TS,
        TS,
        c,
    );
}
fn dot(buf: &mut [u32], cam: &Cam, tx: usize, ty: usize, c: u32, s: i32) {
    let cx = (tx * TS as usize + TS as usize / 2) as i32 - cam.x as i32;
    let cy = (ty * TS as usize + TS as usize / 2) as i32 - cam.y as i32;
    rect(buf, cx - s / 2, cy - s / 2, s, s, c);
}
fn border(buf: &mut [u32], cam: &Cam, tx: usize, ty: usize, c: u32) {
    let px = tx as i32 * TS - cam.x as i32;
    let py = ty as i32 * TS - cam.y as i32;
    rect(buf, px, py, TS, 1, c);
    rect(buf, px, py + TS - 1, TS, 1, c);
    rect(buf, px, py, 1, TS, c);
    rect(buf, px + TS - 1, py, 1, TS, c);
}

fn main() {
    let mut buf = vec![0u32; WW * WH];
    let mut win = Window::new(
        "mygame1",
        WW,
        WH,
        WindowOptions {
            resize: true,
            ..Default::default()
        },
    )
    .unwrap();

    let mut engine = GameEngine::new();
    let mut wg = WorldGenerator::new(12345);
    wg.generate(&mut engine.world);

    for &n in &["剑士·亚瑟", "游侠·莉娜", "牧师·加鲁"] {
        let mut eq = item::EquipmentSet::default();
        eq.equip(item::Equipment::rusty_sword());
        eq.equip(item::Equipment::leather_armor());
        engine.entities.spawn(Entity {
            id: 0,
            name: n.into(),
            kind: EntityKind::SquadMember,
            attrs: Attributes::squad_default(),
            alive: true,
            pos: (WORLD_WIDTH / 2, WORLD_HEIGHT / 2),
            equipment: eq,
        });
    }
    let lairs = engine.world.lairs.clone();
    for l in &lairs {
        engine.entities.spawn(Entity {
            id: 0,
            name: format!("哥布林·{}", ('A' as u8 + l.id as u8) as char),
            kind: EntityKind::Monster,
            attrs: Attributes::monster(30 + l.id as i32 * 5, 8, 3, 3),
            alive: true,
            pos: (l.x, l.y),
            equipment: item::EquipmentSet::default(),
        });
    }

    let mut fog = FogOfWar::new(WORLD_WIDTH, WORLD_HEIGHT);
    let mut cam = Cam::new();
    let mut lt = Instant::now();
    let mut acc = 0f32;
    let ti = 1. / 60.;
    let mut paused = false;
    let mut speed = 1u32;
    let mut fpst = Instant::now();
    let mut fpsc = 0u32;
    let mut fps = 0u32;
    let mut title = true;

    while win.is_open() && !win.is_key_down(Key::Escape) {
        let now = Instant::now();
        let dt = (now - lt).as_secs_f32().min(0.1);
        lt = now;
        fpsc += 1;
        if now - fpst > std::time::Duration::from_secs(1) {
            fps = fpsc;
            fpsc = 0;
            fpst = now;
        }

        // 输入
        if win.is_key_pressed(Key::Space, minifb::KeyRepeat::No) {
            paused = !paused;
        }
        if win.is_key_pressed(Key::Key1, minifb::KeyRepeat::No) {
            speed = 1;
        }
        if win.is_key_pressed(Key::Key2, minifb::KeyRepeat::No) {
            speed = 2;
        }
        if win.is_key_pressed(Key::Key3, minifb::KeyRepeat::No) {
            speed = 4;
        }
        if win.is_key_pressed(Key::Key4, minifb::KeyRepeat::No) {
            speed = 8;
        }
        if win.is_key_pressed(Key::Enter, minifb::KeyRepeat::No) && title {
            title = false;
        }

        if win.get_mouse_down(MouseButton::Left) {
            if let Some((mx, my)) = win.get_mouse_pos(minifb::MouseMode::Clamp) {
                if mx < MW as f32 {
                    let (tx, ty) = cam.to_tile(mx, my);
                    if tx < WORLD_WIDTH && ty < WORLD_HEIGHT && engine.world.is_passable(tx, ty) {
                        engine.squad_destination = Some((tx, ty));
                    }
                }
            }
        }
        // 右键: 战斗指令
        if win.get_mouse_down(MouseButton::Right) {
            if let Some((mx, my)) = win.get_mouse_pos(minifb::MouseMode::Clamp) {
                if mx < MW as f32 {
                    let (tx, ty) = cam.to_tile(mx, my);
                    // 查找该位置的实体
                    let target = engine
                        .entities
                        .at_pos(tx, ty)
                        .next()
                        .map(|e| (e.id, e.kind));
                    if let Some((tid, tkind)) = target {
                        let nearest_squad = engine
                            .entities
                            .alive()
                            .filter(|e| e.kind == EntityKind::SquadMember)
                            .min_by_key(|e| {
                                let dx = e.pos.0 as isize - tx as isize;
                                let dy = e.pos.1 as isize - ty as isize;
                                (dx * dx + dy * dy) as u64
                            });
                        if let Some(sq) = nearest_squad {
                            if tkind == EntityKind::Monster {
                                engine.command_queue.push(
                                    mygame1::combat::command::PlayerCommand::AttackTarget {
                                        attacker_id: sq.id,
                                        target_id: tid,
                                    },
                                );
                            } else if tkind == EntityKind::SquadMember && tid != sq.id {
                                engine.command_queue.push(
                                    mygame1::combat::command::PlayerCommand::HealTarget {
                                        medic_id: sq.id,
                                        wounded_id: tid,
                                    },
                                );
                            }
                        }
                    }
                }
            }
        }

        // Tick
        if !paused && !title {
            acc += dt * speed as f32;
            while acc >= ti {
                engine.tick();
                acc -= ti;
            }
        }

        // 迷雾
        let obs: Vec<_> = engine
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .map(|e| (e.pos.0, e.pos.1, e.attrs.vision_range))
            .collect();
        fog.update_visibility(&obs);

        // 相机
        let sq: Vec<_> = engine
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
            .collect();
        if !sq.is_empty() {
            cam.follow(
                sq.iter().map(|e| e.pos.0 as f32).sum::<f32>() / sq.len() as f32,
                sq.iter().map(|e| e.pos.1 as f32).sum::<f32>() / sq.len() as f32,
            );
        }
        cam.update(dt);

        // ── 渲染 ──
        buf.fill(0x000000);

        if title {
            font::draw_text(
                &mut buf,
                WW,
                "mygame1",
                MW as i32 / 2 - 40,
                MH / 2 - 30,
                0xFFFFFF,
            );
            font::draw_text(
                &mut buf,
                WW,
                "Squad Management Roguelike",
                MW as i32 / 2 - 85,
                MH / 2 - 15,
                0xAAAAAA,
            );
            font::draw_text(
                &mut buf,
                WW,
                "Press ENTER to start",
                MW as i32 / 2 - 70,
                MH / 2 + 15,
                0x888888,
            );
            if mygame1::save::save_exists(mygame1::save::default_save_path()) {
                font::draw_text(
                    &mut buf,
                    WW,
                    "Press F9 to continue",
                    MW as i32 / 2 - 75,
                    MH / 2 + 30,
                    0x666666,
                );
            }
            win.update_with_buffer(&buf, WW, WH).unwrap();
            continue;
        }

        // 地图
        for y in 0..WORLD_HEIGHT {
            for x in 0..WORLD_WIDTH {
                if fog.is_visible(x, y) {
                    tile(
                        &mut buf,
                        &cam,
                        x,
                        y,
                        biome_c(engine.world.tiles[y][x].biome),
                    );
                } else if fog.is_explored(x, y) {
                    tile(
                        &mut buf,
                        &cam,
                        x,
                        y,
                        dim(biome_c(engine.world.tiles[y][x].biome), 80),
                    );
                }
            }
        }

        // 据点
        for l in &engine.world.lairs {
            if fog.is_explored(l.x, l.y) && !l.cleared {
                dot(
                    &mut buf,
                    &cam,
                    l.x,
                    l.y,
                    if fog.is_visible(l.x, l.y) {
                        0xffaa00
                    } else {
                        0x442200
                    },
                    8,
                );
            }
        }

        // 资源
        for r in &engine.world.resources {
            if fog.is_visible(r.x, r.y) {
                dot(
                    &mut buf,
                    &cam,
                    r.x,
                    r.y,
                    match r.resource_type {
                        mygame1::world::terrain::ResourceType::Gold => 0xffd700,
                        mygame1::world::terrain::ResourceType::Crystal => 0x00ffff,
                        _ => 0x88ff88,
                    },
                    4,
                );
            }
        }

        // 目的地
        if let Some((dx, dy)) = engine.squad_destination {
            border(&mut buf, &cam, dx, dy, 0xffff00);
        }

        // 实体
        for e in engine.entities.alive() {
            let (ex, ey) = e.pos;
            if !fog.is_visible(ex, ey) {
                continue;
            }
            let c = ent_c(e.kind);
            let hp = e.attrs.hp as f32 / e.total_max_hp() as f32;
            dot(&mut buf, &cam, ex, ey, c, TS - 2);
            // 血条
            rect(
                &mut buf,
                ex as i32 * TS + 2 - cam.x as i32,
                ey as i32 * TS + 1 - cam.y as i32,
                ((TS - 4) as f32 * hp) as i32,
                2,
                if hp > 0.5 {
                    0x00ff00
                } else if hp > 0.25 {
                    0xffff00
                } else {
                    0xff0000
                },
            );
        }

        // ── UI 面板 ──
        rect(&mut buf, MW, 0, PW, WH as i32, 0x16213e);
        let mut py = 10i32;
        font::draw_text(&mut buf, WW, "=== SQUAD ===", MW + 5, py, 0xFFDD57);
        py += 12;
        for m in engine
            .entities
            .alive()
            .filter(|e| e.kind == EntityKind::SquadMember)
        {
            let hp = m.attrs.hp as f32 / m.total_max_hp() as f32;
            font::draw_text(
                &mut buf,
                WW,
                &format!("{} Lv.{}", m.name, m.attrs.lvl),
                MW + 5,
                py,
                0xFFFFFF,
            );
            py += 10;
            rect(&mut buf, MW + 5, py, 100, 6, 0x333333);
            rect(
                &mut buf,
                MW + 5,
                py,
                (100. * hp) as i32,
                6,
                if hp > 0.5 {
                    0x00ff00
                } else if hp > 0.25 {
                    0xffff00
                } else {
                    0xff0000
                },
            );
            font::draw_text(
                &mut buf,
                WW,
                &format!("{}/{}", m.attrs.hp, m.total_max_hp()),
                MW + 110,
                py - 1,
                0x999999,
            );
            py += 8;
            font::draw_text(
                &mut buf,
                WW,
                &format!("ATK:{} DEF:{}", m.total_attack(), m.total_defense()),
                MW + 5,
                py,
                0x888888,
            );
            py += 10;
            font::draw_text(
                &mut buf,
                WW,
                &format!("XP:{}/{}", m.attrs.xp, m.attrs.xp_to_next),
                MW + 5,
                py,
                0x888888,
            );
            py += 10;
            let eqs: Vec<_> = m
                .equipment
                .items()
                .iter()
                .map(|e| e.name.as_str())
                .collect();
            if !eqs.is_empty() {
                font::draw_text(
                    &mut buf,
                    WW,
                    &format!("[{}]", eqs.join(",")),
                    MW + 5,
                    py,
                    0x777777,
                );
                py += 10;
            }
            py += 4;
        }
        py += 6;
        font::draw_text(&mut buf, WW, "=== LOG ===", MW + 5, py, 0xFFDD57);
        py += 12;
        for ev in engine.event_queue.recent(5) {
            font::draw_text(&mut buf, WW, &format!("{}", ev), MW + 5, py, 0x888888);
            py += 9;
        }

        // 状态栏
        rect(&mut buf, 0, MH - STATUS_H, MW + PW, STATUS_H, 0x0a0a1a);
        let spd = if paused {
            "PAUSED"
        } else {
            match speed {
                1 => "1x",
                2 => "2x",
                4 => "4x",
                8 => "8x",
                _ => "",
            }
        };
        let npc_count = engine
            .world
            .town
            .as_ref()
            .map(|t| t.npcs.len())
            .unwrap_or(0);
        let st = format!("{} | Depth:{} | Gold:{} | Inv:{} | Kills:{} | Lairs:{}/{} | Squad:{} | Town NPCs:{} | FPS:{}",
            spd, engine.world.depth, engine.squad_gold, engine.inventory.len(),
            engine.monsters_killed,
            engine.world.lairs.iter().filter(|l|l.cleared).count(), engine.world.lairs.len(),
            engine.entities.alive().filter(|e|e.kind==EntityKind::SquadMember).count(), npc_count, fps);
        font::draw_text(&mut buf, WW, &st, 5, MH - STATUS_H + 2, 0xCCCCCC);

        win.update_with_buffer(&buf, WW, WH).unwrap();
    }
}
