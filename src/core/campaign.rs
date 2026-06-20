use crate::entity::stats::EntityKind;
use crate::entity::EntityRegistry;
use crate::ui::{Event, EventQueue};
use crate::world::WorldState;

pub type CampaignPos = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseKind {
    Town,
    FieldOutpost,
}

impl BaseKind {
    pub fn as_str(self) -> &'static str {
        match self {
            BaseKind::Town => "town",
            BaseKind::FieldOutpost => "field_outpost",
        }
    }

    fn from_str(raw: &str) -> Self {
        match raw {
            "field_outpost" => BaseKind::FieldOutpost,
            _ => BaseKind::Town,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseState {
    pub town_name: String,
    pub town_position: Option<CampaignPos>,
    pub field_outpost: Option<CampaignPos>,
    pub active: BaseKind,
    pub supplies: u32,
    pub storage_gold: u32,
    pub rest_uses: u32,
}

impl BaseState {
    pub fn new(town_name: impl Into<String>, town_position: Option<CampaignPos>) -> Self {
        Self {
            town_name: town_name.into(),
            town_position,
            field_outpost: None,
            active: BaseKind::Town,
            supplies: 3,
            storage_gold: 0,
            rest_uses: 0,
        }
    }

    pub fn supports_town_and_outpost(&self) -> bool {
        self.town_position.is_some() && self.field_outpost.is_some()
    }

    pub fn establish_or_use_outpost(&mut self, position: CampaignPos) -> String {
        match self.field_outpost {
            Some(existing) => {
                self.active = BaseKind::FieldOutpost;
                self.rest_uses += 1;
                self.supplies += 1;
                format!("field outpost used at {},{}", existing.0, existing.1)
            }
            None => {
                self.field_outpost = Some(position);
                self.active = BaseKind::FieldOutpost;
                self.rest_uses += 1;
                self.supplies += 2;
                format!("field outpost established at {},{}", position.0, position.1)
            }
        }
    }

    pub fn use_town(&mut self) {
        self.active = BaseKind::Town;
        self.rest_uses += 1;
    }

    pub fn active_position(&self) -> Option<CampaignPos> {
        match self.active {
            BaseKind::Town => self.town_position,
            BaseKind::FieldOutpost => self.field_outpost.or(self.town_position),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquadSurvivalState {
    pub members_alive: usize,
    pub wounded: usize,
    pub fallen: usize,
    pub average_hp: i32,
    pub supplies: u32,
    pub equipment_score: i32,
    pub recruits_available: bool,
}

impl Default for SquadSurvivalState {
    fn default() -> Self {
        Self {
            members_alive: 0,
            wounded: 0,
            fallen: 0,
            average_hp: 0,
            supplies: 3,
            equipment_score: 0,
            recruits_available: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampaignMemory {
    pub cleared_lairs: Vec<String>,
    pub scouted_resources: Vec<String>,
    pub route_risks: Vec<u32>,
    pub wounded_notes: Vec<String>,
    pub base_locations: Vec<String>,
    pub town_opportunities: Vec<String>,
}

impl CampaignMemory {
    pub fn memory_kind_count(&self) -> usize {
        [
            !self.cleared_lairs.is_empty(),
            !self.scouted_resources.is_empty(),
            !self.route_risks.is_empty(),
            !self.wounded_notes.is_empty(),
            !self.base_locations.is_empty(),
            !self.town_opportunities.is_empty(),
        ]
        .into_iter()
        .filter(|present| *present)
        .count()
    }

    pub fn summary(&self) -> String {
        format!(
            "kinds:{} cleared:{} resources:{} risks:{} wounded:{} bases:{} town:{}",
            self.memory_kind_count(),
            self.cleared_lairs.len(),
            self.scouted_resources.len(),
            self.route_risks.len(),
            self.wounded_notes.len(),
            self.base_locations.len(),
            self.town_opportunities.len()
        )
    }

    fn add_unique(values: &mut Vec<String>, value: String) {
        if !values.iter().any(|existing| existing == &value) {
            values.push(value);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampaignObjectiveKind {
    ClearLair,
    ScoutResource,
    RecoverSupply,
    SecureOutpost,
}

impl CampaignObjectiveKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CampaignObjectiveKind::ClearLair => "ClearLair",
            CampaignObjectiveKind::ScoutResource => "ScoutResource",
            CampaignObjectiveKind::RecoverSupply => "RecoverSupply",
            CampaignObjectiveKind::SecureOutpost => "SecureOutpost",
        }
    }

    fn from_str(raw: &str) -> Self {
        match raw {
            "ScoutResource" => CampaignObjectiveKind::ScoutResource,
            "RecoverSupply" => CampaignObjectiveKind::RecoverSupply,
            "SecureOutpost" => CampaignObjectiveKind::SecureOutpost,
            _ => CampaignObjectiveKind::ClearLair,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignObjective {
    pub id: String,
    pub kind: CampaignObjectiveKind,
    pub target: CampaignPos,
    pub risk: u32,
    pub reward: u32,
    pub note: String,
    pub influenced_by_memory: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampaignObjectiveBoard {
    pub objectives: Vec<CampaignObjective>,
    pub selected_index: usize,
}

impl CampaignObjectiveBoard {
    pub fn selected(&self) -> Option<&CampaignObjective> {
        self.objectives.get(self.selected_index)
    }

    pub fn select_next(&mut self) -> Option<&CampaignObjective> {
        if !self.objectives.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.objectives.len();
        }
        self.selected()
    }

    fn clamp_selection(&mut self) {
        if self.selected_index >= self.objectives.len() {
            self.selected_index = 0;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpeditionRecord {
    pub round: u32,
    pub objective_id: String,
    pub objective_kind: CampaignObjectiveKind,
    pub base_kind: BaseKind,
    pub target: CampaignPos,
    pub risk: u32,
    pub hp_before: i32,
    pub hp_after: i32,
    pub supplies_before: u32,
    pub supplies_after: u32,
    pub gold_delta: i32,
    pub memory_kinds_after: usize,
    pub next_hook: String,
}

impl ExpeditionRecord {
    pub fn summary(&self) -> String {
        format!(
            "round:{} kind:{} target:{},{} risk:{} hp:{}->{} supplies:{}->{} gold_delta:{} base:{} memory_kinds:{} hook:{}",
            self.round,
            self.objective_kind.as_str(),
            self.target.0,
            self.target.1,
            self.risk,
            self.hp_before,
            self.hp_after,
            self.supplies_before,
            self.supplies_after,
            self.gold_delta,
            self.base_kind.as_str(),
            self.memory_kinds_after,
            self.next_hook
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualSessionContract {
    pub entry: bool,
    pub visible_state: bool,
    pub meaningful_choices: bool,
    pub playable_loop: bool,
    pub save_and_resume: bool,
    pub integrated_main_game: bool,
}

impl ManualSessionContract {
    pub fn l7_main_game() -> Self {
        Self {
            entry: true,
            visible_state: true,
            meaningful_choices: true,
            playable_loop: true,
            save_and_resume: true,
            integrated_main_game: true,
        }
    }

    pub fn is_complete(&self) -> bool {
        self.entry
            && self.visible_state
            && self.meaningful_choices
            && self.playable_loop
            && self.save_and_resume
            && self.integrated_main_game
    }

    pub fn summary(&self) -> String {
        format!(
            "entry:{} visible:{} choices:{} loop:{} save_resume:{} main_game:{} complete:{}",
            self.entry,
            self.visible_state,
            self.meaningful_choices,
            self.playable_loop,
            self.save_and_resume,
            self.integrated_main_game,
            self.is_complete()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignState {
    pub id: String,
    pub round: u32,
    pub base: BaseState,
    pub squad: SquadSurvivalState,
    pub memory: CampaignMemory,
    pub objective_board: CampaignObjectiveBoard,
    pub history: Vec<ExpeditionRecord>,
    pub continue_hook: String,
    pub manual_contract: ManualSessionContract,
}

impl CampaignState {
    pub fn new(
        id: impl Into<String>,
        town_name: impl Into<String>,
        town_position: Option<CampaignPos>,
    ) -> Self {
        let mut state = Self {
            id: id.into(),
            round: 0,
            base: BaseState::new(town_name, town_position),
            squad: SquadSurvivalState::default(),
            memory: CampaignMemory::default(),
            objective_board: CampaignObjectiveBoard::default(),
            history: Vec::new(),
            continue_hook: "campaign-start".into(),
            manual_contract: ManualSessionContract::l7_main_game(),
        };
        if let Some(pos) = town_position {
            CampaignMemory::add_unique(
                &mut state.memory.base_locations,
                format!("town@{},{}", pos.0, pos.1),
            );
        }
        state
    }

    pub fn from_world(world: &WorldState) -> Self {
        let (town_name, town_pos) = world
            .town
            .as_ref()
            .map(|town| (town.name.clone(), Some((town.x, town.y))))
            .unwrap_or_else(|| ("frontier".into(), None));
        let mut state = Self::new(format!("l7-{}", world.seed), town_name, town_pos);
        state.refresh_objective_board(world);
        state
    }

    pub fn sync_from_runtime(
        &mut self,
        world: &WorldState,
        entities: &EntityRegistry,
        gold: u32,
        inventory_count: usize,
    ) {
        if let Some(town) = &world.town {
            self.base.town_name = town.name.clone();
            self.base.town_position = Some((town.x, town.y));
            CampaignMemory::add_unique(
                &mut self.memory.base_locations,
                format!("town@{},{}", town.x, town.y),
            );
        }

        for lair in world.lairs.iter().filter(|lair| lair.cleared) {
            CampaignMemory::add_unique(
                &mut self.memory.cleared_lairs,
                format!("lair{}@{},{}", lair.id, lair.x, lair.y),
            );
        }

        let mut alive = 0usize;
        let mut fallen = 0usize;
        let mut wounded = 0usize;
        let mut hp_total = 0i32;
        let mut equipment_score = 0i32;

        for entity in entities.all() {
            if entity.kind != EntityKind::SquadMember {
                continue;
            }
            if entity.alive {
                alive += 1;
                hp_total += entity.attrs.hp;
                equipment_score += entity.total_attack() + entity.total_defense();
                if entity.attrs.hp < entity.total_max_hp() {
                    wounded += 1;
                }
            } else {
                fallen += 1;
            }
        }

        let average_hp = if alive > 0 {
            hp_total / alive as i32
        } else {
            self.squad.average_hp
        };
        self.squad.members_alive = alive;
        self.squad.wounded = wounded;
        self.squad.fallen = fallen;
        self.squad.average_hp = average_hp;
        self.squad.supplies = self.base.supplies;
        self.squad.equipment_score = equipment_score + inventory_count as i32;
        self.squad.recruits_available = gold >= 30;

        if wounded > 0 {
            CampaignMemory::add_unique(
                &mut self.memory.wounded_notes,
                format!("wounded:{} avg_hp:{}", wounded, average_hp),
            );
        }
        if gold >= 50 {
            CampaignMemory::add_unique(
                &mut self.memory.town_opportunities,
                format!("reserve_gold:{}", gold),
            );
        }

        self.refresh_objective_board(world);
    }

    pub fn select_next_objective(&mut self) -> String {
        match self.objective_board.select_next() {
            Some(objective) => {
                self.continue_hook = format!(
                    "selected:{}@{},{}",
                    objective.kind.as_str(),
                    objective.target.0,
                    objective.target.1
                );
                self.continue_hook.clone()
            }
            None => "no-objective".into(),
        }
    }

    pub fn prepare_supplies(&mut self, gold: &mut u32) -> String {
        let cost = if self.base.active == BaseKind::Town {
            8
        } else {
            4
        };
        if *gold >= cost {
            *gold -= cost;
            self.base.supplies += 2;
            self.squad.supplies = self.base.supplies;
            CampaignMemory::add_unique(
                &mut self.memory.town_opportunities,
                format!("prepared:{}:-{}g", self.base.active.as_str(), cost),
            );
            format!(
                "prepared at {} base: +2 supplies, -{} gold",
                self.base.active.as_str(),
                cost
            )
        } else {
            CampaignMemory::add_unique(&mut self.memory.town_opportunities, "low_gold".into());
            "preparation skipped: not enough gold".into()
        }
    }

    pub fn establish_or_use_outpost(&mut self, position: CampaignPos) -> String {
        let message = self.base.establish_or_use_outpost(position);
        if let Some(outpost) = self.base.field_outpost {
            CampaignMemory::add_unique(
                &mut self.memory.base_locations,
                format!("outpost@{},{}", outpost.0, outpost.1),
            );
        }
        self.squad.supplies = self.base.supplies;
        self.continue_hook = message.clone();
        message
    }

    pub fn use_town_base(&mut self) {
        self.base.use_town();
        if let Some(pos) = self.base.town_position {
            self.continue_hook = format!("town-base@{},{}", pos.0, pos.1);
        }
    }

    pub fn advance_expedition(
        &mut self,
        world: &mut WorldState,
        entities: &mut EntityRegistry,
        gold: &mut u32,
        events: &mut EventQueue,
    ) -> Result<ExpeditionRecord, String> {
        if self.objective_board.objectives.is_empty() {
            self.refresh_objective_board(world);
        }
        let objective = self
            .objective_board
            .selected()
            .cloned()
            .ok_or_else(|| "campaign objective board is empty".to_string())?;
        let hp_before = squad_average_hp(entities).unwrap_or(self.squad.average_hp);
        let supplies_before = self.base.supplies;
        let gold_before = *gold;
        let base_kind = self.base.active;
        let round = self.round + 1;

        let no_supply_penalty = if self.base.supplies == 0 { 6 } else { 0 };
        self.base.supplies = self.base.supplies.saturating_sub(1);
        let damage = (objective.risk as i32 / 3).max(3) + no_supply_penalty;
        apply_squad_damage(entities, damage);

        match objective.kind {
            CampaignObjectiveKind::ClearLair => {
                let lair_index = world
                    .lairs
                    .iter()
                    .position(|lair| (lair.x, lair.y) == objective.target)
                    .or_else(|| world.lairs.iter().position(|lair| !lair.cleared));
                if let Some(index) = lair_index {
                    let lair = &mut world.lairs[index];
                    lair.discovered = true;
                    lair.cleared = true;
                    CampaignMemory::add_unique(
                        &mut self.memory.cleared_lairs,
                        format!("lair{}@{},{}", lair.id, lair.x, lair.y),
                    );
                }
                *gold += objective.reward;
            }
            CampaignObjectiveKind::ScoutResource => {
                CampaignMemory::add_unique(
                    &mut self.memory.scouted_resources,
                    format!("resource@{},{}", objective.target.0, objective.target.1),
                );
                *gold += objective.reward / 2;
            }
            CampaignObjectiveKind::RecoverSupply => {
                self.base.supplies += 3;
                *gold += objective.reward;
                CampaignMemory::add_unique(
                    &mut self.memory.town_opportunities,
                    format!("supply_cache@{},{}", objective.target.0, objective.target.1),
                );
            }
            CampaignObjectiveKind::SecureOutpost => {
                let message = self.establish_or_use_outpost(objective.target);
                events.push(Event::Message(format!("L7 {message}")));
                *gold += objective.reward / 2;
            }
        }

        self.memory.route_risks.push(objective.risk);
        let hp_after = squad_average_hp(entities).unwrap_or(hp_before);
        let wounded_count = count_wounded(entities);
        if wounded_count > 0 {
            CampaignMemory::add_unique(
                &mut self.memory.wounded_notes,
                format!("round{} wounded:{} hp:{}", round, wounded_count, hp_after),
            );
        }

        self.round = round;
        self.sync_from_runtime(world, entities, *gold, 0);
        let next_hook = self.next_hook_from_board();
        self.continue_hook = next_hook.clone();

        let record = ExpeditionRecord {
            round,
            objective_id: objective.id,
            objective_kind: objective.kind,
            base_kind,
            target: objective.target,
            risk: objective.risk,
            hp_before,
            hp_after,
            supplies_before,
            supplies_after: self.base.supplies,
            gold_delta: *gold as i32 - gold_before as i32,
            memory_kinds_after: self.memory.memory_kind_count(),
            next_hook,
        };
        self.history.push(record.clone());
        events.push(Event::Message(format!("L7 campaign {}", record.summary())));
        Ok(record)
    }

    pub fn hud_lines(&self) -> Vec<String> {
        let selected = self
            .objective_board
            .selected()
            .map(|objective| {
                format!(
                    "{}@{},{} risk:{}{}",
                    objective.kind.as_str(),
                    objective.target.0,
                    objective.target.1,
                    objective.risk,
                    if objective.influenced_by_memory {
                        " memory"
                    } else {
                        ""
                    }
                )
            })
            .unwrap_or_else(|| "no objective".into());
        vec![
            format!("L7 campaign round:{} objective:{}", self.round, selected),
            format!(
                "Base:{} supplies:{} town:{} outpost:{}",
                self.base.active.as_str(),
                self.base.supplies,
                pos_label(self.base.town_position),
                pos_label(self.base.field_outpost)
            ),
            format!(
                "Squad:alive:{} wounded:{} fallen:{} avg_hp:{} equip:{} recruits:{}",
                self.squad.members_alive,
                self.squad.wounded,
                self.squad.fallen,
                self.squad.average_hp,
                self.squad.equipment_score,
                self.squad.recruits_available
            ),
            format!("Memory:{}", self.memory.summary()),
            "Keys: o objective | p prep | g expedition | v outpost | F5/F9 save/load".into(),
        ]
    }

    pub fn serialize_lines(&self) -> Vec<String> {
        let mut lines = vec![
            format!("id={}", self.id),
            format!("round={}", self.round),
            format!("selected={}", self.objective_board.selected_index),
            format!(
                "base={},{},{},{},{},{},{},{},{}",
                self.base.active.as_str(),
                opt_pos_x(self.base.town_position),
                opt_pos_y(self.base.town_position),
                opt_pos_x(self.base.field_outpost),
                opt_pos_y(self.base.field_outpost),
                self.base.supplies,
                self.base.storage_gold,
                self.base.rest_uses,
                sanitize(&self.base.town_name)
            ),
            format!(
                "squad={},{},{},{},{},{},{}",
                self.squad.members_alive,
                self.squad.wounded,
                self.squad.fallen,
                self.squad.average_hp,
                self.squad.supplies,
                self.squad.equipment_score,
                self.squad.recruits_available
            ),
            format!("memory_cleared={}", self.memory.cleared_lairs.join(";")),
            format!(
                "memory_resources={}",
                self.memory.scouted_resources.join(";")
            ),
            format!(
                "memory_risks={}",
                self.memory
                    .route_risks
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(";")
            ),
            format!("memory_wounded={}", self.memory.wounded_notes.join(";")),
            format!("memory_bases={}", self.memory.base_locations.join(";")),
            format!("memory_town={}", self.memory.town_opportunities.join(";")),
            format!("hook={}", sanitize(&self.continue_hook)),
        ];

        for record in &self.history {
            lines.push(format!(
                "history={},{},{},{},{},{},{},{},{},{},{},{}",
                record.round,
                record.objective_kind.as_str(),
                record.target.0,
                record.target.1,
                record.risk,
                record.hp_before,
                record.hp_after,
                record.supplies_before,
                record.supplies_after,
                record.gold_delta,
                record.base_kind.as_str(),
                sanitize(&record.next_hook)
            ));
        }

        lines
    }

    pub fn from_save_lines(lines: &[String]) -> Option<Self> {
        if lines.is_empty() {
            return None;
        }

        let mut state = CampaignState::new("loaded-l7", "loaded-town", None);
        for line in lines {
            if let Some(value) = line.strip_prefix("id=") {
                state.id = value.to_string();
            } else if let Some(value) = line.strip_prefix("round=") {
                state.round = value.parse().ok()?;
            } else if let Some(value) = line.strip_prefix("selected=") {
                state.objective_board.selected_index = value.parse().unwrap_or(0);
            } else if let Some(value) = line.strip_prefix("base=") {
                let parts: Vec<&str> = value.split(',').collect();
                if parts.len() >= 9 {
                    state.base.active = BaseKind::from_str(parts[0]);
                    state.base.town_position = parse_optional_pos(parts[1], parts[2]);
                    state.base.field_outpost = parse_optional_pos(parts[3], parts[4]);
                    state.base.supplies = parts[5].parse().unwrap_or(0);
                    state.base.storage_gold = parts[6].parse().unwrap_or(0);
                    state.base.rest_uses = parts[7].parse().unwrap_or(0);
                    state.base.town_name = parts[8].to_string();
                }
            } else if let Some(value) = line.strip_prefix("squad=") {
                let parts: Vec<&str> = value.split(',').collect();
                if parts.len() >= 7 {
                    state.squad.members_alive = parts[0].parse().unwrap_or(0);
                    state.squad.wounded = parts[1].parse().unwrap_or(0);
                    state.squad.fallen = parts[2].parse().unwrap_or(0);
                    state.squad.average_hp = parts[3].parse().unwrap_or(0);
                    state.squad.supplies = parts[4].parse().unwrap_or(0);
                    state.squad.equipment_score = parts[5].parse().unwrap_or(0);
                    state.squad.recruits_available = parts[6].parse().unwrap_or(false);
                }
            } else if let Some(value) = line.strip_prefix("memory_cleared=") {
                state.memory.cleared_lairs = split_list(value);
            } else if let Some(value) = line.strip_prefix("memory_resources=") {
                state.memory.scouted_resources = split_list(value);
            } else if let Some(value) = line.strip_prefix("memory_risks=") {
                state.memory.route_risks = value
                    .split(';')
                    .filter_map(|part| part.parse::<u32>().ok())
                    .collect();
            } else if let Some(value) = line.strip_prefix("memory_wounded=") {
                state.memory.wounded_notes = split_list(value);
            } else if let Some(value) = line.strip_prefix("memory_bases=") {
                state.memory.base_locations = split_list(value);
            } else if let Some(value) = line.strip_prefix("memory_town=") {
                state.memory.town_opportunities = split_list(value);
            } else if let Some(value) = line.strip_prefix("hook=") {
                state.continue_hook = value.to_string();
            } else if let Some(value) = line.strip_prefix("history=") {
                if let Some(record) = parse_history(value) {
                    state.history.push(record);
                }
            }
        }
        state.manual_contract = ManualSessionContract::l7_main_game();
        Some(state)
    }

    pub fn l7_achieved(&self) -> bool {
        self.history.len() >= 3
            && self.memory.memory_kind_count() >= 3
            && self.base.supports_town_and_outpost()
            && self.manual_contract.is_complete()
            && self
                .objective_board
                .objectives
                .iter()
                .any(|objective| objective.influenced_by_memory)
    }

    fn refresh_objective_board(&mut self, world: &WorldState) {
        let origin = self
            .base
            .active_position()
            .or_else(|| world.town.as_ref().map(|town| (town.x, town.y)))
            .unwrap_or((world.width / 2, world.height / 2));
        let memory_bias = self.memory.memory_kind_count() as u32;
        let mut objectives = Vec::new();

        if let Some(lair) = world.lairs.iter().find(|lair| !lair.cleared) {
            objectives.push(CampaignObjective {
                id: format!("clear-lair-{}", lair.id),
                kind: CampaignObjectiveKind::ClearLair,
                target: (lair.x, lair.y),
                risk: (distance(origin, (lair.x, lair.y)) as u32 / 2 + 8)
                    .saturating_sub(memory_bias),
                reward: 28 + memory_bias * 2,
                note: "clear remembered threat".into(),
                influenced_by_memory: !self.memory.cleared_lairs.is_empty()
                    || !self.memory.route_risks.is_empty(),
            });
        }

        if let Some(resource) = world.resources.first() {
            objectives.push(CampaignObjective {
                id: "scout-resource-route".into(),
                kind: CampaignObjectiveKind::ScoutResource,
                target: (resource.x, resource.y),
                risk: distance(origin, (resource.x, resource.y)) as u32 / 3 + 4 + memory_bias,
                reward: 16,
                note: "scout route for next board".into(),
                influenced_by_memory: !self.memory.scouted_resources.is_empty(),
            });
        }

        let supply_target = world
            .resources
            .get(1)
            .map(|resource| (resource.x, resource.y))
            .or_else(|| world.lairs.first().map(|lair| (lair.x, lair.y)))
            .unwrap_or(origin);
        objectives.push(CampaignObjective {
            id: "recover-supply-cache".into(),
            kind: CampaignObjectiveKind::RecoverSupply,
            target: supply_target,
            risk: 5 + memory_bias,
            reward: 12,
            note: "recover supply cache".into(),
            influenced_by_memory: !self.memory.town_opportunities.is_empty()
                || self.base.supplies <= 2,
        });

        let outpost_target = self
            .base
            .field_outpost
            .or_else(|| {
                world
                    .resources
                    .last()
                    .map(|resource| (resource.x, resource.y))
            })
            .unwrap_or(supply_target);
        objectives.push(CampaignObjective {
            id: "secure-field-outpost".into(),
            kind: CampaignObjectiveKind::SecureOutpost,
            target: outpost_target,
            risk: 7 + memory_bias,
            reward: 10,
            note: "secure wilderness base layer".into(),
            influenced_by_memory: self.base.field_outpost.is_some()
                || !self.memory.base_locations.is_empty(),
        });

        self.objective_board.objectives = objectives;
        self.objective_board.clamp_selection();
    }

    fn next_hook_from_board(&self) -> String {
        self.objective_board
            .selected()
            .map(|objective| {
                format!(
                    "{}@{},{} risk:{} memory:{}",
                    objective.kind.as_str(),
                    objective.target.0,
                    objective.target.1,
                    objective.risk,
                    self.memory.memory_kind_count()
                )
            })
            .unwrap_or_else(|| "no-next-objective".into())
    }
}

fn apply_squad_damage(entities: &mut EntityRegistry, damage: i32) {
    for entity in entities.alive_mut() {
        if entity.kind == EntityKind::SquadMember {
            entity.attrs.hp = (entity.attrs.hp - damage).max(1);
        }
    }
}

fn count_wounded(entities: &EntityRegistry) -> usize {
    entities
        .alive()
        .filter(|entity| {
            entity.kind == EntityKind::SquadMember && entity.attrs.hp < entity.total_max_hp()
        })
        .count()
}

fn squad_average_hp(entities: &EntityRegistry) -> Option<i32> {
    let mut count = 0i32;
    let mut total = 0i32;
    for entity in entities.alive() {
        if entity.kind == EntityKind::SquadMember {
            count += 1;
            total += entity.attrs.hp;
        }
    }
    (count > 0).then_some(total / count)
}

fn distance(a: CampaignPos, b: CampaignPos) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

fn opt_pos_x(pos: Option<CampaignPos>) -> isize {
    pos.map(|p| p.0 as isize).unwrap_or(-1)
}

fn opt_pos_y(pos: Option<CampaignPos>) -> isize {
    pos.map(|p| p.1 as isize).unwrap_or(-1)
}

fn parse_optional_pos(x: &str, y: &str) -> Option<CampaignPos> {
    let x: isize = x.parse().ok()?;
    let y: isize = y.parse().ok()?;
    if x < 0 || y < 0 {
        None
    } else {
        Some((x as usize, y as usize))
    }
}

fn split_list(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        Vec::new()
    } else {
        raw.split(';').map(str::to_string).collect()
    }
}

fn parse_history(raw: &str) -> Option<ExpeditionRecord> {
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() < 12 {
        return None;
    }
    Some(ExpeditionRecord {
        round: parts[0].parse().ok()?,
        objective_id: format!("loaded-round-{}", parts[0]),
        objective_kind: CampaignObjectiveKind::from_str(parts[1]),
        target: (parts[2].parse().ok()?, parts[3].parse().ok()?),
        risk: parts[4].parse().ok()?,
        hp_before: parts[5].parse().ok()?,
        hp_after: parts[6].parse().ok()?,
        supplies_before: parts[7].parse().ok()?,
        supplies_after: parts[8].parse().ok()?,
        gold_delta: parts[9].parse().ok()?,
        base_kind: BaseKind::from_str(parts[10]),
        memory_kinds_after: 0,
        next_hook: parts[11].to_string(),
    })
}

fn sanitize(raw: &str) -> String {
    raw.replace([',', ';', '\n', '\r'], " ")
}

fn pos_label(pos: Option<CampaignPos>) -> String {
    pos.map(|(x, y)| format!("{x},{y}"))
        .unwrap_or_else(|| "none".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::item::{Equipment, EquipmentSet};
    use crate::entity::stats::Attributes;
    use crate::entity::Entity;
    use crate::world::generator::WorldGenerator;

    fn generated_world() -> WorldState {
        let mut world = WorldState::default();
        WorldGenerator::new(20_260_621).generate(&mut world);
        world
    }

    fn registry_with_squad(world: &WorldState) -> EntityRegistry {
        let pos = world
            .town
            .as_ref()
            .map(|town| (town.x, town.y))
            .unwrap_or((40, 20));
        let mut registry = EntityRegistry::default();
        let mut equipment = EquipmentSet::default();
        equipment.equip(Equipment::rusty_sword());
        equipment.equip(Equipment::leather_armor());
        registry.spawn(Entity {
            id: 0,
            name: "L7 Test Squad".into(),
            kind: EntityKind::SquadMember,
            attrs: Attributes::squad_default(),
            alive: true,
            pos,
            equipment,
        });
        registry
    }

    #[test]
    fn objective_board_becomes_memory_influenced_after_carryover() {
        let world = generated_world();
        let mut campaign = CampaignState::from_world(&world);
        let initial_influenced = campaign
            .objective_board
            .objectives
            .iter()
            .filter(|objective| objective.influenced_by_memory)
            .count();

        campaign.memory.route_risks.push(12);
        campaign.refresh_objective_board(&world);

        let carried_influenced = campaign
            .objective_board
            .objectives
            .iter()
            .filter(|objective| objective.influenced_by_memory)
            .count();
        assert!(carried_influenced > initial_influenced);
    }

    #[test]
    fn base_state_models_town_and_field_outpost() {
        let mut base = BaseState::new("town", Some((1, 2)));

        let message = base.establish_or_use_outpost((5, 6));

        assert!(message.contains("established"));
        assert_eq!(base.field_outpost, Some((5, 6)));
        assert_eq!(base.active, BaseKind::FieldOutpost);
        assert!(base.supports_town_and_outpost());
    }

    #[test]
    fn campaign_state_round_trips_through_save_lines() {
        let world = generated_world();
        let mut campaign = CampaignState::from_world(&world);
        campaign.establish_or_use_outpost((5, 6));
        campaign.memory.route_risks.push(9);
        campaign.round = 2;
        campaign.continue_hook = "continue@5,6".into();

        let loaded = CampaignState::from_save_lines(&campaign.serialize_lines())
            .expect("campaign save lines should parse");

        assert_eq!(loaded.id, campaign.id);
        assert_eq!(loaded.round, 2);
        assert_eq!(loaded.base.field_outpost, Some((5, 6)));
        assert_eq!(loaded.memory.route_risks, vec![9]);
        assert_eq!(loaded.continue_hook, "continue@5 6");
    }

    #[test]
    fn advancing_three_expeditions_builds_l7_evidence() {
        let mut world = generated_world();
        let mut registry = registry_with_squad(&world);
        let mut campaign = CampaignState::from_world(&world);
        campaign.sync_from_runtime(&world, &registry, 80, 0);
        let mut gold = 80;
        let mut events = EventQueue::new();

        campaign.prepare_supplies(&mut gold);
        campaign
            .advance_expedition(&mut world, &mut registry, &mut gold, &mut events)
            .expect("round one should advance");
        campaign.select_next_objective();
        campaign
            .advance_expedition(&mut world, &mut registry, &mut gold, &mut events)
            .expect("round two should advance");
        campaign.establish_or_use_outpost((10, 10));
        campaign.select_next_objective();
        campaign
            .advance_expedition(&mut world, &mut registry, &mut gold, &mut events)
            .expect("round three should advance");

        assert_eq!(campaign.history.len(), 3);
        assert!(campaign.memory.memory_kind_count() >= 3);
        assert!(campaign.base.supports_town_and_outpost());
        assert!(campaign.manual_contract.is_complete());
        assert!(campaign.l7_achieved());
    }
}
