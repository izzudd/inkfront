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
        for c in self.enemy_cooldowns.iter_mut() {
            if *c > 0.0 {
                *c -= dt;
            }
        }
        if self.global_lock > 0.0 {
            self.global_lock -= dt;
        }
        if self.enemy_global_lock > 0.0 {
            self.enemy_global_lock -= dt;
        }
        self.gold += TRICKLE_GOLD_PER_SEC * self.gold_mult * dt;
    }

    /// Mana currently available to a side.
    pub fn mana_of(&self, team: Team) -> f32 {
        match team {
            Team::Player => self.mana,
            Team::Enemy => self.enemy_mana,
        }
    }

    /// True when `team` could deploy `id` right now (card in deck, off cooldown, paid for).
    pub fn affordable_for(&self, team: Team, id: UnitId) -> bool {
        let idx = id.index();
        let (cd, lock) = match team {
            Team::Player => (self.cooldowns[idx], self.global_lock),
            Team::Enemy => (self.enemy_cooldowns[idx], self.enemy_global_lock),
        };
        cd <= 0.0 && lock <= 0.0 && self.mana_of(team) >= def(id).mana_cost as f32
    }

    /// Living units of one class on a side.
    pub fn alive_of(&self, team: Team, id: UnitId) -> usize {
        self.units.iter().filter(|u| u.team == team && !u.dead && u.kind == id).count()
    }

    /// Spend mana to deploy a unit. Returns false (spending nothing) when the card
    /// is on cooldown, unaffordable, not in the loadout, or the unit cap is reached.
    pub fn try_spawn(&mut self, id: UnitId) -> bool {
        self.try_spawn_for(Team::Player, id)
    }

    /// Symmetric deployment for either side. The player uses the profile loadout and
    /// its own cooldowns; in duel mode the opposing side plays by exactly the same
    /// rules, with its deck from `DuelCfg::enemy_deck`.
    pub fn try_spawn_for(&mut self, team: Team, id: UnitId) -> bool {
        if self.outcome.is_some() {
            return false;
        }
        let allowed = match team {
            Team::Player => self.cfg.loadout.contains(&id),
            Team::Enemy => self.cfg.duel.as_ref().is_some_and(|d| d.enemy_deck.contains(&id)),
        };
        if !allowed {
            return false;
        }
        let idx = id.index();
        let (cd_left, lock_left) = match team {
            Team::Player => (self.cooldowns[idx], self.global_lock),
            Team::Enemy => (self.enemy_cooldowns[idx], self.enemy_global_lock),
        };
        if lock_left > 0.0 || cd_left > 0.0 {
            return false;
        }
        let cost = def(id).mana_cost as f32;
        if self.mana_of(team) < cost {
            return false;
        }
        let alive_cap = match team {
            Team::Player => MAX_ALIVE_PLAYER,
            Team::Enemy => self.enemy_max_alive,
        };
        if self.alive_count(team) >= alive_cap {
            return false;
        }
        let cd = (def(id).cooldown * self.cfg.cooldown_mult).max(0.1);
        match team {
            Team::Player => {
                self.mana -= cost;
                self.cooldowns[idx] = cd;
                self.global_lock = GLOBAL_LOCK;
            }
            Team::Enemy => {
                self.enemy_mana -= cost;
                self.enemy_cooldowns[idx] = cd;
                self.enemy_global_lock = GLOBAL_LOCK;
            }
        }
        let level = self.cfg.levels[idx].max(1);
        let (hp_mult, dmg_mult) = match team {
            Team::Player => (1.0, 1.0),
            Team::Enemy => (self.enemy_hp_mult, self.enemy_dmg_mult),
        };
        self.spawn_unit(team, id, level, hp_mult, dmg_mult);
        if team == Team::Player {
            self.stats.units_spawned += 1;
        }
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
            min_range: s.min_range,
            speed: s.speed,
            splash: s.splash,
            tower_mult: s.tower_mult,
            attack: s.attack,
            flying: s.flying,
            can_hit_air: s.can_hit_air,
            can_hit_ground: s.can_hit_ground,
            raider: s.raider,
            effect: s.effect,
            pierce: s.pierce,
            armor: s.armor,
            defense: s.defense,
            evasion: s.evasion,
            crit_chance: s.crit_chance,
            armor_pierce: s.armor_pierce,
            true_strike: s.true_strike,
            heal_amt: s.heal_amt,
            burn_t: 0.0,
            burn_dps: 0.0,
            chill_t: 0.0,
            chill_pct: 0.0,
            atk_cd: 0.20,
            swing: 0.0,
            hit_flash: 0.0,
            walk_dist: 0.0,
            is_moving: false,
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
