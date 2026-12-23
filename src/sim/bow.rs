//! The tower bow: auto-aim ballistics, manual aiming, arrows, pierce and blast.

use crate::data::upgrades::{bow_damage, bow_interval, bow_pierce, bow_range_px, bow_splash, bow_tower_bonus};

use super::types::*;
use super::unit::Arrow;
use super::{Battle, BattleConfig};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AimPoint {
    pub id: u32,
    pub x: f32,
    pub h: f32,
}

#[derive(Clone, Debug)]
pub struct Bow {
    pub manual: bool,
    pub angle_deg: f32,
    pub cd: f32,
    pub interval: f32,
    pub range_px: f32,
    pub max_x: f32,
    pub dmg: f32,
    pub pierce: u32,
    pub tower_bonus: f32,
    pub splash: f32,
    /// Enemy the auto-aim is currently tracking (for drawing the reticle).
    pub aim_target: Option<AimPoint>,
    /// Last resolved launch angle in degrees (auto or manual), for the aim guide.
    pub resolved_angle: f32,
}

impl Bow {
    pub fn new(cfg: &BattleConfig) -> Bow {
        let range_px = bow_range_px(cfg.bow_range);
        Bow {
            manual: cfg.bow_manual,
            angle_deg: cfg.bow_angle.clamp(15.0, 70.0),
            cd: 0.0,
            interval: bow_interval(cfg.bow_speed),
            range_px,
            max_x: BOW_X + range_px,
            dmg: bow_damage(cfg.bow_power),
            pierce: bow_pierce(cfg.bow_power),
            tower_bonus: bow_tower_bonus(cfg.bow_power),
            splash: bow_splash(cfg.bow_power),
            aim_target: None,
            resolved_angle: cfg.bow_angle,
        }
    }
}

/// Low-arc launch angle (radians) to hit (dx, dh) with speed v under gravity g.
/// Returns None when the target is out of reach.
pub fn solve_ballistic_angle(dx: f32, dh: f32, v: f32, g: f32) -> Option<f32> {
    if dx <= 1.0 {
        return None;
    }
    let v2 = v * v;
    let disc = v2 * v2 - g * (g * dx * dx + 2.0 * dh * v2);
    if disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let tan = (v2 - root) / (g * dx);
    Some(tan.atan())
}

impl Battle {
    pub(crate) fn step_bow(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        // Nearest enemy inside bow reach, measured from the tower.
        let mut best: Option<AimPoint> = None;
        for u in self.units.iter() {
            if u.team != Team::Enemy || u.dead {
                continue;
            }
            if u.x < BOW_X + 30.0 || u.x > self.bow.max_x {
                continue;
            }
            let h = u.altitude() + (u.body_h() * 0.55).max(18.0);
            // Prefer the enemy closest to our tower (the biggest threat).
            if best.map_or(true, |b| u.x < b.x) {
                best = Some(AimPoint { id: u.id, x: u.x, h });
            }
        }
        if self.bow.manual {
            self.bow.aim_target = None;
            if self.bow.cd <= 0.0 {
                let a = self.bow.angle_deg.to_radians();
                self.bow.resolved_angle = self.bow.angle_deg;
                self.fire_arrow(a);
                self.bow.cd = self.bow.interval;
            }
        } else if let Some(t) = best {
            self.bow.aim_target = Some(t);
            if self.bow.cd <= 0.0 {
                let dx = t.x - BOW_X;
                let dh = t.h - BOW_H;
                if let Some(a) = solve_ballistic_angle(dx, dh, BOW_ARROW_SPEED, BOW_GRAVITY) {
                    self.bow.resolved_angle = a.to_degrees();
                    self.fire_arrow(a);
                    self.bow.cd = self.bow.interval;
                }
            }
        } else {
            self.bow.aim_target = None;
        }
    }

    fn fire_arrow(&mut self, angle: f32) {
        let vx = BOW_ARROW_SPEED * angle.cos();
        let vh = BOW_ARROW_SPEED * angle.sin();
        self.arrows.push(Arrow {
            x: BOW_X,
            h: BOW_H,
            vx,
            vh,
            dmg: self.bow.dmg,
            pierce: self.bow.pierce,
            tower_bonus: self.bow.tower_bonus,
            splash: self.bow.splash,
            hit: Vec::new(),
            hit_tower: false,
            dead: false,
            age: 0.0,
        });
        self.stats.arrows_fired += 1;
        self.events.push(SimEvent::ArrowFired { x: BOW_X, h: BOW_H });
    }

    pub(crate) fn step_arrows(&mut self, dt: f32) {
        // Phase 1: move arrows against a snapshot of enemy bodies; queue the effects.
        enum Act {
            HitUnit { id: u32, dmg: f32, x: f32, h: f32, splash: f32 },
            HitTower { dmg: f32 },
        }
        let bodies: Vec<(u32, f32, f32, f32)> = self
            .units
            .iter()
            .filter(|u| u.team == Team::Enemy && !u.dead)
            .map(|u| {
                let base = u.altitude();
                (u.id, u.x, base, base + u.body_h() + 10.0)
            })
            .collect();
        let mut acts: Vec<Act> = Vec::new();
        for a in self.arrows.iter_mut() {
            if a.dead {
                continue;
            }
            a.age += dt;
            a.x += a.vx * dt;
            a.h += a.vh * dt;
            a.vh -= BOW_GRAVITY * dt;

            let mut hit: Option<(u32, f32)> = None;
            for (id, ux, base, top) in bodies.iter() {
                if a.hit.contains(id) {
                    continue;
                }
                if (ux - a.x).abs() <= 20.0 && a.h >= *base - 4.0 && a.h <= *top {
                    hit = Some((*id, *ux));
                    break;
                }
            }
            if let Some((id, ux)) = hit {
                a.hit.push(id);
                acts.push(Act::HitUnit { id, dmg: a.dmg, x: ux, h: a.h.max(8.0), splash: a.splash });
                if a.pierce > 0 {
                    a.pierce -= 1;
                } else {
                    a.dead = true;
                }
                continue;
            }
            if !a.hit_tower && a.x >= ENEMY_FRONT - 10.0 && a.h <= 150.0 && a.h >= -4.0 {
                a.hit_tower = true;
                acts.push(Act::HitTower { dmg: a.dmg * a.tower_bonus });
                if a.pierce > 0 {
                    a.pierce -= 1;
                } else {
                    a.dead = true;
                }
                continue;
            }
            if a.h <= 0.0 || a.x > WORLD_W || a.x < BOW_X - 30.0 || a.age > 6.0 {
                a.dead = true;
            }
        }
        // Phase 2: apply.
        for act in acts {
            match act {
                Act::HitUnit { id, dmg, x, h, splash } => {
                    if splash > 0.0 {
                        self.splash_damage(Team::Player, x, splash, dmg * 0.6, DamageSource::Bow);
                    }
                    self.damage_unit_by_id(id, dmg, DamageSource::Bow);
                    self.events.push(SimEvent::ArrowHit { x, h });
                }
                Act::HitTower { dmg } => {
                    self.damage_tower(Team::Enemy, dmg, DamageSource::Bow);
                }
            }
        }
        self.arrows.retain(|a| !a.dead);
    }
}
