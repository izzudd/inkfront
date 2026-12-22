//! Mana flow, cooldowns and unit deployment for both sides.

use rand::Rng;

use crate::data::units::{def, stats_at, tier_index, UnitId};

use super::types::*;
use super::Battle;

impl Battle {
    pub(crate) fn step_mana(&mut self, dt: f32) {
        self.mana = (self.mana + self.mana_regen() * dt).min(self.mana_cap());
        self.enemy_mana = (self.enemy_mana + self.enemy_mana_regen * dt).min(self.enemy_mana_cap);
        for c in self.cooldowns.iter_mut() {
            if *c > 0.0 {
                *c -= dt;
            }
        }
        if self.global_lock > 0.0 {
            self.global_lock -= dt;
        }
        self.gold += TRICKLE_GOLD_PER_SEC * self.gold_mult * dt;
    }

    /// Spend mana to deploy a unit. Returns false (spending nothing) when the card
    /// is on cooldown, unaffordable, not in the loadout, or the unit cap is reached.
    pub fn try_spawn(&mut self, id: UnitId) -> bool {
        if self.outcome.is_some() || !self.cfg.loadout.contains(&id) {
            return false;
        }
        let idx = id.index();
        if self.global_lock > 0.0 || self.cooldowns[idx] > 0.0 {
            return false;
        }
        let cost = def(id).mana_cost as f32;
        if self.mana < cost {
            return false;
        }
        if self.alive_count(Team::Player) >= MAX_ALIVE_PLAYER {
            return false;
        }
        self.mana -= cost;
        let cd = (def(id).cooldown * self.cfg.cooldown_mult).max(0.1);
        self.cooldowns[idx] = cd;
        self.global_lock = GLOBAL_LOCK;
        let level = self.cfg.levels[idx].max(1);
        self.spawn_unit(Team::Player, id, level, 1.0, 1.0);
        self.stats.units_spawned += 1;
        true
    }

    /// Deploy an enemy unit if its mana, alive cap and stage rules allow it.
    pub(crate) fn enemy_try_spawn(&mut self, id: UnitId) -> bool {
        if self.outcome.is_some() {
            return false;
        }
        let cost = def(id).mana_cost as f32;
        if self.enemy_mana < cost {
            return false;
        }
        if self.alive_count(Team::Enemy) >= self.enemy_max_alive {
            return false;
        }
        self.enemy_mana -= cost;
        self.enemy_mana = self.enemy_mana.max(0.0);
        let hp_mult = self.enemy_hp_mult;
        let dmg_mult = self.enemy_dmg_mult;
        self.spawn_unit(Team::Enemy, id, 1, hp_mult, dmg_mult);
        true
    }

    pub(crate) fn spawn_unit(&mut self, team: Team, kind: UnitId, level: u8, hp_mult: f32, dmg_mult: f32) -> u32 {
        let s = stats_at(kind, level, hp_mult, dmg_mult);
        let lane = self.next_lane();
        let jitter: f32 = self.rng.gen_range(0.0..12.0);
        let x = match team {
            Team::Player => PLAYER_FRONT + 18.0 + jitter,
            Team::Enemy => ENEMY_FRONT - 18.0 - jitter,
        };
        let id = self.next_id();
        let unit = super::unit::Unit {
            id,
            team,
            kind,
            tier: tier_index(level) as u8,
            level,
            x,
            lane,
            hp: s.hp,
            max_hp: s.hp,
            dmg: s.dmg,
            atk_interval: s.atk_interval,
            range: s.range,
            speed: s.speed,
            splash: s.splash,
            tower_mult: s.tower_mult,
            attack: s.attack,
            flying: s.flying,
            atk_cd: 0.20,
            swing: 0.0,
            hit_flash: 0.0,
            dead: false,
            spawned_at: self.time,
            target: None,
            tower_target: false,
        };
        self.units.push(unit);
        self.events.push(SimEvent::Spawned { team, id, kind });
        id
    }

    /// True when a unit card is on the battlefield right now (any team).
    pub fn unit_count(&self, team: Team) -> usize {
        self.alive_count(team)
    }

    pub fn loadout_has(&self, id: UnitId) -> bool {
        self.cfg.loadout.contains(&id)
    }

    pub fn cooldown_fraction(&self, id: UnitId) -> f32 {
        let idx = id.index();
        let cd_max = (def(id).cooldown * self.cfg.cooldown_mult).max(0.1);
        (self.cooldowns[idx] / cd_max).clamp(0.0, 1.0)
    }

    pub fn card_affordable(&self, id: UnitId) -> bool {
        self.loadout_has(id) && self.mana >= def(id).mana_cost as f32 && self.cooldowns[id.index()] <= 0.0 && self.global_lock <= 0.0
    }
}
