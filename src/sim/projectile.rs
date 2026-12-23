//! Projectiles: bullets, orbs, cannon shells, lobbed bombs, flasks, meteors and scythes.

use crate::data::units::{AttackKind, Effect};

use super::combat::HitMeta;
use super::unit::{Shot, ShotKind};
use super::types::*;
use super::{tower_front, Battle};

impl Battle {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn launch_shot(
        &mut self,
        team: Team,
        attack: AttackKind,
        x: f32,
        alt: f32,
        target: Option<u32>,
        target_tower: bool,
        tx: f32,
        th: f32,
        dmg: f32,
        splash: f32,
        tower_mult: f32,
        effect: Effect,
        pierce: u32,
        can_hit_air: bool,
        can_hit_ground: bool,
        meta: HitMeta,
    ) {
        let kind = match attack {
            AttackKind::Shell => ShotKind::Shell,
            AttackKind::Bomb => ShotKind::Bomb,
            AttackKind::Flask => ShotKind::Flask,
            AttackKind::Meteor => ShotKind::Meteor,
            AttackKind::Scythe => ShotKind::Scythe,
            AttackKind::Orb => ShotKind::Orb,
            _ => ShotKind::Bullet,
        };
        let id = self.next_id();
        let dir = if tx >= x { 1.0 } else { -1.0 };
        let (speed, start_h, arc, flight, max_travel) = match kind {
            ShotKind::Bullet => (880.0, alt + 30.0, 0.0, 0.0, 0.0),
            ShotKind::Orb => (540.0, alt + 44.0, 0.0, 0.0, 0.0),
            ShotKind::Shell => {
                let dist = (tx - x).abs().max(1.0);
                (400.0, alt + 46.0, 95.0, (dist / 400.0).max(0.32), 0.0)
            }
            ShotKind::Bomb => {
                let dist = (tx - x).abs().max(1.0);
                (300.0, alt + 52.0, 138.0, (dist / 300.0).max(0.5), 0.0)
            }
            ShotKind::Flask => {
                let dist = (tx - x).abs().max(1.0);
                (260.0, alt + 34.0, 58.0, (dist / 260.0).max(0.28), 0.0)
            }
            ShotKind::Meteor => (0.0, 430.0, 0.0, 0.62, 0.0),
            ShotKind::Scythe => (520.0, alt + 34.0, 0.0, 0.0, 220.0),
        };
        // A meteor drops out of the caster's half of the sky onto the landing spot.
        let start_x = if kind == ShotKind::Meteor { tx - dir * 120.0 } else { x };
        let tracks_unit = matches!(kind, ShotKind::Bullet | ShotKind::Orb | ShotKind::Shell | ShotKind::Bomb | ShotKind::Flask);
        self.shots.push(Shot {
            id,
            team,
            kind,
            x: start_x,
            h: start_h,
            target: if tracks_unit && !target_tower { target } else { None },
            target_tower,
            tx,
            th,
            can_hit_air,
            can_hit_ground,
            armor_pierce: meta.armor_pierce,
            true_strike: meta.true_strike,
            crit_chance: meta.crit_chance,
            attacker_kind: meta.attacker_kind,
            speed,
            dmg,
            splash,
            tower_mult,
            effect,
            pierce_left: if kind == ShotKind::Scythe { pierce.max(1) } else { 0 },
            travel: 0.0,
            max_travel,
            hit: Vec::new(),
            dir,
            t: 0.0,
            flight,
            start_x,
            start_h,
            arc,
            dead: false,
        });
    }

    pub(crate) fn step_shots(&mut self, dt: f32) {
        // Snapshot live target positions first so the shots loop can mutate freely.
        let mut live_target: Vec<Option<(f32, f32)>> = Vec::with_capacity(self.shots.len());
        for s in self.shots.iter() {
            let lt = if s.target_tower || matches!(s.kind, ShotKind::Meteor | ShotKind::Scythe) {
                Some((s.tx, s.th))
            } else {
                s.target.and_then(|t| {
                    self.units
                        .iter()
                        .find(|u| u.id == t && !u.dead)
                        .map(|u| (u.x, u.altitude() + 26.0))
                })
            };
            live_target.push(lt);
        }
        // Units as (id, team, x, flying) for scythe sweeps.
        let unit_pos: Vec<(u32, Team, f32, bool)> = self
            .units
            .iter()
            .filter(|u| !u.dead)
            .map(|u| (u.id, u.team, u.x, u.flying))
            .collect();
        let mut impacts: Vec<(usize, f32)> = Vec::new();
        let mut cuts: Vec<(u32, f32, Effect, f32, HitMeta)> = Vec::new(); // id, dmg, effect, dir, meta
        let mut tower_cuts: Vec<(Team, f32)> = Vec::new(); // team, dmg
        for (i, s) in self.shots.iter_mut().enumerate() {
            if s.dead {
                continue;
            }
            match s.kind {
                ShotKind::Shell | ShotKind::Bomb | ShotKind::Flask => {
                    s.t += dt;
                    let p = if s.flight > 0.0 { (s.t / s.flight).clamp(0.0, 1.0) } else { 1.0 };
                    s.x = s.start_x + (s.tx - s.start_x) * p;
                    let base_h = s.start_h + (s.th - s.start_h) * p;
                    s.h = base_h + (s.arc * (std::f32::consts::PI * p).sin());
                    if p >= 1.0 {
                        s.dead = true;
                        impacts.push((i, s.tx));
                    }
                }
                ShotKind::Meteor => {
                    s.t += dt;
                    let p = if s.flight > 0.0 { (s.t / s.flight).clamp(0.0, 1.0) } else { 1.0 };
                    s.x = s.start_x + (s.tx - s.start_x) * p;
                    s.h = s.start_h * (1.0 - p * p);
                    if p >= 1.0 {
                        s.dead = true;
                        impacts.push((i, s.tx));
                    }
                }
                ShotKind::Scythe => {
                    s.t += dt;
                    let step = s.speed * dt;
                    let prev = s.x;
                    s.x += s.dir * step;
                    s.travel += step;
                    let p = if s.max_travel > 0.0 { (s.travel / s.max_travel).clamp(0.0, 1.0) } else { 1.0 };
                    s.h = s.start_h + (s.th - s.start_h) * p;
                    let lo = prev.min(s.x) - 20.0;
                    let hi = prev.max(s.x) + 20.0;
                    let opp = s.team.opponent();
                    for (uid, team, ux, flying) in unit_pos.iter() {
                        if *team != opp || s.pierce_left == 0 {
                            continue;
                        }
                        let domain_ok = (*flying && s.can_hit_air) || (!*flying && s.can_hit_ground);
                        if !domain_ok {
                            continue;
                        }
                        if *ux >= lo && *ux <= hi && !s.hit.contains(uid) {
                            s.hit.push(*uid);
                            s.pierce_left = s.pierce_left.saturating_sub(1);
                            cuts.push((
                                *uid,
                                s.dmg,
                                s.effect,
                                s.dir,
                                HitMeta {
                                    attacker_kind: s.attacker_kind,
                                    crit_chance: s.crit_chance,
                                    armor_pierce: s.armor_pierce,
                                    true_strike: s.true_strike,
                                },
                            ));
                        }
                    }
                    // Reaching the far castle line: drop the blade into the tower.
                    let front = tower_front(opp);
                    if s.target_tower && (front - s.x) * s.dir <= 0.0 {
                        tower_cuts.push((s.team, s.dmg * s.tower_mult));
                        s.dead = true;
                    } else if s.pierce_left == 0 || s.travel >= s.max_travel {
                        s.dead = true;
                        impacts.push((i, s.x));
                    }
                }
                _ => {
                    if !s.target_tower {
                        match live_target[i] {
                            Some((tx, th)) => {
                                s.tx = tx;
                                s.th = th;
                            }
                            None => {
                                s.dead = true;
                                continue;
                            }
                        }
                    }
                    let dir = if s.tx >= s.x { 1.0 } else { -1.0 };
                    let step = s.speed * dt;
                    s.t += dt;
                    let rem = (s.tx - s.x).abs();
                    if rem <= step {
                        s.x = s.tx;
                        s.h = s.th;
                        s.dead = true;
                        impacts.push((i, s.tx));
                    } else {
                        let frac = (step / rem.max(1.0)).clamp(0.0, 1.0);
                        s.x += dir * step;
                        s.h += (s.th - s.h) * frac;
                    }
                }
            }
        }
        for (uid, dmg, effect, dir, meta) in cuts {
            self.damage_unit_by_id_with_meta(uid, dmg, DamageSource::Unit, meta);
            if effect.is_some() {
                self.apply_effect_to_id(uid, effect, dir);
            }
        }
        for (attacker, amount) in tower_cuts {
            self.damage_tower(attacker.opponent(), amount, DamageSource::Unit);
        }
        for (i, ix) in impacts {
            let s = self.shots[i].clone();
            self.resolve_impact(&s, ix);
        }
        self.shots.retain(|s| !s.dead);
    }

    fn resolve_impact(&mut self, s: &Shot, ix: f32) {
        let opp = s.team.opponent();
        match s.kind {
            ShotKind::Meteor => {
                self.events.push(SimEvent::MeteorImpact { x: ix, splash: s.splash });
            }
            ShotKind::Bomb | ShotKind::Shell => {
                self.events.push(SimEvent::ShellImpact { x: ix, h: 0.0, splash: s.splash });
            }
            ShotKind::Flask => {
                self.events.push(SimEvent::FlaskImpact { x: ix, h: 0.0, splash: s.splash });
            }
            ShotKind::Orb => match s.effect {
                Effect::Chill { .. } => self.events.push(SimEvent::Frost { x: ix, h: s.th }),
                Effect::Knock { .. } => self.events.push(SimEvent::Gust { x: ix, h: s.th }),
                _ => {}
            },
            _ => {}
        }
        if s.target_tower {
            self.damage_tower(opp, s.dmg * s.tower_mult, DamageSource::Unit);
        }
        let meta = HitMeta {
            attacker_kind: s.attacker_kind,
            crit_chance: s.crit_chance,
            armor_pierce: s.armor_pierce,
            true_strike: s.true_strike,
        };
        if s.splash > 0.0 {
            self.splash_with_meta(s.team, ix, s.splash, s.dmg, s.effect, s.dir, s.can_hit_air, s.can_hit_ground, meta);
        } else if let Some(tid) = s.target {
            self.damage_unit_by_id_with_meta(tid, s.dmg, DamageSource::Unit, meta);
            if s.effect.is_some() {
                self.apply_effect_to_id(tid, s.effect, s.dir);
            }
        }
    }
}
