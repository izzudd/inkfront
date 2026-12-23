//! Targeting, attacks, damage application, deaths and tower destruction.

use rand::Rng;

use crate::data::units::{gold_value, mana_value, AttackKind, Effect, UnitId};

use super::types::*;
use super::{team_idx, tower_front, Battle};

/// Combat modifiers carried from an attacker (melee or projectile) to impact.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HitMeta {
    pub attacker_kind: UnitId,
    pub crit_chance: f32,
    pub armor_pierce: bool,
    pub true_strike: bool,
}

impl Battle {
    pub(crate) fn step_units(&mut self, dt: f32) {
        let n = self.units.len();
        for i in 0..n {
            if self.units[i].dead {
                continue;
            }
            self.units[i].atk_cd = (self.units[i].atk_cd - dt).max(0.0);
            let team = self.units[i].team;
            let x = self.units[i].x;
            let range = self.units[i].range;
            let chill = if self.units[i].chill_t > 0.0 { self.units[i].chill_pct } else { 0.0 };
            let speed = self.units[i].speed * (1.0 - chill).max(0.15);
            let ready = self.units[i].atk_cd <= 0.0;

            // Raiders ignore the front line: if a ranged enemy is within reach they run
            // (or keep hitting) it even while melee units are chewing on them.
            if let Some((tx, tid)) = self.raider_chase(i, range) {
                self.units[i].target = Some(tid);
                self.units[i].tower_target = false;
                let gap = (tx - x).abs() - range * 0.85;
                if gap > 0.0 {
                    let step = (speed * dt).min(gap);
                    self.units[i].x = (x + (tx - x).signum() * step).clamp(PLAYER_FRONT, ENEMY_FRONT);
                    self.units[i].walk_dist += step;
                    self.units[i].is_moving = true;
                } else {
                    self.units[i].is_moving = false;
                    if ready {
                        self.perform_attack(i, Some(tid), false);
                    }
                }
                continue;
            }
            let target = self.nearest_enemy(i, range);
            if let Some(tid) = target {
                self.units[i].target = Some(tid);
                self.units[i].tower_target = false;
                self.units[i].is_moving = false;
                if ready {
                    self.perform_attack(i, Some(tid), false);
                }
            } else {
                let front = tower_front(team.opponent());
                let dist = (front - x) * team.dir();
                if dist <= range {
                    self.units[i].target = None;
                    self.units[i].tower_target = true;
                    self.units[i].is_moving = false;
                    if ready {
                        self.perform_attack(i, None, true);
                    }
                } else {
                    self.units[i].target = None;
                    self.units[i].tower_target = false;
                    let step = (speed * dt).min(dist);
                    self.units[i].x = (x + team.dir() * step).clamp(PLAYER_FRONT, ENEMY_FRONT);
                    self.units[i].walk_dist += step;
                    self.units[i].is_moving = true;
                }
            }
        }
    }

    #[inline]
    fn can_target(attacker: &super::unit::Unit, victim: &super::unit::Unit) -> bool {
        (victim.flying && attacker.can_hit_air) || (!victim.flying && attacker.can_hit_ground)
    }

    /// Raiders (Ninja, Angel) skip past the front line to reach enemy ranged units within
    /// a look-ahead distance. Returns the target's x and id.
    fn raider_chase(&self, i: usize, range: f32) -> Option<(f32, u32)> {
        let me = &self.units[i];
        if !me.raider {
            return None;
        }
        let opp = me.team.opponent();
        let reach = range + RAIDER_DIVE_REACH;
        let mut best: Option<(f32, u32, f32)> = None;
        for u in self.units.iter() {
            if u.team != opp || u.dead || u.range < 90.0 || !Self::can_target(me, u) {
                continue;
            }
            let d = (u.x - me.x).abs();
            if d >= me.min_range && d <= reach && best.map_or(true, |(bd, _, _)| d < bd) {
                best = Some((d, u.id, u.x));
            }
        }
        best.map(|(_, id, x)| (x, id))
    }

    /// Nearest living opponent within `[min_range, range]` that this unit can target.
    pub(crate) fn nearest_enemy(&self, i: usize, range: f32) -> Option<u32> {
        let me = &self.units[i];
        let opp = me.team.opponent();
        let min_r = me.min_range;
        let mut best: Option<(f32, u32)> = None;
        for u in self.units.iter() {
            if u.team != opp || u.dead || !Self::can_target(me, u) {
                continue;
            }
            let d = (u.x - me.x).abs();
            if d >= min_r && d <= range && best.map_or(true, |(bd, _)| d < bd) {
                best = Some((d, u.id));
            }
        }
        best.map(|(_, id)| id)
    }

    pub(crate) fn perform_attack(&mut self, i: usize, target: Option<u32>, tower: bool) {
        let team = self.units[i].team;
        let dmg = self.units[i].dmg;
        let attack = self.units[i].attack;
        let splash = self.units[i].splash;
        let tower_mult = self.units[i].tower_mult;
        // Chilled units swing slower.
        let chill = if self.units[i].chill_t > 0.0 { self.units[i].chill_pct } else { 0.0 };
        let interval = self.units[i].atk_interval / (1.0 - chill).max(0.3);
        let x = self.units[i].x;
        let lane = self.units[i].lane;
        let alt = self.units[i].altitude();
        let can_hit_air = self.units[i].can_hit_air;
        let can_hit_ground = self.units[i].can_hit_ground;
        let effect = self.units[i].effect;
        let pierce = self.units[i].pierce;
        let heal_amt = self.units[i].heal_amt;
        let meta = HitMeta {
            attacker_kind: self.units[i].kind,
            crit_chance: self.units[i].crit_chance,
            armor_pierce: self.units[i].armor_pierce,
            true_strike: self.units[i].true_strike,
        };
        let dir = team.dir();
        self.units[i].swing = 0.26;
        self.units[i].atk_cd = interval;

        // Heal an injured nearby ally (or self) on attack (White/Sky Angel, Shield Knight).
        if heal_amt > 0.0 {
            self.try_heal_ally(team, x, heal_amt);
        }

        match attack {
            AttackKind::Melee => {
                self.events.push(SimEvent::MeleeSlash {
                    x: x + dir * 18.0,
                    lane,
                    altitude: alt,
                    dir,
                    heavy: dmg >= 18.0 || splash > 0.0,
                });
                if tower {
                    self.damage_tower(team.opponent(), dmg * tower_mult, DamageSource::Unit);
                } else if let Some(tid) = target {
                    if splash > 0.0 {
                        if let Some(ti) = self.unit_index(tid) {
                            let tx = self.units[ti].x;
                            self.splash_with_meta(team, tx, splash, dmg, effect, dir, can_hit_air, can_hit_ground, meta);
                        }
                    } else if let Some(ti) = self.unit_index(tid) {
                        self.damage_unit_with_meta(ti, dmg, DamageSource::Unit, meta, true);
                        if effect.is_some() {
                            self.apply_effect_to_id(tid, effect, dir);
                        }
                    }
                }
            }
            _ => {
                let (tx, th) = if tower {
                    (tower_front(team.opponent()), 36.0)
                } else {
                    match target.and_then(|t| self.unit_index(t)) {
                        Some(ti) => (self.units[ti].x, self.units[ti].altitude() + 26.0),
                        None => return,
                    }
                };
                if matches!(attack, AttackKind::Bullet) {
                    self.events.push(SimEvent::MuzzleFlash {
                        x: x + dir * 24.0,
                        h: alt + 30.0,
                        dir,
                    });
                }
                self.launch_shot(team, attack, x, alt, target, tower, tx, th, dmg, splash, tower_mult, effect, pierce, can_hit_air, can_hit_ground, meta);
            }
        }
    }

    fn try_heal_ally(&mut self, team: Team, x: f32, amount: f32) {
        let mut best: Option<(f32, usize)> = None;
        for (idx, u) in self.units.iter().enumerate() {
            if u.team != team || u.dead || u.hp >= u.max_hp - 0.5 || (u.x - x).abs() > 165.0 {
                continue;
            }
            let frac = u.hp / u.max_hp;
            if best.map_or(true, |(bf, _)| frac < bf) {
                best = Some((frac, idx));
            }
        }
        if let Some((_, idx)) = best {
            let u = &mut self.units[idx];
            let healed = amount.min(u.max_hp - u.hp);
            u.hp += healed;
            let hx = u.x;
            let hlane = u.lane;
            let halt = u.altitude();
            if healed >= 1.0 {
                self.events.push(SimEvent::Heal { x: hx, lane: hlane, altitude: halt, amount: healed });
            }
        }
    }

    // ------------------------------------------------------------ status effects

    /// Burn damage over time and chill countdown.
    pub(crate) fn step_status(&mut self, dt: f32) {
        for i in 0..self.units.len() {
            if self.units[i].dead {
                continue;
            }
            let mut tick = 0.0;
            if self.units[i].burn_t > 0.0 {
                let step = dt.min(self.units[i].burn_t);
                tick = self.units[i].burn_dps * step;
                self.units[i].burn_t -= dt;
                if self.units[i].burn_t <= 0.0 {
                    self.units[i].burn_dps = 0.0;
                }
            }
            if self.units[i].chill_t > 0.0 {
                self.units[i].chill_t -= dt;
                if self.units[i].chill_t <= 0.0 {
                    self.units[i].chill_pct = 0.0;
                }
            }
            if tick > 0.0 {
                self.damage_unit_inner(i, tick, DamageSource::Burn, false);
            }
        }
    }

    /// Put a status effect on a unit (attacker direction `dir` = +1 for the player side).
    pub(crate) fn apply_effect_idx(&mut self, idx: usize, effect: Effect, dir: f32) {
        if idx >= self.units.len() || self.units[idx].dead {
            return;
        }
        match effect {
            Effect::None => {}
            Effect::Burn { dps, secs } => {
                let u = &mut self.units[idx];
                u.burn_dps = u.burn_dps.max(dps);
                u.burn_t = u.burn_t.max(secs);
            }
            Effect::Chill { pct, secs } => {
                let u = &mut self.units[idx];
                u.chill_pct = u.chill_pct.max(pct);
                u.chill_t = u.chill_t.max(secs);
            }
            Effect::Knock { px } => {
                let u = &mut self.units[idx];
                let mult = if u.flying { 2.0 } else { 1.0 };
                u.x = (u.x + dir * px * mult).clamp(PLAYER_FRONT, ENEMY_FRONT);
            }
        }
    }

    pub(crate) fn apply_effect_to_id(&mut self, id: u32, effect: Effect, dir: f32) {
        if let Some(i) = self.unit_index(id) {
            self.apply_effect_idx(i, effect, dir);
        }
    }

    /// Splash damage that respects air/ground targeting and carries status effects.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn splash_with_effect(
        &mut self,
        attacker_team: Team,
        x: f32,
        radius: f32,
        amount: f32,
        effect: Effect,
        dir: f32,
        can_hit_air: bool,
        can_hit_ground: bool,
    ) {
        let meta = HitMeta { attacker_kind: UnitId::Cannon, crit_chance: 0.0, armor_pierce: false, true_strike: true };
        self.splash_with_meta(attacker_team, x, radius, amount, effect, dir, can_hit_air, can_hit_ground, meta);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn splash_with_meta(
        &mut self,
        attacker_team: Team,
        x: f32,
        radius: f32,
        amount: f32,
        effect: Effect,
        dir: f32,
        can_hit_air: bool,
        can_hit_ground: bool,
        meta: HitMeta,
    ) {
        let opp = attacker_team.opponent();
        let victims: Vec<usize> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| {
                let domain_ok = (u.flying && can_hit_air) || (!u.flying && can_hit_ground);
                u.team == opp && !u.dead && domain_ok && (u.x - x).abs() <= radius
            })
            .map(|(i, _)| i)
            .collect();
        for i in victims {
            self.damage_unit_with_meta(i, amount, DamageSource::Unit, meta, true);
            if effect.is_some() {
                self.apply_effect_idx(i, effect, dir);
            }
        }
    }

    // ------------------------------------------------------------ damage

    pub(crate) fn damage_unit_by_id(&mut self, id: u32, amount: f32, src: DamageSource) {
        if let Some(i) = self.unit_index(id) {
            self.damage_unit(i, amount, src);
        }
    }

    pub(crate) fn damage_unit_by_id_with_meta(&mut self, id: u32, amount: f32, src: DamageSource, meta: HitMeta) {
        if let Some(i) = self.unit_index(id) {
            self.damage_unit_with_meta(i, amount, src, meta, true);
        }
    }

    pub(crate) fn damage_unit(&mut self, idx: usize, amount: f32, src: DamageSource) {
        self.damage_unit_inner(idx, amount, src, true);
    }

    pub(crate) fn damage_unit_with_meta(&mut self, idx: usize, mut amount: f32, src: DamageSource, meta: HitMeta, emit_hit: bool) {
        if idx >= self.units.len() || self.units[idx].dead || amount <= 0.0 {
            return;
        }
        let mut is_crit = false;
        if src == DamageSource::Unit {
            // 1. Dodge / Miss check (bypassed by true_strike).
            let ev = self.units[idx].evasion;
            if !meta.true_strike && ev > 0.0 && self.rng.gen::<f32>() < ev {
                let x = self.units[idx].x;
                let lane = self.units[idx].lane;
                let alt = self.units[idx].altitude();
                self.events.push(SimEvent::Miss { x, lane, altitude: alt });
                return;
            }
            // 2. Critical hit check (with matchup bonus crits!).
            let bonus_crit = match meta.attacker_kind {
                UnitId::Ninja if self.units[idx].range >= 90.0 => 0.30,
                UnitId::Gunner if self.units[idx].flying => 0.30,
                UnitId::Cannon if self.units[idx].armor >= 3.0 || self.units[idx].defense >= 0.15 => 0.25,
                _ => 0.0,
            };
            let crit_c = (meta.crit_chance + bonus_crit).clamp(0.0, 0.85);
            if crit_c > 0.0 && self.rng.gen::<f32>() < crit_c {
                amount *= 1.65;
                is_crit = true;
            }
            // 3. Armor & Defense reduction (bypassed by armor_pierce / magic / acid).
            if !meta.armor_pierce {
                let def_pct = self.units[idx].defense.clamp(0.0, 0.60);
                let armor_flat = self.units[idx].armor;
                amount = (amount * (1.0 - def_pct) - armor_flat).max(1.0);
            }
        }
        let x = self.units[idx].x;
        let lane = self.units[idx].lane;
        let alt = self.units[idx].altitude();
        if is_crit {
            self.events.push(SimEvent::Crit { x, lane, altitude: alt, amount });
        }
        self.damage_unit_inner(idx, amount, src, emit_hit && !is_crit);
    }

    pub(crate) fn damage_unit_inner(&mut self, idx: usize, amount: f32, src: DamageSource, emit_hit: bool) {
        if idx >= self.units.len() || self.units[idx].dead || amount <= 0.0 {
            return;
        }
        let u = &mut self.units[idx];
        // Frenzied Color Tribe hits harder against player units.
        let amount = if u.team == Team::Player { amount * self.frenzy } else { amount };
        u.hp -= amount;
        u.hit_flash = 0.12;
        let team = u.team;
        let kind = u.kind;
        let lane = u.lane;
        let x = u.x;
        let heavy = amount >= 30.0;
        if team == Team::Player {
            self.stats.damage_taken += amount;
        }
        if team == Team::Enemy {
            match src {
                DamageSource::Bow => {
                    self.stats.bow_damage += amount;
                    self.stats.bow_hits += 1;
                }
                DamageSource::Unit | DamageSource::Burn => self.stats.unit_damage += amount,
            }
        }
        if emit_hit {
            self.events.push(SimEvent::Hit { x, lane, amount, heavy });
        }
        if self.units[idx].hp <= 0.0 {
            self.units[idx].hp = 0.0;
            self.units[idx].dead = true;
            let gold = if team == Team::Enemy {
                let g = gold_value(kind, self.stage, self.gold_mult);
                self.gold += g as f32;
                self.kills += 1;
                self.stats.kills += 1;
                g
            } else {
                0
            };
            // Mana on kill!
            let mp = mana_value(kind);
            if team == Team::Enemy {
                let cap = self.mana_cap();
                self.mana = (self.mana + mp as f32).min(cap);
                self.events.push(SimEvent::ManaGain { x, lane, amount: mp });
            } else if self.cfg.duel.is_some() {
                self.enemy_mana = (self.enemy_mana + mp as f32).min(self.enemy_mana_cap);
            }
            self.events.push(SimEvent::Died { team, id: self.units[idx].id, kind, x, lane, gold });
        }
    }

    pub(crate) fn splash_damage(&mut self, attacker_team: Team, x: f32, radius: f32, amount: f32, src: DamageSource) {
        let opp = attacker_team.opponent();
        let victims: Vec<usize> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.team == opp && !u.dead && (u.x - x).abs() <= radius)
            .map(|(i, _)| i)
            .collect();
        for i in victims {
            self.damage_unit(i, amount, src);
        }
    }

    pub(crate) fn damage_tower(&mut self, victim: Team, amount: f32, src: DamageSource) {
        if self.outcome.is_some() || amount <= 0.0 {
            return;
        }
        let idx = team_idx(victim);
        let amount = if victim == Team::Player { amount * self.frenzy } else { amount };
        self.towers[idx].hp = (self.towers[idx].hp - amount).max(0.0);
        if victim == Team::Enemy && src == DamageSource::Unit {
            self.stats.tower_damage += amount;
        }
        self.events.push(SimEvent::TowerHit { team: victim, amount, heavy: amount >= 40.0 });
        if self.towers[idx].hp <= 0.0 {
            let o = match victim {
                Team::Enemy => Outcome::Victory,
                Team::Player => Outcome::Defeat,
            };
            self.outcome = Some(o);
            self.events.push(SimEvent::Outcome(o));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::units::UnitId;
    use crate::sim::BattleConfig;

    fn cfg() -> BattleConfig {
        BattleConfig::for_stage(1)
    }

    #[test]
    fn ground_melee_ignores_flying_units() {
        let mut b = Battle::new(cfg());
        let w_id = b.spawn_unit(Team::Player, UnitId::Warrior, 1, 1.0, 1.0);
        let a_id = b.spawn_unit(Team::Enemy, UnitId::Angel, 1, 1.0, 1.0);
        let w_idx = b.units.iter().position(|u| u.id == w_id).unwrap();
        let a_idx = b.units.iter().position(|u| u.id == a_id).unwrap();
        b.units[w_idx].x = 500.0;
        b.units[a_idx].x = 510.0;
        assert_eq!(b.nearest_enemy(w_idx, b.units[w_idx].range), None);
        assert_eq!(b.nearest_enemy(a_idx, b.units[a_idx].range), Some(w_id));
    }

    #[test]
    fn cannon_has_min_range_and_misses_fliers() {
        let mut b = Battle::new(cfg());
        let c_id = b.spawn_unit(Team::Player, UnitId::Cannon, 1, 1.0, 1.0);
        let g_id = b.spawn_unit(Team::Enemy, UnitId::Warrior, 1, 1.0, 1.0);
        let a_id = b.spawn_unit(Team::Enemy, UnitId::Angel, 1, 1.0, 1.0);
        let c_idx = b.units.iter().position(|u| u.id == c_id).unwrap();
        let g_idx = b.units.iter().position(|u| u.id == g_id).unwrap();
        let a_idx = b.units.iter().position(|u| u.id == a_id).unwrap();
        b.units[c_idx].x = 400.0;
        b.units[g_idx].x = 440.0; // inside 70px blind spot
        b.units[a_idx].x = 520.0; // flying target
        assert_eq!(b.nearest_enemy(c_idx, b.units[c_idx].range), None);
        let hp_g_before = b.units[g_idx].hp;
        let hp_a_before = b.units[a_idx].hp;
        b.splash_with_effect(Team::Player, 480.0, 80.0, 20.0, Effect::None, 1.0, false, true);
        assert!(b.units.iter().find(|u| u.id == g_id).unwrap().hp < hp_g_before);
        assert!((b.units.iter().find(|u| u.id == a_id).unwrap().hp - hp_a_before).abs() < 0.01);
    }

    #[test]
    fn wind_knockback_pushes_fliers_twice_as_far() {
        let mut b = Battle::new(cfg());
        let g_id = b.spawn_unit(Team::Enemy, UnitId::Warrior, 1, 1.0, 1.0);
        let a_id = b.spawn_unit(Team::Enemy, UnitId::Angel, 1, 1.0, 1.0);
        let g_idx = b.units.iter().position(|u| u.id == g_id).unwrap();
        let a_idx = b.units.iter().position(|u| u.id == a_id).unwrap();
        b.units[g_idx].x = 500.0;
        b.units[a_idx].x = 500.0;
        b.apply_effect_idx(g_idx, Effect::Knock { px: 40.0 }, 1.0);
        b.apply_effect_idx(a_idx, Effect::Knock { px: 40.0 }, 1.0);
        assert!((b.units[g_idx].x - 540.0).abs() < 0.01);
        assert!((b.units[a_idx].x - 580.0).abs() < 0.01);
    }

    #[test]
    fn gunner_targets_and_damages_fliers_at_altitude() {
        let mut b = Battle::new(cfg());
        let g_id = b.spawn_unit(Team::Player, UnitId::Gunner, 1, 1.0, 1.0);
        let a_id = b.spawn_unit(Team::Enemy, UnitId::Angel, 1, 1.0, 1.0);
        let g_idx = b.units.iter().position(|u| u.id == g_id).unwrap();
        let a_idx = b.units.iter().position(|u| u.id == a_id).unwrap();
        b.units[g_idx].x = 300.0;
        b.units[a_idx].x = 420.0;
        assert_eq!(b.nearest_enemy(g_idx, b.units[g_idx].range), Some(a_id));
        let hp_before = b.units[a_idx].hp;
        b.simulate(3.0);
        let hp_after = b.units.iter().find(|u| u.id == a_id).map(|u| u.hp).unwrap_or(0.0);
        assert!(hp_after < hp_before);
    }

    #[test]
    fn armor_and_defense_reduce_damage_but_armor_pierce_bypasses() {
        let mut b = Battle::new(cfg());
        let g1 = b.spawn_unit(Team::Enemy, UnitId::Golem, 1, 1.0, 1.0);
        let g2 = b.spawn_unit(Team::Enemy, UnitId::Golem, 1, 1.0, 1.0);
        let i1 = b.units.iter().position(|u| u.id == g1).unwrap();
        let i2 = b.units.iter().position(|u| u.id == g2).unwrap();
        let phys = HitMeta { attacker_kind: UnitId::Warrior, crit_chance: 0.0, armor_pierce: false, true_strike: true };
        let mag = HitMeta { attacker_kind: UnitId::Wizard, crit_chance: 0.0, armor_pierce: true, true_strike: true };
        b.damage_unit_with_meta(i1, 30.0, DamageSource::Unit, phys, false);
        b.damage_unit_with_meta(i2, 30.0, DamageSource::Unit, mag, false);
        let taken_phys = b.units[i1].max_hp - b.units[i1].hp;
        let taken_mag = b.units[i2].max_hp - b.units[i2].hp;
        assert!(taken_phys < 22.0, "expected armor/defense reduction, took {}", taken_phys);
        assert!((taken_mag - 30.0).abs() < 0.01, "expected full pierce dmg 30, took {}", taken_mag);
    }

    #[test]
    fn heal_restores_injured_ally_hp() {
        let mut b = Battle::new(cfg());
        let w = b.spawn_unit(Team::Player, UnitId::Warrior, 1, 1.0, 1.0);
        let wi = b.units.iter().position(|u| u.id == w).unwrap();
        b.units[wi].x = 400.0;
        b.units[wi].hp = 20.0;
        b.try_heal_ally(Team::Player, 430.0, 15.0);
        assert!((b.units[wi].hp - 35.0).abs() < 0.01);
    }

    #[test]
    fn mana_refunded_on_enemy_kill() {
        let mut b = Battle::new(cfg());
        b.mana = 10.0;
        let g = b.spawn_unit(Team::Enemy, UnitId::Golem, 1, 1.0, 1.0);
        let gi = b.units.iter().position(|u| u.id == g).unwrap();
        b.damage_unit(gi, 9999.0, DamageSource::Unit);
        let expected = 10.0 + mana_value(UnitId::Golem) as f32;
        assert!((b.mana - expected).abs() < 0.01, "mana={} expected={}", b.mana, expected);
    }

    #[test]
    fn true_strike_ignores_evasion() {
        let mut b = Battle::new(cfg());
        let n = b.spawn_unit(Team::Enemy, UnitId::Ninja, 1, 1.0, 1.0);
        let ni = b.units.iter().position(|u| u.id == n).unwrap();
        b.units[ni].evasion = 1.0; // guaranteed dodge vs non-true-strike
        let norm = HitMeta { attacker_kind: UnitId::Warrior, crit_chance: 0.0, armor_pierce: false, true_strike: false };
        let ts = HitMeta { attacker_kind: UnitId::Gunner, crit_chance: 0.0, armor_pierce: false, true_strike: true };
        let hp0 = b.units[ni].hp;
        b.damage_unit_with_meta(ni, 10.0, DamageSource::Unit, norm, false);
        assert!((b.units[ni].hp - hp0).abs() < 0.01);
        b.damage_unit_with_meta(ni, 10.0, DamageSource::Unit, ts, false);
        assert!(b.units[ni].hp < hp0);
    }
}
