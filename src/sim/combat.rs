//! Targeting, attacks, damage application, deaths and tower destruction.

use crate::data::units::{gold_value, AttackKind, Effect};

use super::types::*;
use super::{team_idx, tower_front, Battle};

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
        let dir = team.dir();
        self.units[i].swing = 0.26;
        self.units[i].atk_cd = interval;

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
                            self.splash_with_effect(team, tx, splash, dmg, effect, dir, can_hit_air, can_hit_ground);
                        }
                    } else {
                        self.damage_unit_by_id(tid, dmg, DamageSource::Unit);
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
                self.launch_shot(team, attack, x, alt, target, tower, tx, th, dmg, splash, tower_mult, effect, pierce, can_hit_air, can_hit_ground);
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
            self.damage_unit(i, amount, DamageSource::Unit);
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

    pub(crate) fn damage_unit(&mut self, idx: usize, amount: f32, src: DamageSource) {
        self.damage_unit_inner(idx, amount, src, true);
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
}
