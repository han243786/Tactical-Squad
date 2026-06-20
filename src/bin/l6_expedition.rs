use std::collections::HashSet;
use std::fs;
use std::path::Path;

use mygame1::ai;
use mygame1::combat;
use mygame1::entity::item::{Equipment, EquipmentSet, Quality};
use mygame1::entity::stats::{Attributes, EntityKind};
use mygame1::entity::{Entity, EntityRegistry};
use mygame1::interaction::{town_menu, trade};
use mygame1::render;
use mygame1::save;
use mygame1::ui::{Event, EventQueue};
use mygame1::world::generator::WorldGenerator;
use mygame1::world::{FogOfWar, WorldState};

type Pos = (usize, usize);

const INPUT_SEED: u64 = 20_260_621;
const STARTING_GOLD: u32 = 140;
const BOUNTY_GOLD: u32 = 35;
const SAVE_PATH: &str = "target/l6_expedition/l6_expedition_save.txt";
const REPORT_PATH: &str = "target/l6_expedition/l6_expedition_report.txt";

fn main() {
    if let Err(error) = run() {
        eprintln!("L6_EXPEDITION_FAIL");
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut world = WorldState::default();
    WorldGenerator::new(INPUT_SEED).generate(&mut world);
    require(world.generated, "world generation did not complete")?;

    let town_pos = world
        .town
        .as_ref()
        .map(|town| (town.x, town.y))
        .ok_or("generated world has no town")?;

    let board = build_objective_board(&world, town_pos)?;
    require(
        board.len() >= 3,
        "objective board must include at least three objective prototypes",
    )?;
    let plan = board
        .iter()
        .find_map(|objective| build_plan_for_objective(&world, town_pos, objective.clone()))
        .ok_or("could not build a reachable expedition plan")?;
    require(
        plan.route.len() >= 3,
        "expedition route must have at least three movement steps",
    )?;

    let mut registry = EntityRegistry::default();
    let squad_id = registry.spawn(expedition_squad(town_pos));

    let mut events = EventQueue::new();
    let mut stages = vec![ExpeditionStage::Prepare];
    events.push(Event::Message(format!(
        "L6 expedition plan selected: {} at {},{}",
        plan.objective.kind.as_str(),
        plan.objective.target.0,
        plan.objective.target.1
    )));

    let prep = prepare_squad(&mut registry, squad_id)?;
    let mut gold = STARTING_GOLD
        .checked_sub(prep.invested_gold)
        .ok_or("preparation cost exceeded starting gold")?;
    events.push(Event::Message(format!(
        "Preparation: bought {} for {} gold; supplies {}",
        prep.equipment_name, prep.invested_gold, prep.supplies
    )));

    stages.push(ExpeditionStage::Depart);
    events.push(Event::Message(format!(
        "Departed town at {},{} with route risk {}",
        town_pos.0, town_pos.1, plan.risk_score
    )));

    stages.push(ExpeditionStage::Approach);
    let route_steps = walk_route(&mut registry, squad_id, &plan.route, &mut events)?;
    let approach_pos = registry
        .get(squad_id)
        .map(|entity| entity.pos)
        .ok_or("squad disappeared after approach")?;
    require(
        is_adjacent(approach_pos, plan.encounter_pos),
        "approach did not end next to encounter position",
    )?;

    stages.push(ExpeditionStage::Encounter);
    let target_id = registry.spawn(expedition_target(plan.encounter_pos));
    events.push(Event::Message(format!(
        "Encounter at {},{} near objective {}",
        plan.encounter_pos.0, plan.encounter_pos.1, plan.objective.id
    )));
    events.push(Event::Attack {
        attacker_id: squad_id,
        defender_id: target_id,
    });
    combat::process(&mut registry, &mut events, route_steps as u64 + 1);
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
    require(target_dead, "target was not resolved as dead")?;

    stages.push(ExpeditionStage::Resolve);
    apply_objective_success(&mut world, &plan);
    let lair_cleared = plan
        .objective
        .lair_id
        .map(|id| world.lairs.iter().any(|lair| lair.id == id && lair.cleared))
        .unwrap_or(true);
    require(lair_cleared, "objective state was not marked complete")?;

    let hp_before_fatigue = registry
        .get(squad_id)
        .map(|entity| entity.attrs.hp)
        .ok_or("squad disappeared before fatigue")?;
    if let Some(squad) = registry.get_mut(squad_id) {
        squad.attrs.hp = (squad.attrs.hp - 9).max(1);
    }
    let hp_after_fatigue = registry
        .get(squad_id)
        .map(|entity| entity.attrs.hp)
        .ok_or("squad disappeared after fatigue")?;
    events.push(Event::Message(format!(
        "Route fatigue: hp {} -> {}",
        hp_before_fatigue, hp_after_fatigue
    )));

    let recovered_item = Equipment::ring_of_power(Quality::Common);
    let recovered_item_name = recovered_item.name.clone();
    gold += BOUNTY_GOLD;
    events.push(Event::Message(format!(
        "Objective reward: +{} gold and recovered {}",
        BOUNTY_GOLD, recovered_item_name
    )));

    let squad_vision = registry
        .get(squad_id)
        .map(|squad| squad.attrs.vision_range)
        .ok_or("squad disappeared before visibility update")?;
    let mut fog = FogOfWar::new(world.width, world.height);
    fog.update_visibility(&[(approach_pos.0, approach_pos.1, squad_vision)]);
    let snapshot = render::render_map_snapshot(
        &world,
        &registry,
        &fog,
        Some(approach_pos),
        Some(plan.objective.target),
    );
    let non_blank_cells = snapshot
        .iter()
        .flat_map(|line| line.chars())
        .filter(|cell| !cell.is_whitespace())
        .count();
    require(!snapshot.is_empty(), "render snapshot is empty")?;
    require(non_blank_cells > 0, "render snapshot is blank")?;
    require(
        snapshot.iter().any(|line| line.contains('#')),
        "render snapshot is missing squad marker",
    )?;
    require(
        snapshot.iter().any(|line| line.contains('X')),
        "render snapshot is missing objective marker",
    )?;

    stages.push(ExpeditionStage::Return);
    let from = registry
        .move_entity(squad_id, town_pos)
        .map_err(|error| format!("return to town failed: {error:?}"))?;
    events.push(Event::EntityMove {
        entity_id: squad_id,
        from,
        to: town_pos,
    });

    stages.push(ExpeditionStage::Aftermath);
    let sale_value = trade::sell_price(&recovered_item);
    gold += sale_value;
    events.push(Event::Message(format!(
        "Town sale: {} sold for {} gold",
        recovered_item_name, sale_value
    )));

    let doctor = world
        .town
        .as_ref()
        .and_then(|town| town.npcs.iter().find(|npc| npc.role == "doctor"))
        .ok_or("town has no doctor")?;
    let treatment_cost = town_menu::heal_cost(doctor, 2);
    gold = gold
        .checked_sub(treatment_cost)
        .ok_or("treatment cost exceeded expedition gold")?;
    let hp_before_heal = registry
        .get(squad_id)
        .map(|entity| entity.attrs.hp)
        .ok_or("squad disappeared before treatment")?;
    if let Some(squad) = registry.get_mut(squad_id) {
        squad.attrs.hp = squad.total_max_hp();
    }
    let hp_after_heal = registry
        .get(squad_id)
        .map(|entity| entity.attrs.hp)
        .ok_or("squad disappeared after treatment")?;
    events.push(Event::Message(format!(
        "Town treatment: hp {} -> {}, cost {}",
        hp_before_heal, hp_after_heal, treatment_cost
    )));

    let next_hook = next_expedition_hook(&board, &plan, gold, hp_after_heal);
    let outcome = ExpeditionOutcome {
        damage_seen,
        death_seen,
        kill_seen,
        target_dead,
        objective_completed: lair_cleared,
        gold_before: STARTING_GOLD,
        gold_after: gold,
        sale_value,
        treatment_cost,
        hp_before_fatigue,
        hp_after_fatigue,
        hp_before_heal,
        hp_after_heal,
        route_steps,
        snapshot_lines: snapshot.len(),
        snapshot_non_blank: non_blank_cells,
    };

    let report = ExpeditionReport {
        plan: plan.clone(),
        objective_board: board.clone(),
        preparation: prep,
        stages,
        outcome,
        next_hook,
        event_labels: event_labels(&events),
        snapshot_preview: snapshot_window(&snapshot, approach_pos, plan.objective.target, 4),
    };
    require(
        report.stage_count() >= 7,
        "report must contain the full expedition arc",
    )?;
    require(
        report.consequence_count() >= 2,
        "report must show at least two consequences",
    )?;
    require(
        report.town_aftermath_count() >= 2,
        "report must show two town aftermath surfaces",
    )?;

    let save_path = Path::new(SAVE_PATH);
    let report_path = Path::new(REPORT_PATH);
    ensure_parent_dir(save_path)?;
    ensure_parent_dir(report_path)?;

    let tick_count = route_steps as u64 + report.stage_count() as u64;
    let lairs_cleared: Vec<(usize, bool)> = world
        .lairs
        .iter()
        .map(|lair| (lair.id, lair.cleared))
        .collect();
    let entities_raw: Vec<String> = registry.all().iter().map(entity_save_line).collect();
    let inventory_raw = vec![format!("sold:{}|value:{}", recovered_item_name, sale_value)];
    save::save_state(
        save_path,
        world.seed,
        world.depth,
        tick_count,
        tick_count as f64 / 60.0,
        gold,
        fog.explored_grid(),
        &lairs_cleared,
        &entities_raw,
        &inventory_raw,
    )
    .map_err(|error| format!("save write failed: {error}"))?;
    let save_lines =
        save::load_state(save_path).map_err(|error| format!("save load failed: {error}"))?;
    let header = save::parse_save_header(&save_lines)
        .map_err(|error| format!("save header failed: {error}"))?;
    require(header.world_seed == world.seed, "save header seed mismatch")?;
    require(header.tick_count == tick_count, "save header tick mismatch")?;
    require(header.gold == gold, "save header gold mismatch")?;

    let report_text = report.to_text(&header, save_path, report_path);
    fs::write(report_path, &report_text)
        .map_err(|error| format!("report write failed: {error}"))?;
    let report_readback = fs::read_to_string(report_path)
        .map_err(|error| format!("report readback failed: {error}"))?;
    require(
        report_readback.contains("next_hook=") && report_readback.contains("selected_objective="),
        "report readback is missing carryover fields",
    )?;

    require(
        Path::new("tools/run-l6-expedition.ps1").exists(),
        "one-command L6 script is missing",
    )?;

    print_evidence(&report, &header, save_path, report_path);
    Ok(())
}

#[derive(Debug, Clone)]
struct ObjectivePrototype {
    id: String,
    kind: ObjectiveKind,
    target: Pos,
    lair_id: Option<usize>,
    risk_hint: u32,
    reward_hint: u32,
    success_condition: &'static str,
    failure_condition: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ObjectiveKind {
    ClearLair,
    ScoutResource,
    RecoverSupply,
}

impl ObjectiveKind {
    fn as_str(self) -> &'static str {
        match self {
            ObjectiveKind::ClearLair => "ClearLair",
            ObjectiveKind::ScoutResource => "ScoutResource",
            ObjectiveKind::RecoverSupply => "RecoverSupply",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExpeditionStage {
    Prepare,
    Depart,
    Approach,
    Encounter,
    Resolve,
    Return,
    Aftermath,
}

impl ExpeditionStage {
    fn as_str(self) -> &'static str {
        match self {
            ExpeditionStage::Prepare => "prepare",
            ExpeditionStage::Depart => "depart",
            ExpeditionStage::Approach => "approach",
            ExpeditionStage::Encounter => "encounter",
            ExpeditionStage::Resolve => "resolve",
            ExpeditionStage::Return => "return",
            ExpeditionStage::Aftermath => "aftermath",
        }
    }
}

#[derive(Debug, Clone)]
struct ExpeditionPlan {
    objective: ObjectivePrototype,
    route: Vec<Pos>,
    encounter_pos: Pos,
    risk_score: u32,
}

#[derive(Debug, Clone)]
struct Preparation {
    equipment_name: String,
    invested_gold: u32,
    supplies: u32,
}

#[derive(Debug, Clone)]
struct ExpeditionOutcome {
    damage_seen: bool,
    death_seen: bool,
    kill_seen: bool,
    target_dead: bool,
    objective_completed: bool,
    gold_before: u32,
    gold_after: u32,
    sale_value: u32,
    treatment_cost: u32,
    hp_before_fatigue: i32,
    hp_after_fatigue: i32,
    hp_before_heal: i32,
    hp_after_heal: i32,
    route_steps: usize,
    snapshot_lines: usize,
    snapshot_non_blank: usize,
}

#[derive(Debug, Clone)]
struct ExpeditionReport {
    plan: ExpeditionPlan,
    objective_board: Vec<ObjectivePrototype>,
    preparation: Preparation,
    stages: Vec<ExpeditionStage>,
    outcome: ExpeditionOutcome,
    next_hook: String,
    event_labels: Vec<&'static str>,
    snapshot_preview: Vec<String>,
}

impl ExpeditionReport {
    fn stage_count(&self) -> usize {
        self.stages.len()
    }

    fn consequence_count(&self) -> usize {
        [
            self.outcome.objective_completed,
            self.outcome.gold_after != self.outcome.gold_before,
            self.outcome.hp_after_fatigue != self.outcome.hp_before_fatigue,
            self.outcome.kill_seen,
        ]
        .into_iter()
        .filter(|changed| *changed)
        .count()
    }

    fn town_aftermath_count(&self) -> usize {
        [
            self.outcome.sale_value > 0,
            self.outcome.treatment_cost > 0
                && self.outcome.hp_after_heal > self.outcome.hp_before_heal,
        ]
        .into_iter()
        .filter(|changed| *changed)
        .count()
    }

    fn to_text(&self, header: &save::SaveHeader, save_path: &Path, report_path: &Path) -> String {
        let board = self
            .objective_board
            .iter()
            .map(|objective| objective.kind.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let stages = self
            .stages
            .iter()
            .map(|stage| stage.as_str())
            .collect::<Vec<_>>()
            .join(">");

        format!(
            concat!(
                "L6_EXPEDITION_REPORT\n",
                "objective_board={board}\n",
                "selected_objective={kind}:{id}@{x},{y}\n",
                "success_condition={success}\n",
                "failure_condition={failure}\n",
                "preparation=equipment:{equipment},gold:{prep_gold},supplies:{supplies}\n",
                "route=steps:{route_steps},risk:{risk},stages:{stages}\n",
                "combat=damage:{damage},death:{death},monster_killed:{kill},target_dead:{target_dead}\n",
                "consequences=objective:{objective_done},gold:{gold_before}->{gold_after},hp:{hp_before}->{hp_after}\n",
                "town_aftermath=sale:{sale},treatment:{treatment},heal:{heal_before}->{heal_after}\n",
                "snapshot=lines:{snapshot_lines},non_blank:{snapshot_non_blank}\n",
                "events={events}\n",
                "save={save}\n",
                "report={report}\n",
                "save_header=seed:{seed},depth:{depth},tick:{tick},gold:{header_gold},game_time:{time:.3}\n",
                "next_hook={next_hook}\n"
            ),
            board = board,
            kind = self.plan.objective.kind.as_str(),
            id = self.plan.objective.id,
            x = self.plan.objective.target.0,
            y = self.plan.objective.target.1,
            success = self.plan.objective.success_condition,
            failure = self.plan.objective.failure_condition,
            equipment = self.preparation.equipment_name,
            prep_gold = self.preparation.invested_gold,
            supplies = self.preparation.supplies,
            route_steps = self.outcome.route_steps,
            risk = self.plan.risk_score,
            stages = stages,
            damage = self.outcome.damage_seen,
            death = self.outcome.death_seen,
            kill = self.outcome.kill_seen,
            target_dead = self.outcome.target_dead,
            objective_done = self.outcome.objective_completed,
            gold_before = self.outcome.gold_before,
            gold_after = self.outcome.gold_after,
            hp_before = self.outcome.hp_before_fatigue,
            hp_after = self.outcome.hp_after_fatigue,
            sale = self.outcome.sale_value,
            treatment = self.outcome.treatment_cost,
            heal_before = self.outcome.hp_before_heal,
            heal_after = self.outcome.hp_after_heal,
            snapshot_lines = self.outcome.snapshot_lines,
            snapshot_non_blank = self.outcome.snapshot_non_blank,
            events = self.event_labels.join(","),
            save = save_path.display(),
            report = report_path.display(),
            seed = header.world_seed,
            depth = header.depth,
            tick = header.tick_count,
            header_gold = header.gold,
            time = header.game_time,
            next_hook = self.next_hook,
        )
    }
}

fn build_objective_board(
    world: &WorldState,
    town_pos: Pos,
) -> Result<Vec<ObjectivePrototype>, String> {
    let lair = nearest_lair(world, town_pos).ok_or("world has no lair objective")?;
    let resource = nearest_resource(world, town_pos).unwrap_or(lair);
    let supply = nearby_supply_site(world, town_pos).ok_or("could not choose supply objective")?;

    Ok(vec![
        ObjectivePrototype {
            id: "clear-nearest-lair".into(),
            kind: ObjectiveKind::ClearLair,
            target: lair,
            lair_id: world
                .lairs
                .iter()
                .find(|l| (l.x, l.y) == lair)
                .map(|l| l.id),
            risk_hint: 7,
            reward_hint: BOUNTY_GOLD,
            success_condition: "defeat guardian and mark objective site cleared",
            failure_condition: "squad cannot reach approach tile or guardian survives",
        },
        ObjectivePrototype {
            id: "scout-resource-route".into(),
            kind: ObjectiveKind::ScoutResource,
            target: resource,
            lair_id: None,
            risk_hint: 4,
            reward_hint: 12,
            success_condition: "reach visible range and record resource route",
            failure_condition: "route cannot be found",
        },
        ObjectivePrototype {
            id: "recover-supply-cache".into(),
            kind: ObjectiveKind::RecoverSupply,
            target: supply,
            lair_id: None,
            risk_hint: 3,
            reward_hint: 18,
            success_condition: "recover cache and return to town",
            failure_condition: "cache approach is blocked",
        },
    ])
}

fn build_plan_for_objective(
    world: &WorldState,
    town_pos: Pos,
    objective: ObjectivePrototype,
) -> Option<ExpeditionPlan> {
    let candidates = adjacent_passable(world, objective.target);
    let (_approach_pos, route) = candidates
        .into_iter()
        .filter_map(|approach| build_path(world, town_pos, approach).map(|route| (approach, route)))
        .min_by_key(|(_, route)| route.len())?;

    let route_risk = ((route.len() as u32 + objective.risk_hint).max(3)).min(99);
    let encounter_pos = objective.target;
    Some(ExpeditionPlan {
        objective,
        route,
        encounter_pos,
        risk_score: route_risk,
    })
}

fn expedition_squad(pos: Pos) -> Entity {
    let mut attrs = Attributes::squad_default();
    attrs.attack = 220;
    attrs.defense = 30;
    attrs.vision_range = 9;

    let mut equipment = EquipmentSet::default();
    equipment.equip(Equipment::rusty_sword());
    equipment.equip(Equipment::leather_armor());

    Entity {
        id: 0,
        name: "L6 Expedition Squad".into(),
        kind: EntityKind::SquadMember,
        attrs,
        alive: true,
        pos,
        equipment,
    }
}

fn expedition_target(pos: Pos) -> Entity {
    let mut attrs = Attributes::monster(1, 1, -100, 1);
    attrs.lvl = 2;

    Entity {
        id: 0,
        name: "L6 Route Guardian".into(),
        kind: EntityKind::Monster,
        attrs,
        alive: true,
        pos,
        equipment: EquipmentSet::default(),
    }
}

fn prepare_squad(registry: &mut EntityRegistry, squad_id: u64) -> Result<Preparation, String> {
    let purchased = Equipment::steel_sword(Quality::Uncommon);
    let equipment_name = purchased.name.clone();
    let buy_price = trade::buy_price(&purchased);
    let invested_gold = trade::merchant_discount(true, buy_price);

    let squad = registry
        .get_mut(squad_id)
        .ok_or("squad missing during preparation")?;
    squad.equipment.equip(purchased);

    Ok(Preparation {
        equipment_name,
        invested_gold,
        supplies: 3,
    })
}

fn walk_route(
    registry: &mut EntityRegistry,
    squad_id: u64,
    route: &[Pos],
    events: &mut EventQueue,
) -> Result<usize, String> {
    let mut moved = 0;
    for &step in route {
        let from = registry
            .move_entity(squad_id, step)
            .map_err(|error| format!("route movement failed: {error:?}"))?;
        if from != step {
            moved += 1;
            events.push(Event::EntityMove {
                entity_id: squad_id,
                from,
                to: step,
            });
        }
    }
    Ok(moved)
}

fn apply_objective_success(world: &mut WorldState, plan: &ExpeditionPlan) {
    if let Some(id) = plan.objective.lair_id {
        if let Some(lair) = world.lairs.iter_mut().find(|lair| lair.id == id) {
            lair.discovered = true;
            lair.cleared = true;
        }
    }
}

fn nearest_lair(world: &WorldState, origin: Pos) -> Option<Pos> {
    world
        .lairs
        .iter()
        .map(|lair| (lair.x, lair.y))
        .min_by_key(|&pos| distance_sq(pos, origin))
}

fn nearest_resource(world: &WorldState, origin: Pos) -> Option<Pos> {
    world
        .resources
        .iter()
        .map(|resource| (resource.x, resource.y))
        .min_by_key(|&pos| distance_sq(pos, origin))
}

fn nearby_supply_site(world: &WorldState, origin: Pos) -> Option<Pos> {
    let mut passable = world.passable_tiles();
    passable.sort_by_key(|&pos| (distance_sq(pos, origin), pos.1, pos.0));
    passable.into_iter().find(|&pos| {
        pos != origin && distance_sq(pos, origin) >= 9 && build_path(world, origin, pos).is_some()
    })
}

fn adjacent_passable(world: &WorldState, pos: Pos) -> Vec<Pos> {
    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    dirs.into_iter()
        .filter_map(|dir| offset(pos, dir, world))
        .filter(|&(x, y)| world.is_passable(x, y))
        .collect()
}

fn build_path(world: &WorldState, start: Pos, destination: Pos) -> Option<Vec<Pos>> {
    if start == destination {
        return Some(Vec::new());
    }

    let mut current = start;
    let mut route = Vec::new();
    let mut seen = HashSet::new();
    seen.insert(current);

    for _ in 0..(world.width * world.height) {
        let next = ai::find_path_step(world, current, destination)?;
        if next == current {
            break;
        }
        if !seen.insert(next) {
            return None;
        }
        route.push(next);
        current = next;
        if current == destination {
            return Some(route);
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

fn next_expedition_hook(
    board: &[ObjectivePrototype],
    plan: &ExpeditionPlan,
    gold_after: u32,
    hp_after: i32,
) -> String {
    let next = board
        .iter()
        .find(|objective| objective.kind != plan.objective.kind)
        .unwrap_or(&plan.objective);
    format!(
        "{}@{},{} risk:{} gold:{} hp:{}",
        next.kind.as_str(),
        next.target.0,
        next.target.1,
        next.risk_hint,
        gold_after,
        hp_after
    )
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
        entity.total_max_hp(),
        entity.attrs.attack,
        entity.attrs.defense,
        entity.attrs.speed,
        entity.attrs.lvl,
        entity.pos.0,
        entity.pos.1,
        entity.alive
    )
}

fn event_seen<F>(events: &EventQueue, predicate: F) -> bool
where
    F: Fn(&Event) -> bool,
{
    events.recent(events.len()).any(predicate)
}

fn event_labels(events: &EventQueue) -> Vec<&'static str> {
    let mut labels: Vec<&'static str> = events.recent(events.len()).map(event_label).collect();
    labels.reverse();
    labels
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

fn ensure_parent_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    }
    Ok(())
}

fn print_evidence(
    report: &ExpeditionReport,
    header: &save::SaveHeader,
    save_path: &Path,
    report_path: &Path,
) {
    let board = report
        .objective_board
        .iter()
        .map(|objective| {
            format!(
                "{}:{}:reward{}",
                objective.kind.as_str(),
                objective.id,
                objective.reward_hint
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let stages = report
        .stages
        .iter()
        .map(|stage| stage.as_str())
        .collect::<Vec<_>>()
        .join(">");

    println!("L6_EXPEDITION_OK");
    println!("l5_regression=run_l5_gate_before_l6_in_tools_run_l6_expedition");
    println!("input_seed={INPUT_SEED}");
    println!("world_seed={}", header.world_seed);
    println!(
        "objective_board=count:{} entries:{board}",
        report.objective_board.len()
    );
    println!(
        "selected_objective={} id={} target=({}, {}) success={} failure={}",
        report.plan.objective.kind.as_str(),
        report.plan.objective.id,
        report.plan.objective.target.0,
        report.plan.objective.target.1,
        report.plan.objective.success_condition,
        report.plan.objective.failure_condition
    );
    println!(
        "preparation=equipment:{} invested_gold:{} supplies:{}",
        report.preparation.equipment_name,
        report.preparation.invested_gold,
        report.preparation.supplies
    );
    println!(
        "route=stages:{} steps:{} risk:{}",
        stages, report.outcome.route_steps, report.plan.risk_score
    );
    println!(
        "combat=damage:{} death:{} monster_killed:{} target_dead:{}",
        report.outcome.damage_seen,
        report.outcome.death_seen,
        report.outcome.kill_seen,
        report.outcome.target_dead
    );
    println!(
        "consequences=objective:{} gold:{}->{} hp:{}->{}",
        report.outcome.objective_completed,
        report.outcome.gold_before,
        report.outcome.gold_after,
        report.outcome.hp_before_fatigue,
        report.outcome.hp_after_fatigue
    );
    println!(
        "town_aftermath=sale:{} treatment:{} heal:{}->{}",
        report.outcome.sale_value,
        report.outcome.treatment_cost,
        report.outcome.hp_before_heal,
        report.outcome.hp_after_heal
    );
    println!(
        "snapshot=lines:{} non_blank:{}",
        report.outcome.snapshot_lines, report.outcome.snapshot_non_blank
    );
    println!("snapshot_preview:");
    for line in &report.snapshot_preview {
        println!("{line}");
    }
    println!("events={}", report.event_labels.join(","));
    println!("save={}", save_path.display());
    println!("report={}", report_path.display());
    println!(
        "save_header=seed:{} depth:{} tick:{} gold:{} game_time:{:.3}",
        header.world_seed, header.depth, header.tick_count, header.gold, header.game_time
    );
    println!("next_hook={}", report.next_hook);
    println!(
        "evidence_matrix=l5_regression:script,objective:true,preparation:true,multi_stage:true,consequences:true,town_aftermath:true,visibility:true,persistence:true,next_hook:true,one_command:tools/run-l6-expedition.ps1"
    );
}

fn require(condition: bool, message: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.to_string())
    }
}
