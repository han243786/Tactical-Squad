use std::fs;
use std::path::Path;

use mygame1::ai;
use mygame1::combat;
use mygame1::entity::item::{Equipment, EquipmentSet, Quality};
use mygame1::entity::stats::{Attributes, EntityKind};
use mygame1::entity::{Entity, EntityRegistry};
use mygame1::render;
use mygame1::save;
use mygame1::ui::{Event, EventQueue};
use mygame1::world::generator::WorldGenerator;
use mygame1::world::{FogOfWar, WorldState};

type Pos = (usize, usize);

const INPUT_SEED: u64 = 20_260_621;
const TICK_COUNT: u64 = 1;
const GAME_TIME: f64 = 1.0 / 60.0;
const GOLD: u32 = 10;
const SAVE_PATH: &str = "target/l5_smoke/l5_smoke_save.txt";

fn main() {
    if let Err(error) = run() {
        eprintln!("L5_SMOKE_FAIL");
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut world = WorldState::default();
    WorldGenerator::new(INPUT_SEED).generate(&mut world);
    require(world.generated, "world generation did not complete")?;
    require(
        !world.passable_tiles().is_empty(),
        "world has no passable tiles",
    )?;

    let (squad_start, squad_after_move, target_pos) =
        choose_l5_positions(&world).ok_or("could not find an L5 path corridor")?;

    let mut registry = EntityRegistry::default();
    let squad_id = registry.spawn(l5_squad(squad_start));
    let target_id = registry.spawn(l5_target(target_pos));

    let mut events = EventQueue::new();
    events.push(Event::Message(format!(
        "L5 world generated from fixed input seed {INPUT_SEED}"
    )));
    events.push(Event::Message(format!(
        "L5 squad spawned at {},{} and target at {},{}",
        squad_start.0, squad_start.1, target_pos.0, target_pos.1
    )));

    let next_step = ai::find_path_step(&world, squad_start, squad_after_move)
        .ok_or("pathfinder could not produce the fixed L5 step")?;
    require(
        next_step == squad_after_move,
        "pathfinder did not choose the expected one-step approach",
    )?;

    let from = registry
        .move_entity(squad_id, next_step)
        .map_err(|error| format!("squad movement failed: {error:?}"))?;
    events.push(Event::EntityMove {
        entity_id: squad_id,
        from,
        to: next_step,
    });
    require(
        is_adjacent(next_step, target_pos),
        "squad did not move into contact range",
    )?;

    events.push(Event::Message("L5 target contacted; attack queued".into()));
    events.push(Event::Attack {
        attacker_id: squad_id,
        defender_id: target_id,
    });
    combat::process(&mut registry, &mut events, TICK_COUNT);
    mygame1::entity::update(&mut registry, 0.0, &mut events);

    let damage_seen = event_seen(&events, |event| matches!(event, Event::DamageDealt { .. }));
    let death_seen = event_seen(
        &events,
        |event| matches!(event, Event::EntityDied { id, .. } if *id == target_id),
    );
    let kill_seen = event_seen(&events, |event| {
        matches!(event, Event::MonsterKilled { .. })
    });
    let target_dead = registry
        .get(target_id)
        .map(|target| !target.alive && target.attrs.hp == 0)
        .unwrap_or(false);
    require(damage_seen, "combat produced no damage event")?;
    require(death_seen, "combat produced no target death event")?;
    require(kill_seen, "combat produced no monster kill event")?;
    require(target_dead, "target entity was not resolved as dead")?;

    let squad_vision = registry
        .get(squad_id)
        .map(|squad| squad.attrs.vision_range)
        .ok_or("squad entity disappeared before visibility update")?;
    let mut fog = FogOfWar::new(world.width, world.height);
    fog.update_visibility(&[(next_step.0, next_step.1, squad_vision)]);

    let snapshot =
        render::render_map_snapshot(&world, &registry, &fog, Some(next_step), Some(target_pos));
    let non_blank_cells = snapshot
        .iter()
        .flat_map(|line| line.chars())
        .filter(|cell| !cell.is_whitespace())
        .count();
    require(!snapshot.is_empty(), "render snapshot is empty")?;
    require(non_blank_cells > 0, "render snapshot is blank")?;
    require(
        snapshot.iter().any(|line| line.contains('#')),
        "render snapshot is missing the squad cursor marker",
    )?;
    require(
        snapshot.iter().any(|line| line.contains('X')),
        "render snapshot is missing the target marker",
    )?;

    let save_path = Path::new(SAVE_PATH);
    if let Some(parent) = save_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("could not create smoke save directory: {error}"))?;
    }

    let lairs_cleared: Vec<(usize, bool)> = world
        .lairs
        .iter()
        .map(|lair| (lair.id, lair.cleared))
        .collect();
    let entities_raw: Vec<String> = registry.all().iter().map(entity_save_line).collect();
    save::save_state(
        save_path,
        world.seed,
        world.depth,
        TICK_COUNT,
        GAME_TIME,
        GOLD,
        fog.explored_grid(),
        &lairs_cleared,
        &entities_raw,
        &[],
    )
    .map_err(|error| format!("save write failed: {error}"))?;

    let save_lines =
        save::load_state(save_path).map_err(|error| format!("save load failed: {error}"))?;
    let header = save::parse_save_header(&save_lines)
        .map_err(|error| format!("save header failed: {error}"))?;
    require(header.world_seed == world.seed, "save header seed mismatch")?;
    require(header.depth == world.depth, "save header depth mismatch")?;
    require(header.tick_count == TICK_COUNT, "save header tick mismatch")?;
    require(header.gold == GOLD, "save header gold mismatch")?;

    print_evidence(
        &world,
        squad_start,
        next_step,
        target_pos,
        damage_seen,
        death_seen,
        kill_seen,
        target_dead,
        &snapshot,
        non_blank_cells,
        &events,
        save_path,
        &header,
    );

    Ok(())
}

fn l5_squad(pos: Pos) -> Entity {
    let mut attrs = Attributes::squad_default();
    attrs.attack = 200;
    attrs.defense = 25;
    attrs.vision_range = 8;

    let mut equipment = EquipmentSet::default();
    equipment.equip(Equipment::steel_sword(Quality::Rare));
    equipment.equip(Equipment::leather_armor());

    Entity {
        id: 0,
        name: "L5 Squad".into(),
        kind: EntityKind::SquadMember,
        attrs,
        alive: true,
        pos,
        equipment,
    }
}

fn l5_target(pos: Pos) -> Entity {
    let mut attrs = Attributes::monster(1, 1, -100, 1);
    attrs.lvl = 1;

    Entity {
        id: 0,
        name: "L5 Target".into(),
        kind: EntityKind::Monster,
        attrs,
        alive: true,
        pos,
        equipment: EquipmentSet::default(),
    }
}

fn choose_l5_positions(world: &WorldState) -> Option<(Pos, Pos, Pos)> {
    let origin = world
        .town
        .as_ref()
        .map(|town| (town.x, town.y))
        .unwrap_or((world.width / 2, world.height / 2));

    let mut passable = world.passable_tiles();
    passable.sort_by_key(|&pos| (distance_sq(pos, origin), pos.1, pos.0));

    let dirs: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for mid in passable {
        for start_dir in dirs {
            let Some(start) = offset(mid, start_dir, world) else {
                continue;
            };
            if !world.is_passable(start.0, start.1) {
                continue;
            }

            for target_dir in dirs {
                let Some(target) = offset(mid, target_dir, world) else {
                    continue;
                };
                if target != start && world.is_passable(target.0, target.1) {
                    return Some((start, mid, target));
                }
            }
        }
    }

    None
}

fn offset((x, y): Pos, (dx, dy): (isize, isize), world: &WorldState) -> Option<Pos> {
    let nx = x.checked_add_signed(dx)?;
    let ny = y.checked_add_signed(dy)?;
    (nx < world.width && ny < world.height).then_some((nx, ny))
}

fn distance_sq(a: Pos, b: Pos) -> usize {
    let dx = a.0.abs_diff(b.0);
    let dy = a.1.abs_diff(b.1);
    dx * dx + dy * dy
}

fn is_adjacent(a: Pos, b: Pos) -> bool {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1) == 1
}

fn event_seen<F>(events: &EventQueue, predicate: F) -> bool
where
    F: Fn(&Event) -> bool,
{
    events.recent(events.len()).any(predicate)
}

fn entity_save_line(entity: &Entity) -> String {
    let kind = match entity.kind {
        EntityKind::SquadMember => "squad",
        EntityKind::Monster => "monster",
        EntityKind::Npc => "npc",
    };
    format!(
        "{}|{}|hp:{}|max:{}|atk:{}|def:{}|speed:{}|lvl:{}|pos:{},{}|alive:{}",
        entity.name.replace('|', "/"),
        kind,
        entity.attrs.hp,
        entity.attrs.max_hp,
        entity.attrs.attack,
        entity.attrs.defense,
        entity.attrs.speed,
        entity.attrs.lvl,
        entity.pos.0,
        entity.pos.1,
        entity.alive
    )
}

fn print_evidence(
    world: &WorldState,
    squad_start: Pos,
    squad_after_move: Pos,
    target_pos: Pos,
    damage_seen: bool,
    death_seen: bool,
    kill_seen: bool,
    target_dead: bool,
    snapshot: &[String],
    non_blank_cells: usize,
    events: &EventQueue,
    save_path: &Path,
    header: &save::SaveHeader,
) {
    let mut event_labels: Vec<&'static str> =
        events.recent(events.len()).map(event_label).collect();
    event_labels.reverse();

    println!("L5_SMOKE_OK");
    println!("input_seed={INPUT_SEED}");
    println!("world_seed={}", world.seed);
    println!(
        "world={}x{} depth={}",
        world.width, world.height, world.depth
    );
    println!("tick_count={TICK_COUNT}");
    println!(
        "path=start({},{}) -> moved({},{}) -> target({},{})",
        squad_start.0,
        squad_start.1,
        squad_after_move.0,
        squad_after_move.1,
        target_pos.0,
        target_pos.1
    );
    println!(
        "combat=damage:{damage_seen} death:{death_seen} monster_killed:{kill_seen} target_dead:{target_dead}"
    );
    println!(
        "snapshot=lines:{} non_blank:{}",
        snapshot.len(),
        non_blank_cells
    );
    println!("snapshot_preview:");
    for line in snapshot_window(snapshot, squad_after_move, target_pos, 4) {
        println!("{line}");
    }
    println!("events={}", event_labels.join(","));
    println!("save={}", save_path.display());
    println!(
        "save_header=seed:{} depth:{} tick:{} gold:{} game_time:{:.3}",
        header.world_seed, header.depth, header.tick_count, header.gold, header.game_time
    );
}

fn event_label(event: &Event) -> &'static str {
    match event {
        Event::EntityMove { .. } => "entity_move",
        Event::Attack { .. } => "attack",
        Event::DamageDealt { .. } => "damage",
        Event::EntityDied { .. } => "entity_died",
        Event::MonsterKilled { .. } => "monster_killed",
        Event::SquadLevelUp { .. } => "squad_level_up",
        Event::Message(_) => "message",
    }
}

fn snapshot_window(snapshot: &[String], a: Pos, b: Pos, radius: usize) -> Vec<String> {
    if snapshot.is_empty() {
        return Vec::new();
    }

    let center_x = (a.0 + b.0) / 2;
    let center_y = (a.1 + b.1) / 2;
    let y_min = center_y.saturating_sub(radius);
    let y_max = (center_y + radius).min(snapshot.len().saturating_sub(1));

    let mut lines = Vec::new();
    for y in y_min..=y_max {
        let width = snapshot[y].chars().count();
        let x_min = center_x.saturating_sub(radius);
        let x_max = (center_x + radius).min(width.saturating_sub(1));
        let cropped: String = snapshot[y]
            .chars()
            .skip(x_min)
            .take(x_max.saturating_sub(x_min) + 1)
            .collect();
        lines.push(cropped);
    }
    lines
}

fn require(condition: bool, message: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.to_string())
    }
}
