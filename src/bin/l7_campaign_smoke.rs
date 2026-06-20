use std::fs;
use std::path::Path;

use mygame1::core::campaign::CampaignState;
use mygame1::entity::item::{Equipment, EquipmentSet};
use mygame1::entity::stats::{Attributes, EntityKind};
use mygame1::entity::{Entity, EntityRegistry};
use mygame1::save;
use mygame1::ui::{Event, EventQueue};
use mygame1::world::generator::WorldGenerator;
use mygame1::world::{FogOfWar, WorldState};

type Pos = (usize, usize);

const INPUT_SEED: u64 = 20_260_621;
const STARTING_GOLD: u32 = 120;
const SAVE_PATH: &str = "target/l7_campaign/l7_campaign_save.txt";

fn main() {
    if let Err(error) = run() {
        eprintln!("L7_CAMPAIGN_FAIL");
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

    let mut registry = EntityRegistry::default();
    registry.spawn(l7_squad_member("L7 Vanguard", town_pos, 0));
    registry.spawn(l7_squad_member("L7 Medic", town_pos, 1));

    let mut gold = STARTING_GOLD;
    let mut events = EventQueue::new();
    let mut campaign = CampaignState::from_world(&world);
    campaign.sync_from_runtime(&world, &registry, gold, 0);
    require(
        campaign.objective_board.objectives.len() >= 3,
        "campaign board must expose at least three objectives",
    )?;

    let prep_one = campaign.prepare_supplies(&mut gold);
    events.push(Event::Message(format!("L7 {prep_one}")));
    let round_one =
        campaign.advance_expedition(&mut world, &mut registry, &mut gold, &mut events)?;

    campaign.select_next_objective();
    let round_two =
        campaign.advance_expedition(&mut world, &mut registry, &mut gold, &mut events)?;

    let outpost_pos = field_outpost_target(&world, town_pos);
    let outpost_message = campaign.establish_or_use_outpost(outpost_pos);
    events.push(Event::Message(format!("L7 {outpost_message}")));

    campaign.select_next_objective();
    let round_three =
        campaign.advance_expedition(&mut world, &mut registry, &mut gold, &mut events)?;

    campaign.sync_from_runtime(&world, &registry, gold, 0);
    require(
        campaign.history.len() >= 3,
        "campaign did not record three expeditions",
    )?;
    require(
        campaign.memory.memory_kind_count() >= 3,
        "campaign memory did not reach three memory kinds",
    )?;
    require(
        campaign.base.supports_town_and_outpost(),
        "campaign did not model both town base and field outpost",
    )?;
    require(
        campaign.manual_contract.is_complete(),
        "manual session contract is incomplete",
    )?;
    require(
        campaign.l7_achieved(),
        "campaign state does not satisfy L7 achievement predicate",
    )?;

    let save_path = Path::new(SAVE_PATH);
    ensure_parent_dir(save_path)?;
    let mut fog = FogOfWar::new(world.width, world.height);
    let observers: Vec<(usize, usize, u32)> = registry
        .alive()
        .filter(|entity| entity.kind == EntityKind::SquadMember)
        .map(|entity| (entity.pos.0, entity.pos.1, entity.attrs.vision_range))
        .collect();
    fog.update_visibility(&observers);

    let lairs_cleared: Vec<(usize, bool)> = world
        .lairs
        .iter()
        .map(|lair| (lair.id, lair.cleared))
        .collect();
    let entities_raw: Vec<String> = registry.all().iter().map(entity_save_line).collect();
    let campaign_raw = campaign.serialize_lines();
    save::save_state_with_campaign(
        save_path,
        world.seed,
        world.depth,
        campaign.round as u64,
        campaign.round as f64 / 60.0,
        gold,
        &fog.explored_grid(),
        &lairs_cleared,
        &entities_raw,
        &[],
        &campaign_raw,
    )
    .map_err(|error| format!("campaign save write failed: {error}"))?;

    let save_lines = save::load_state(save_path)
        .map_err(|error| format!("campaign save load failed: {error}"))?;
    let header = save::parse_save_header(&save_lines)
        .map_err(|error| format!("campaign save header failed: {error}"))?;
    require(header.world_seed == world.seed, "save header seed mismatch")?;
    require(header.gold == gold, "save header gold mismatch")?;

    let loaded_campaign_lines = save::campaign_lines(&save_lines);
    let mut loaded_campaign = CampaignState::from_save_lines(&loaded_campaign_lines)
        .ok_or("campaign addendum did not parse")?;
    loaded_campaign.sync_from_runtime(&world, &registry, gold, 0);
    require(
        loaded_campaign.history.len() >= 3,
        "loaded campaign did not retain expedition history",
    )?;
    require(
        loaded_campaign.memory.memory_kind_count() >= 3,
        "loaded campaign did not retain memory kinds",
    )?;
    require(
        loaded_campaign.base.supports_town_and_outpost(),
        "loaded campaign did not retain field outpost",
    )?;

    print_evidence(
        &campaign,
        [&round_one, &round_two, &round_three],
        &loaded_campaign,
        &header,
        save_path,
        &events,
    );

    Ok(())
}

fn l7_squad_member(name: &str, pos: Pos, offset: i32) -> Entity {
    let mut attrs = Attributes::squad_default();
    attrs.attack += 40 + offset * 5;
    attrs.defense += 8;
    attrs.vision_range = 8;

    let mut equipment = EquipmentSet::default();
    equipment.equip(Equipment::steel_sword(
        mygame1::entity::item::Quality::Uncommon,
    ));
    equipment.equip(Equipment::leather_armor());

    Entity {
        id: 0,
        name: name.into(),
        kind: EntityKind::SquadMember,
        attrs,
        alive: true,
        pos,
        equipment,
    }
}

fn field_outpost_target(world: &WorldState, fallback: Pos) -> Pos {
    world
        .resources
        .last()
        .map(|resource| (resource.x, resource.y))
        .or_else(|| world.lairs.last().map(|lair| (lair.x, lair.y)))
        .unwrap_or(fallback)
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

fn ensure_parent_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    }
    Ok(())
}

fn print_evidence(
    campaign: &CampaignState,
    rounds: [&mygame1::core::campaign::ExpeditionRecord; 3],
    loaded_campaign: &CampaignState,
    header: &save::SaveHeader,
    save_path: &Path,
    events: &EventQueue,
) {
    println!("L7_CAMPAIGN_OK");
    println!("input_seed={INPUT_SEED}");
    println!(
        "campaign=id:{} round:{} history:{} continue_hook:{}",
        campaign.id,
        campaign.round,
        campaign.history.len(),
        campaign.continue_hook
    );
    for round in rounds {
        println!("expedition={}", round.summary());
    }
    println!(
        "memory={} achieved_kinds:{}",
        campaign.memory.summary(),
        campaign.memory.memory_kind_count()
    );
    println!(
        "base=town:{} outpost:{} active:{} supplies:{} supports_both:{}",
        campaign.base.town_position.is_some(),
        campaign.base.field_outpost.is_some(),
        campaign.base.active.as_str(),
        campaign.base.supplies,
        campaign.base.supports_town_and_outpost()
    );
    println!(
        "squad=alive:{} wounded:{} fallen:{} avg_hp:{} supplies:{} equipment:{} recruits:{}",
        campaign.squad.members_alive,
        campaign.squad.wounded,
        campaign.squad.fallen,
        campaign.squad.average_hp,
        campaign.squad.supplies,
        campaign.squad.equipment_score,
        campaign.squad.recruits_available
    );
    println!(
        "objective_board=count:{} memory_influenced:{} selected:{}",
        campaign.objective_board.objectives.len(),
        campaign
            .objective_board
            .objectives
            .iter()
            .filter(|objective| objective.influenced_by_memory)
            .count(),
        campaign
            .objective_board
            .selected()
            .map(|objective| objective.kind.as_str())
            .unwrap_or("none")
    );
    println!("manual_contract={}", campaign.manual_contract.summary());
    println!(
        "save_header=seed:{} depth:{} tick:{} gold:{} game_time:{:.3}",
        header.world_seed, header.depth, header.tick_count, header.gold, header.game_time
    );
    println!(
        "loaded_campaign=history:{} memory_kinds:{} outpost:{} hook:{}",
        loaded_campaign.history.len(),
        loaded_campaign.memory.memory_kind_count(),
        loaded_campaign.base.field_outpost.is_some(),
        loaded_campaign.continue_hook
    );
    println!("events_recorded={}", events.len());
    println!("save={}", save_path.display());
    println!(
        "evidence_matrix=l5_l6_regression:tools/run-l7-campaign.ps1,three_expeditions:true,manual_session:true,squad_survival:true,base_layer:true,world_memory:true,objective_board:true,persistence:true,one_command:tools/run-l7-campaign.ps1"
    );
}

fn require(condition: bool, message: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.to_string())
    }
}
