//! Targeting, attacks, damage application, deaths and tower destruction.

use crate::data::units::{gold_value, AttackKind};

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
            let speed = self.units[i].speed;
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
                } else if ready {
                    self.perform_attack(i, Some(tid), false);
                }
                continue;
            }
            let target = self.nearest_enemy(i, range);
            if let Some(tid) = target {
                self.units[i].target = Some(tid);
                self.units[i].tower_target = false;
                if ready {
                    self.perform_attack(i, Some(tid), false);
                }
            } else {
                let front = tower_front(team.opponent());
                let dist = (front - x) * team.dir();
                if dist <= range {
                    self.units[i].target = None;
                    self.units[i].tower_target = true;
                    if ready {
                        self.perform_attack(i, None, true);
                    }
                } else {
                    self.units[i].target = None;
                    self.units[i].tower_target = false;
                    let step = (speed * dt).min(dist);
                    self.units[i].x = (x + team.dir() * step).clamp(PLAYER_FRONT, ENEMY_FRONT);
                }
            }
        }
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
            if u.team != opp || u.dead || u.range < 90.0 {
                continue;
            }
            let d = (u.x - me.x).abs();
            if d <= reach && best.map_or(true, |(bd, _, _)| d < bd) {
                best = Some((d, u.id, u.x));
            }
        }
        best.map(|(_, id, x)| (x, id))
    }

    /// Nearest living opponent within `range` on the lane axis.
    pub(crate) fn nearest_enemy(&self, i: usize, range: f32) -> Option<u32> {
        let me = &self.units[i];
        let opp = me.team.opponent();
        let mut best: Option<(f32, u32)> = None;
        for u in self.units.iter() {
            if u.team != opp || u.dead {
                continue;
            }
            let d = (u.x - me.x).abs();
            if d <= range && best.map_or(true, |(bd, _)| d < bd) {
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
        let interval = self.units[i].atk_interval;
        let x = self.units[i].x;
        self.units[i].swing = 0.22;
        self.units[i].atk_cd = interval;

        match attack {
            AttackKind::Melee => {
                if tower {
                    self.damage_tower(team.opponent(), dmg * tower_mult, DamageSource::Unit);
                } else if let Some(tid) = target {
                    if splash > 0.0 {
                        if let Some(ti) = self.unit_index(tid) {
                            let tx = self.units[ti].x;
                            self.splash_damage(team, tx, splash, dmg, DamageSource::Unit);
                        }
                    } else {
                        self.damage_unit_by_id(tid, dmg, DamageSource::Unit);
                    }
                }
            }
            _ => {
                let tx = if tower {
                    tower_front(team.opponent())
                } else {
                    match target.and_then(|t| self.unit_index(t)) {
                        Some(ti) => self.units[ti].x,
                        None => return,
                    }
                };
                self.launch_shot(team, attack, x, target, tower, tx, dmg, splash, tower_mult);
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
                DamageSource::Unit => self.stats.unit_damage += amount,
            }
        }
        self.events.push(SimEvent::Hit { x, lane, amount, heavy });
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
