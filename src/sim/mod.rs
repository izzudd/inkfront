//! Battle simulation. Pure logic: no engine, no platform, no rendering imports.
//!
//! Coordinates: `x` is the lane axis (0..1280, player tower left, enemy tower right).
//! `h` on projectiles is height above the lane in px (renderer maps it to screen y).

pub mod ai;
pub mod bot;
pub mod bow;
pub mod combat;
pub mod duel;
pub mod projectile;
pub mod spawn;
pub mod types;
pub mod unit;

pub use types::*;
pub use unit::*;

use rand::rngs::SmallRng;
use rand::SeedableRng;

use crate::data::profile::Profile;
use crate::data::stages::{self, Tempo};
use crate::data::units::{def, UnitId, UNIT_COUNT};
use crate::data::upgrades::{self, statue_cost, statue_cap_mult, statue_regen_mult};
use ai::EnemyAI;
use bow::Bow;

#[derive(Clone, Debug)]
pub struct BattleConfig {
    pub stage: u32,
    /// Cards available in this battle (1..=6).
    pub loadout: Vec<UnitId>,
    /// Player unit levels by UnitId index (0 = not owned; treated as 1).
    pub levels: [u8; UNIT_COUNT],
    /// Base mana cap after Mana Max meta level.
    pub mana_cap: f32,
    /// Base mana regen after Mana Regen meta level.
    pub mana_regen: f32,
    pub gold_mult: f32,
    pub cooldown_mult: f32,
    pub player_tower_hp: f32,
    pub bow_power: u8,
    pub bow_speed: u8,
    pub bow_range: u8,
    pub bow_manual: bool,
    pub bow_angle: f32,
    pub seed: u64,
    /// When set, both sides play by identical rules: same mana, same card costs and
    /// cooldowns, stage scaling off and no bow. Used by the bot-vs-bot balance tools.
    pub duel: Option<DuelCfg>,
}

/// Rules override for a symmetric bot-vs-bot duel.
#[derive(Clone, Debug)]
pub struct DuelCfg {
    /// Hit points of both towers.
    pub tower_hp: f32,
    /// Cards the opposing side may deploy.
    pub enemy_deck: Vec<UnitId>,
}

impl BattleConfig {
    pub fn from_profile(p: &Profile, stage: u32) -> BattleConfig {
        BattleConfig {
            stage,
            loadout: p.loadout_units(),
            levels: p.unit_levels,
            mana_cap: upgrades::BASE_MANA_CAP * p.mana_cap_mult(),
            mana_regen: upgrades::BASE_MANA_REGEN * p.mana_regen_mult(),
            gold_mult: p.gold_mult(),
            cooldown_mult: p.cooldown_mult(),
            player_tower_hp: upgrades::castle_hp(p.meta_level(upgrades::MetaId::CastleHp)),
            bow_power: p.meta_level(upgrades::MetaId::BowPower),
            bow_speed: p.meta_level(upgrades::MetaId::BowSpeed),
            bow_range: p.meta_level(upgrades::MetaId::BowRange),
            bow_manual: !p.settings.auto_aim,
            bow_angle: p.settings.manual_angle,
            seed: 0,
            duel: None,
        }
    }

    /// A neutral config used by tests and the bot: warrior-only, no upgrades.
    pub fn for_stage(stage: u32) -> BattleConfig {
        let mut levels = [0u8; UNIT_COUNT];
        levels[UnitId::Warrior.index()] = 1;
        BattleConfig {
            stage,
            loadout: vec![UnitId::Warrior],
            levels,
            mana_cap: upgrades::BASE_MANA_CAP,
            mana_regen: upgrades::BASE_MANA_REGEN,
            gold_mult: 1.0,
            cooldown_mult: 1.0,
            player_tower_hp: upgrades::BASE_CASTLE_HP,
            bow_power: 0,
            bow_speed: 0,
            bow_range: 0,
            bow_manual: false,
            bow_angle: 45.0,
            seed: 0,
            duel: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Tower {
    pub hp: f32,
    pub max_hp: f32,
}

pub struct Battle {
    pub cfg: BattleConfig,
    pub stage: u32,
    pub tempo: Tempo,
    pub time: f32,
    pub rng: SmallRng,

    pub mana: f32,
    pub mana_cap_base: f32,
    pub mana_regen_base: f32,
    pub statue_level: u8,
    pub cooldowns: [f32; UNIT_COUNT],
    pub global_lock: f32,
    /// Per-card cooldowns for the opposing side; only used in duel mode.
    pub enemy_cooldowns: [f32; UNIT_COUNT],
    pub enemy_global_lock: f32,

    /// Index 0 = player tower, index 1 = enemy tower (`team_idx`).
    pub towers: [Tower; 2],

    pub units: Vec<Unit>,
    pub shots: Vec<Shot>,
    pub arrows: Vec<Arrow>,
    pub bow: Bow,

    pub ai: EnemyAI,
    pub enemy_mana: f32,
    pub enemy_mana_cap: f32,
    pub enemy_mana_regen: f32,
    pub enemy_hp_mult: f32,
    pub enemy_dmg_mult: f32,
    pub enemy_max_alive: usize,
    /// Enemy damage ramp that kicks in after FRENZY_START (1.0 until then).
    pub frenzy: f32,

    pub gold: f32,
    pub gold_mult: f32,
    pub kills: u32,
    pub outcome: Option<Outcome>,
    pub events: Vec<SimEvent>,
    pub stats: BattleStats,

    next_id: u32,
    lane_counter: u32,
}

pub fn team_idx(team: Team) -> usize {
    match team {
        Team::Player => 0,
        Team::Enemy => 1,
    }
}

pub fn tower_front(team: Team) -> f32 {
    match team {
        // The player's own tower front is on its right side; enemy tower front is on its left.
        Team::Player => PLAYER_FRONT,
        Team::Enemy => ENEMY_FRONT,
    }
}

impl Battle {
    pub fn new(cfg: BattleConfig) -> Battle {
        let stage = cfg.stage.max(1);
        let seed = if cfg.seed == 0 { stage as u64 * 7919 + 0x51ED } else { cfg.seed };
        let tempo = stages::tempo(stage);
        let duel = cfg.duel.is_some();
        let enemy_cap = if duel { cfg.mana_cap } else { stages::enemy_mana_cap(stage) };
        let enemy_regen = if duel { cfg.mana_regen } else { stages::enemy_mana_regen(stage) };
        let player_tower = Tower { hp: cfg.player_tower_hp, max_hp: cfg.player_tower_hp };
        let e_tower_hp = match &cfg.duel {
            Some(d) => d.tower_hp,
            None => stages::enemy_tower_hp(stage),
        };
        let enemy_tower = Tower { hp: e_tower_hp, max_hp: e_tower_hp };
        let bow = Bow::new(&cfg);
        let ai = EnemyAI::new(stage, tempo, stages::enemy_roster(stage));
        let mana_cap_base = cfg.mana_cap;
        let mana_regen_base = cfg.mana_regen;
        let gold_mult = cfg.gold_mult;
        let mut b = Battle {
            cfg,
            stage,
            tempo,
            time: 0.0,
            rng: SmallRng::seed_from_u64(seed),
            mana: mana_cap_base * upgrades::START_MANA_FRACTION,
            mana_cap_base,
            mana_regen_base,
            statue_level: 0,
            cooldowns: [0.0; UNIT_COUNT],
            global_lock: 0.0,
            enemy_cooldowns: [0.0; UNIT_COUNT],
            enemy_global_lock: 0.0,
            towers: [player_tower, enemy_tower],
            units: Vec::new(),
            shots: Vec::new(),
            arrows: Vec::new(),
            bow,
            ai,
            enemy_mana: enemy_cap * if duel { upgrades::START_MANA_FRACTION } else { 0.5 },
            enemy_mana_cap: enemy_cap,
            enemy_mana_regen: enemy_regen,
            enemy_hp_mult: if duel { 1.0 } else { stages::enemy_hp_mult(stage) },
            enemy_dmg_mult: if duel { 1.0 } else { stages::enemy_dmg_mult(stage) },
            enemy_max_alive: if duel { MAX_ALIVE_PLAYER } else { stages::enemy_max_alive(stage) },
            frenzy: 1.0,
            gold: 0.0,
            gold_mult,
            kills: 0,
            outcome: None,
            events: Vec::new(),
            stats: BattleStats::default(),
            next_id: 1,
            lane_counter: stage as u32,
        };
        b.bow.cd = 0.4;
        b
    }

    // ------------------------------------------------------------ accessors

    pub fn mana_cap(&self) -> f32 {
        self.mana_cap_base * statue_cap_mult(self.statue_level)
    }

    pub fn mana_regen(&self) -> f32 {
        self.mana_regen_base * statue_regen_mult(self.statue_level)
    }

    pub fn tower(&self, team: Team) -> &Tower {
        &self.towers[team_idx(team)]
    }

    pub fn tower_hp(&self, team: Team) -> f32 {
        self.towers[team_idx(team)].hp
    }

    pub fn tower_max_hp(&self, team: Team) -> f32 {
        self.towers[team_idx(team)].max_hp
    }

    pub fn alive_count(&self, team: Team) -> usize {
        self.units.iter().filter(|u| u.team == team && !u.dead).count()
    }

    pub fn kills(&self) -> u32 {
        self.kills
    }

    pub fn gold_earned(&self) -> u32 {
        self.gold.floor() as u32
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    pub fn take_events(&mut self) -> Vec<SimEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn drain_events(&mut self) -> impl Iterator<Item = SimEvent> + '_ {
        self.events.drain(..)
    }

    /// Card state for the HUD: (affordable, cooldown fraction remaining 0..1, unlocked-for-this-battle).
    pub fn card_state(&self, id: UnitId) -> (bool, f32) {
        let idx = id.index();
        let def = def(id);
        let in_loadout = self.cfg.loadout.contains(&id);
        let cd_max = (def.cooldown * self.cfg.cooldown_mult).max(0.1);
        let frac = (self.cooldowns[idx] / cd_max).clamp(0.0, 1.0);
        let ok = in_loadout && self.cooldowns[idx] <= 0.0 && self.global_lock <= 0.0 && self.mana >= def.mana_cost as f32;
        (ok, frac)
    }

    // ------------------------------------------------------------ per-tick driver

    /// Advance by `dt` seconds of game time, split into fixed 1/60 ticks.
    pub fn advance(&mut self, dt: f32) {
        let mut remaining = dt.clamp(0.0, 0.25);
        while remaining > 0.0 {
            let step = remaining.min(MAX_STEP);
            self.step(step);
            remaining -= step;
        }
    }

    /// Run `seconds` of game time (tests, bot).
    pub fn simulate(&mut self, seconds: f32) {
        let mut t = 0.0;
        while t < seconds && self.outcome.is_none() {
            self.step(MAX_STEP);
            t += MAX_STEP;
        }
    }

    /// One simulation tick of at most `dt` seconds (speeds above 1x are handled by
    /// calling this multiple times, so behaviour stays deterministic).
    pub fn step(&mut self, dt: f32) {
        // Visual timers keep decaying after the battle ends.
        for u in self.units.iter_mut() {
            if u.swing > 0.0 {
                u.swing = (u.swing - dt).max(0.0);
            }
            if u.hit_flash > 0.0 {
                u.hit_flash = (u.hit_flash - dt).max(0.0);
            }
        }
        self.bow.cd = (self.bow.cd - dt).max(0.0);
        if self.outcome.is_some() {
            self.step_shots(dt);
            self.step_arrows(dt);
            self.units.retain(|u| !u.dead);
            return;
        }
        self.time += dt;
        let duel = self.cfg.duel.is_some();
        if !duel && self.time > stages::FRENZY_START {
            if self.frenzy <= 1.0 {
                self.events.push(SimEvent::FrenzyStarted);
            }
            self.frenzy = 1.0 + (self.time - stages::FRENZY_START) * stages::FRENZY_RAMP_PER_SEC;
        }
        self.step_mana(dt);
        if !duel {
            self.step_bow();
            {
                // EnemyAI is taken out so it can hold `&mut Battle` while deciding.
                let mut ai = std::mem::take(&mut self.ai);
                ai.step(self, dt);
                self.ai = ai;
            }
        }
        self.step_units(dt);
        self.step_status(dt);
        self.step_shots(dt);
        self.step_arrows(dt);
        self.units.retain(|u| !u.dead);
    }

    // ------------------------------------------------------------ player commands

    /// Buy the next Mana Statue level with mana. Returns false if maxed or unaffordable.
    pub fn try_upgrade_statue(&mut self) -> bool {
        if self.outcome.is_some() {
            return false;
        }
        let Some(cost) = statue_cost(self.statue_level) else {
            return false;
        };
        if self.mana < cost as f32 {
            return false;
        }
        self.mana -= cost as f32;
        self.statue_level += 1;
        self.mana = self.mana.min(self.mana_cap());
        self.events.push(SimEvent::StatueUpgraded { level: self.statue_level });
        true
    }

    pub fn next_statue_cost(&self) -> Option<u32> {
        statue_cost(self.statue_level)
    }

    pub fn set_bow_manual(&mut self, manual: bool) {
        self.bow.manual = manual;
    }

    pub fn set_bow_angle(&mut self, deg: f32) {
        self.bow.angle_deg = deg.clamp(15.0, 70.0);
        self.cfg.bow_angle = self.bow.angle_deg;
        self.bow.manual = true;
    }

    /// Run the simulation at high speed without events piling up (ReferenceBot).
    pub fn simulate_until_end(&mut self, max_seconds: f32) {
        let mut t = 0.0;
        while self.outcome.is_none() && t < max_seconds {
            self.step(MAX_STEP);
            t += MAX_STEP;
            if self.events.len() > 2048 {
                self.events.clear();
            }
        }
    }

    // ------------------------------------------------------------ internals shared across submodules

    pub(crate) fn next_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub(crate) fn next_lane(&mut self) -> u8 {
        let l = (self.lane_counter % LANES as u32) as u8;
        self.lane_counter = self.lane_counter.wrapping_add(1);
        l
    }

    pub(crate) fn unit_index(&self, id: u32) -> Option<usize> {
        self.units.iter().position(|u| u.id == id && !u.dead)
    }
}

impl std::fmt::Debug for Battle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Battle")
            .field("stage", &self.stage)
            .field("time", &self.time)
            .field("mana", &self.mana)
            .field("units", &self.units.len())
            .field("player_hp", &self.towers[0].hp)
            .field("enemy_hp", &self.towers[1].hp)
            .field("outcome", &self.outcome)
            .finish()
    }
}
