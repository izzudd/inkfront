//! Homing bullets/orbs and arcing cannon shells.

use crate::data::units::AttackKind;

use super::unit::{Shot, ShotKind};
use super::types::*;
use super::Battle;

impl Battle {
    pub(crate) fn launch_shot(
        &mut self,
        team: Team,
        attack: AttackKind,
        x: f32,
        target: Option<u32>,
        target_tower: bool,
        tx: f32,
        dmg: f32,
        splash: f32,
        tower_mult: f32,
    ) {
        let kind = match attack {
            AttackKind::Shell => ShotKind::Shell,
            AttackKind::Orb => ShotKind::Orb,
            _ => ShotKind::Bullet,
        };
        let id = self.next_id();
        let (speed, start_h, arc, flight) = match kind {
            ShotKind::Bullet => (880.0, 30.0, 0.0, 0.0),
            ShotKind::Orb => (540.0, 44.0, 0.0, 0.0),
            ShotKind::Shell => {
                let dist = (tx - x).abs().max(1.0);
                (400.0, 46.0, 95.0, (dist / 400.0).max(0.32))
            }
        };
        self.shots.push(Shot {
            id,
            team,
            kind,
            x,
            h: start_h,
            target: if target_tower { None } else { target },
            target_tower,
            tx,
            speed,
            dmg,
            splash,
            tower_mult,
            t: 0.0,
            flight,
            start_x: x,
            start_h,
            arc,
            dead: false,
        });
    }

    pub(crate) fn step_shots(&mut self, dt: f32) {
        // Snapshot live target x positions first so the shots loop can mutate freely.
        let mut live_tx: Vec<Option<f32>> = Vec::with_capacity(self.shots.len());
        for s in self.shots.iter() {
            let lt = if s.target_tower {
                Some(s.tx)
            } else {
                s.target.and_then(|t| self.units.iter().find(|u| u.id == t && !u.dead).map(|u| u.x))
            };
            live_tx.push(lt);
        }
        let mut impacts: Vec<(usize, f32)> = Vec::new();
        for (i, s) in self.shots.iter_mut().enumerate() {
            if s.dead {
                continue;
            }
            match s.kind {
                ShotKind::Shell => {
                    s.t += dt;
                    let p = if s.flight > 0.0 { (s.t / s.flight).clamp(0.0, 1.0) } else { 1.0 };
                    s.x = s.start_x + (s.tx - s.start_x) * p;
                    s.h = s.start_h + (s.arc * (std::f32::consts::PI * p).sin());
                    if p >= 1.0 {
                        s.dead = true;
                        impacts.push((i, s.tx));
                    }
                }
                _ => {
                    if !s.target_tower {
                        match live_tx[i] {
                            Some(tx) => s.tx = tx,
                            None => {
                                s.dead = true;
                                continue;
                            }
                        }
                    }
                    let dir = if s.tx >= s.x { 1.0 } else { -1.0 };
                    let step = s.speed * dt;
                    s.t += dt;
                    if (s.tx - s.x).abs() <= step {
                        s.x = s.tx;
                        s.dead = true;
                        impacts.push((i, s.tx));
                    } else {
                        s.x += dir * step;
                    }
                }
            }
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
            ShotKind::Shell => {
                self.events.push(SimEvent::ShellImpact { x: ix, h: 0.0, splash: s.splash });
                if s.target_tower {
                    self.damage_tower(opp, s.dmg * s.tower_mult, DamageSource::Unit);
                }
                if s.splash > 0.0 {
                    self.splash_damage(s.team, ix, s.splash, s.dmg, DamageSource::Unit);
                } else if let Some(tid) = s.target {
                    self.damage_unit_by_id(tid, s.dmg, DamageSource::Unit);
                }
            }
            _ => {
                if s.target_tower {
                    self.damage_tower(opp, s.dmg * s.tower_mult, DamageSource::Unit);
                }
                if s.splash > 0.0 {
                    self.splash_damage(s.team, ix, s.splash, s.dmg, DamageSource::Unit);
                } else if let Some(tid) = s.target {
                    self.damage_unit_by_id(tid, s.dmg, DamageSource::Unit);
                }
            }
        }
    }
}
