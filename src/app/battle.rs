//! Battle session: drives the pure sim at 60 Hz, turns sim events into visual
//! effects, and settles the result into the player profile exactly once.

use crate::audio::{Audio, Sfx};
use crate::data::profile::{AppliedRewards, BattleReport, Profile};
use crate::data::units::UnitId;
use crate::sim::{Battle, BattleConfig, BattleStats, Outcome, SimEvent, Team, MAX_STEP};

use super::ui::Ui;

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: [f32; 3],
    pub gravity: f32,
    /// 0 = ink dot, 1 = spark streak, 2 = shockwave ring, 3 = comic smoke puff, 4 = brass casing
    pub kind: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecalKind {
    Scorch,
    Acid,
    InkBlot,
    Frost,
}

#[derive(Clone, Debug)]
pub struct Decal {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub kind: DecalKind,
}

#[derive(Clone, Debug)]
pub struct FloatText {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub text: String,
    pub color: [f32; 3],
    pub size: f32,
}

#[derive(Clone, Debug, Default)]
pub struct BattleFx {
    pub particles: Vec<Particle>,
    pub decals: Vec<Decal>,
    pub floats: Vec<FloatText>,
    pub shake: f32,
    pub flash: f32,
    pub flash_color: [f32; 3],
    /// Seconds since the frenzy banner started showing; negative = not showing.
    pub frenzy_banner: f32,
    pub banner: Option<(String, f32)>,
}

impl BattleFx {
    pub fn update(&mut self, dt: f32) {
        for p in self.particles.iter_mut() {
            p.life -= dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += p.gravity * dt;
            p.vx *= 1.0 - 1.6 * dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        for d in self.decals.iter_mut() {
            d.life -= dt;
        }
        self.decals.retain(|d| d.life > 0.0);
        for f in self.floats.iter_mut() {
            f.life -= dt;
            f.y += f.vy * dt;
            f.vy *= 1.0 - 1.2 * dt;
        }
        self.floats.retain(|f| f.life > 0.0);
        self.shake = (self.shake - dt * 26.0).max(0.0);
        self.flash = (self.flash - dt * 3.0).max(0.0);
        if self.frenzy_banner > -100.0 {
            self.frenzy_banner -= dt;
        }
        if let Some((_, t)) = self.banner.as_mut() {
            *t -= dt;
        }
        if self.banner.as_ref().map_or(false, |(_, t)| *t <= 0.0) {
            self.banner = None;
        }
    }
}

#[derive(Clone, Debug)]
pub struct BattleResultView {
    pub won: bool,
    pub stage: u32,
    pub gold: u32,
    pub gems: u32,
    pub kills: u32,
    pub seconds: f32,
    pub first_clear: bool,
    pub rewards: AppliedRewards,
    pub stats: BattleStats,
    pub next_stage: u32,
}

pub struct BattleSession {
    pub battle: Battle,
    pub stage: u32,
    pub speed_x2: bool,
    pub paused: bool,
    pub fx: BattleFx,
    pub result: Option<BattleResultView>,
    pub dragging_slider: bool,
    /// Horizontal camera scroll offset in world pixels (`0 .. WORLD_W - VIEW_W`).
    pub cam_x: f32,
    pub dragging_cam: bool,
    pub drag_anchor_x: f32,
    pub drag_cam_start: f32,
    /// Time since the battle outcome was decided (before the result overlay).
    pub end_t: f32,
    pub settled: bool,
    pub show_pause_menu: bool,
    pub retreat_requested: bool,
}

pub fn lane_y(lane: u8) -> f32 {
    let spread = crate::sim::LANE_SPREAD;
    crate::sim::GROUND_Y + 18.0 + lane as f32 * spread
}

pub fn lane_screen_y(lane: u8) -> f32 {
    lane_y(lane)
}

impl BattleSession {
    pub fn new(profile: &Profile, stage: u32) -> BattleSession {
        let cfg = BattleConfig::from_profile(profile, stage);
        let speed_x2 = profile.settings.speed_x2;
        BattleSession {
            battle: Battle::new(cfg),
            stage,
            speed_x2,
            paused: false,
            fx: BattleFx { frenzy_banner: -100.0, ..Default::default() },
            result: None,
            dragging_slider: false,
            cam_x: 0.0,
            dragging_cam: false,
            drag_anchor_x: 0.0,
            drag_cam_start: 0.0,
            end_t: 0.0,
            settled: false,
            show_pause_menu: false,
            retreat_requested: false,
        }
    }

    pub fn set_cam_x(&mut self, x: f32) {
        let max_cam = (crate::sim::WORLD_W - crate::sim::view_w()).max(0.0);
        self.cam_x = x.clamp(0.0, max_cam);
    }

    /// One drag/swipe across the lane pans the camera (works for mouse and touch).
    pub fn handle_drag_pan(&mut self, ui: &crate::app::ui::Ui) {
        if self.result.is_some() || self.show_pause_menu || self.dragging_slider {
            return;
        }
        let in_arena = ui.my > 140.0 && ui.my < crate::render::theme::vh() - 140.0;
        if ui.pressed && in_arena {
            self.dragging_cam = true;
            self.drag_anchor_x = ui.mx;
            self.drag_cam_start = self.cam_x;
        }
        if self.dragging_cam {
            if ui.down {
                self.set_cam_x(self.drag_cam_start - (ui.mx - self.drag_anchor_x));
            } else {
                self.dragging_cam = false;
            }
        }
    }

    pub fn update(&mut self, dt: f32, profile: &mut Profile, audio: &mut Audio) {
        self.fx.update(dt);
        if self.paused || self.show_pause_menu || self.result.is_some() {
            return;
        }
        if self.battle.outcome().is_none() {
            let mult = if self.speed_x2 { 2.0 } else { 1.0 };
            let mut remaining = (dt * mult).clamp(0.0, 0.2);
            while remaining > 0.0 {
                let step = remaining.min(MAX_STEP);
                self.battle.step(step);
                remaining -= step;
            }
        } else {
            // Let the final arrows/particles play out briefly, then show the result.
            self.end_t += dt;
            self.battle.step(MAX_STEP);
        }
        self.consume_events(audio);
        if let Some(outcome) = self.battle.outcome() {
            if !self.settled && self.end_t > 1.15 {
                self.settle(outcome, profile, audio);
            }
        }
        if self.retreat_requested && !self.settled {
            self.settle(Outcome::Defeat, profile, audio);
        }
    }

    fn settle(&mut self, outcome: Outcome, profile: &mut Profile, audio: &mut Audio) {
        audio.play(if outcome == Outcome::Victory { Sfx::Win } else { Sfx::Lose });
        self.settled = true;
        let won = outcome == Outcome::Victory;
        let report = BattleReport {
            stage: self.stage,
            won,
            gold: self.battle.gold_earned(),
            kills: self.battle.kills(),
            seconds: self.battle.time,
        };
        let before_first = !profile.stage_cleared(self.stage);
        let rewards = profile.apply_report(&report);
        self.result = Some(BattleResultView {
            won,
            stage: self.stage,
            gold: if won { report.gold } else { report.gold / 2 },
            gems: rewards.gems,
            kills: report.kills,
            seconds: report.seconds,
            first_clear: before_first && won,
            rewards,
            stats: self.battle.stats,
            next_stage: profile.frontier_stage(),
        });
    }

    fn consume_events(&mut self, audio: &mut Audio) {
        let events = self.battle.take_events();
        for e in events {
            match e {
                SimEvent::Spawned { team, kind, id } => {
                    audio.play(Sfx::Spawn);
                    let _ = id;
                    let col = ink_color(team, kind);
                    let x = self
                        .battle
                        .units
                        .iter()
                        .find(|u| u.kind == kind && u.team == team)
                        .map(|u| u.x)
                        .unwrap_or(if team == Team::Player { 180.0 } else { crate::sim::ENEMY_FRONT - 40.0 });
                    self.spawn_puff(x, 30.0, col, 4);
                }
                SimEvent::Hit { x, lane, amount, heavy } => {
                    audio.play(if heavy { Sfx::Heavy } else { Sfx::Hit });
                    let y = lane_y(lane) - 26.0;
                    for _ in 0..(if heavy { 5 } else { 2 }) {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-8.0, 8.0),
                            y: y + rand_range(-14.0, 14.0),
                            vx: rand_range(-60.0, 60.0),
                            vy: rand_range(-90.0, -20.0),
                            life: 0.35,
                            max_life: 0.35,
                            size: if heavy { 4.5 } else { 2.6 },
                            color: [0.08, 0.08, 0.1],
                            gravity: 220.0,
                            kind: 0,
                        });
                    }
                    if heavy {
                        self.fx.floats.push(FloatText {
                            x,
                            y: y - 30.0,
                            vy: -46.0,
                            life: 0.7,
                            max_life: 0.7,
                            text: format!("-{}", amount.round() as u32),
                            color: [0.12, 0.1, 0.1],
                            size: 20.0,
                        });
                    }
                }
                SimEvent::Died { team, kind, x, lane, gold, .. } => {
                    if team == Team::Enemy {
                        audio.play(Sfx::Gold);
                    }
                    let y = lane_y(lane) - 24.0;
                    let col = if team == Team::Enemy { crate::render::theme::crayon(kind) } else { [0.1, 0.1, 0.12] };
                    self.fx.decals.push(Decal {
                        x,
                        y: crate::sim::GROUND_Y + rand_range(4.0, 14.0),
                        radius: rand_range(9.0, 16.0),
                        life: 4.0,
                        max_life: 4.0,
                        kind: DecalKind::InkBlot,
                    });
                    for _ in 0..7 {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-10.0, 10.0),
                            y: y + rand_range(-18.0, 10.0),
                            vx: rand_range(-120.0, 120.0),
                            vy: rand_range(-180.0, -30.0),
                            life: 0.55,
                            max_life: 0.55,
                            size: rand_range(2.5, 5.5),
                            color: col,
                            gravity: 380.0,
                            kind: 0,
                        });
                    }
                    if gold > 0 {
                        self.fx.floats.push(FloatText {
                            x,
                            y: y - 40.0,
                            vy: -42.0,
                            life: 0.85,
                            max_life: 0.85,
                            text: format!("+{}", gold),
                            color: [0.78, 0.55, 0.05],
                            size: 21.0,
                        });
                    }
                }
                SimEvent::TowerHit { team, amount, heavy } => {
                    audio.play(Sfx::Tower);
                    self.fx.shake = (self.fx.shake + if heavy { 7.0 } else { 2.2 }).min(16.0);
                    let x = if team == Team::Player { crate::sim::PLAYER_TOWER_X } else { crate::sim::ENEMY_TOWER_X };
                    for _ in 0..(if heavy { 6 } else { 3 }) {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-30.0, 30.0),
                            y: crate::sim::GROUND_Y - rand_range(40.0, 200.0),
                            vx: rand_range(-70.0, 70.0),
                            vy: rand_range(-130.0, -20.0),
                            life: 0.5,
                            max_life: 0.5,
                            size: rand_range(2.5, 6.0),
                            color: if team == Team::Player { [0.35, 0.1, 0.1] } else { [0.15, 0.15, 0.2] },
                            gravity: 420.0,
                            kind: 0,
                        });
                    }
                    if heavy {
                        self.fx.floats.push(FloatText {
                            x,
                            y: crate::sim::GROUND_Y - 250.0,
                            vy: -36.0,
                            life: 0.7,
                            max_life: 0.7,
                            text: format!("-{}", amount.round() as u32),
                            color: [0.6, 0.12, 0.1],
                            size: 24.0,
                        });
                    }
                }
                SimEvent::ArrowFired { .. } => {
                    audio.play(Sfx::Arrow);
                }
                SimEvent::ArrowHit { x, h } => {
                    for _ in 0..3 {
                        self.fx.particles.push(Particle {
                            x,
                            y: crate::sim::GROUND_Y - h,
                            vx: rand_range(-80.0, 40.0),
                            vy: rand_range(-70.0, 10.0),
                            life: 0.28,
                            max_life: 0.28,
                            size: rand_range(1.8, 3.4),
                            color: [0.1, 0.1, 0.12],
                            gravity: 300.0,
                            kind: 0,
                        });
                    }
                }
                SimEvent::ShellImpact { x, splash, .. } => {
                    audio.play(Sfx::Shell);
                    let y = crate::sim::GROUND_Y - 6.0;
                    self.fx.shake = (self.fx.shake + 4.0).min(16.0);
                    self.fx.decals.push(Decal {
                        x,
                        y: crate::sim::GROUND_Y + 8.0,
                        radius: (splash * 0.45).max(16.0),
                        life: 4.5,
                        max_life: 4.5,
                        kind: DecalKind::Scorch,
                    });
                    self.fx.particles.push(Particle {
                        x,
                        y,
                        vx: 0.0,
                        vy: 0.0,
                        life: 0.28,
                        max_life: 0.28,
                        size: splash.max(30.0),
                        color: [0.85, 0.55, 0.15],
                        gravity: 0.0,
                        kind: 2,
                    });
                    for _ in 0..4 {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-16.0, 16.0),
                            y: y - rand_range(4.0, 16.0),
                            vx: rand_range(-28.0, 28.0),
                            vy: rand_range(-65.0, -30.0),
                            life: 0.65,
                            max_life: 0.65,
                            size: rand_range(10.0, 18.0),
                            color: [0.88, 0.86, 0.82],
                            gravity: -15.0,
                            kind: 3,
                        });
                    }
                    for _ in 0..8 {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-12.0, 12.0),
                            y,
                            vx: rand_range(-190.0, 190.0),
                            vy: rand_range(-220.0, -40.0),
                            life: 0.42,
                            max_life: 0.42,
                            size: rand_range(2.2, 4.4),
                            color: [0.95, 0.65, 0.2],
                            gravity: 440.0,
                            kind: 1,
                        });
                    }
                }
                SimEvent::FlaskImpact { x, splash, .. } => {
                    audio.play(Sfx::Shell);
                    let y = crate::sim::GROUND_Y - 4.0;
                    self.fx.decals.push(Decal {
                        x,
                        y: crate::sim::GROUND_Y + 9.0,
                        radius: (splash * 0.65).max(16.0),
                        life: 3.5,
                        max_life: 3.5,
                        kind: DecalKind::Acid,
                    });
                    for _ in 0..8 {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-10.0, 10.0),
                            y,
                            vx: rand_range(-110.0, 110.0),
                            vy: rand_range(-150.0, -30.0),
                            life: 0.38,
                            max_life: 0.38,
                            size: rand_range(2.4, 4.8),
                            color: [0.36, 0.82, 0.26],
                            gravity: 360.0,
                            kind: 0,
                        });
                    }
                }
                SimEvent::MeleeSlash { x, lane, altitude, dir, heavy } => {
                    let y = lane_y(lane) - 24.0 - altitude;
                    let n = if heavy { 5 } else { 3 };
                    for _ in 0..n {
                        self.fx.particles.push(Particle {
                            x,
                            y: y + rand_range(-10.0, 10.0),
                            vx: dir * rand_range(70.0, 170.0),
                            vy: rand_range(-60.0, 60.0),
                            life: 0.18,
                            max_life: 0.18,
                            size: if heavy { 3.2 } else { 2.0 },
                            color: if heavy { [0.98, 0.82, 0.32] } else { [0.95, 0.94, 0.90] },
                            gravity: 120.0,
                            kind: 1,
                        });
                    }
                }
                SimEvent::MuzzleFlash { x, h, dir } => {
                    let y = crate::sim::GROUND_Y - h;
                    // Muzzle spark streak
                    self.fx.particles.push(Particle {
                        x,
                        y,
                        vx: dir * 240.0,
                        vy: rand_range(-35.0, 35.0),
                        life: 0.10,
                        max_life: 0.10,
                        size: 3.5,
                        color: [1.0, 0.84, 0.28],
                        gravity: 0.0,
                        kind: 1,
                    });
                    // Spinning brass shell casing ejected backward
                    self.fx.particles.push(Particle {
                        x: x - dir * 16.0,
                        y: y - 4.0,
                        vx: -dir * rand_range(45.0, 85.0),
                        vy: rand_range(-120.0, -75.0),
                        life: 0.45,
                        max_life: 0.45,
                        size: 3.5,
                        color: [0.92, 0.72, 0.18],
                        gravity: 480.0,
                        kind: 4,
                    });
                }
                SimEvent::MeteorImpact { x, splash } => {
                    audio.play(Sfx::Heavy);
                    let y = crate::sim::GROUND_Y - 6.0;
                    self.fx.shake = (self.fx.shake + 7.0).min(16.0);
                    self.fx.flash = 0.22;
                    self.fx.flash_color = [1.0, 0.55, 0.2];
                    self.fx.particles.push(Particle {
                        x,
                        y,
                        vx: 0.0,
                        vy: 0.0,
                        life: 0.42,
                        max_life: 0.42,
                        size: splash.max(60.0),
                        color: [1.0, 0.45, 0.15],
                        gravity: 0.0,
                        kind: 2,
                    });
                    for k in 0..18 {
                        let up = rand_range(-260.0, -60.0);
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-18.0, 18.0),
                            y,
                            vx: rand_range(-170.0, 170.0),
                            vy: up,
                            life: 0.55 + (k % 4) as f32 * 0.04,
                            max_life: 0.6,
                            size: rand_range(2.5, 5.5),
                            color: if k % 3 == 0 { [1.0, 0.85, 0.35] } else { [0.92, 0.35, 0.12] },
                            gravity: 420.0,
                            kind: 0,
                        });
                    }
                }
                SimEvent::Frost { x, h } => {
                    audio.play(Sfx::Statue);
                    let y = crate::sim::GROUND_Y - h;
                    self.fx.particles.push(Particle {
                        x,
                        y,
                        vx: 0.0,
                        vy: 0.0,
                        life: 0.32,
                        max_life: 0.32,
                        size: 46.0,
                        color: [0.55, 0.82, 1.0],
                        gravity: 0.0,
                        kind: 2,
                    });
                    for _ in 0..10 {
                        let a = rand_range(0.0, 6.283);
                        let sp = rand_range(40.0, 130.0);
                        self.fx.particles.push(Particle {
                            x,
                            y,
                            vx: a.cos() * sp,
                            vy: a.sin() * sp - 40.0,
                            life: 0.45,
                            max_life: 0.45,
                            size: rand_range(1.6, 3.2),
                            color: [0.72, 0.92, 1.0],
                            gravity: 120.0,
                            kind: 0,
                        });
                    }
                }
                SimEvent::Gust { x, h } => {
                    audio.play(Sfx::Arrow);
                    let y = crate::sim::GROUND_Y - h;
                    self.fx.particles.push(Particle {
                        x,
                        y,
                        vx: 0.0,
                        vy: 0.0,
                        life: 0.3,
                        max_life: 0.3,
                        size: 52.0,
                        color: [0.95, 0.97, 1.0],
                        gravity: 0.0,
                        kind: 2,
                    });
                    for k in 0..8 {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-16.0, 16.0),
                            y: y + rand_range(-18.0, 18.0),
                            vx: rand_range(-200.0, -60.0),
                            vy: rand_range(-30.0, 30.0),
                            life: 0.34 + (k % 3) as f32 * 0.05,
                            max_life: 0.42,
                            size: rand_range(1.6, 3.0),
                            color: [0.92, 0.95, 1.0],
                            gravity: 0.0,
                            kind: 0,
                        });
                    }
                }
                SimEvent::StatueUpgraded { level } => {
                    audio.play(Sfx::Statue);
                    self.fx.banner = Some((format!("MANA STATUE  LV {}", level), 1.4));
                    self.fx.flash = 0.35;
                    self.fx.flash_color = [0.35, 0.55, 0.85];
                }
                SimEvent::FrenzyStarted => {
                    audio.play(Sfx::Frenzy);
                    self.fx.banner = Some(("THE COLOR TRIBE IS ENRAGED!".to_string(), 2.6));
                    self.fx.flash = 0.7;
                    self.fx.flash_color = [0.85, 0.2, 0.2];
                    self.fx.shake = 12.0;
                }
                SimEvent::Miss { x, lane, altitude } => {
                    let y = lane_y(lane) - 52.0 - altitude;
                    self.fx.floats.push(FloatText {
                        x,
                        y,
                        vy: -38.0,
                        life: 0.65,
                        max_life: 0.65,
                        text: "MISS".to_string(),
                        color: [0.42, 0.42, 0.48],
                        size: 16.0,
                    });
                }
                SimEvent::Crit { x, lane, altitude, amount } => {
                    let y = lane_y(lane) - 56.0 - altitude;
                    self.fx.floats.push(FloatText {
                        x,
                        y,
                        vy: -56.0,
                        life: 0.85,
                        max_life: 0.85,
                        text: format!("CRIT -{}!", amount.round() as u32),
                        color: [0.90, 0.36, 0.08],
                        size: 22.0,
                    });
                    for _ in 0..5 {
                        self.fx.particles.push(Particle {
                            x,
                            y: y + 20.0,
                            vx: rand_range(-140.0, 140.0),
                            vy: rand_range(-130.0, 40.0),
                            life: 0.25,
                            max_life: 0.25,
                            size: 3.4,
                            color: [1.0, 0.72, 0.16],
                            gravity: 220.0,
                            kind: 1,
                        });
                    }
                }
                SimEvent::Heal { x, lane, altitude, amount } => {
                    let y = lane_y(lane) - 54.0 - altitude;
                    self.fx.floats.push(FloatText {
                        x,
                        y,
                        vy: -38.0,
                        life: 0.75,
                        max_life: 0.75,
                        text: format!("+{}", amount.round() as u32),
                        color: [0.16, 0.68, 0.28],
                        size: 19.0,
                    });
                    for _ in 0..4 {
                        self.fx.particles.push(Particle {
                            x: x + rand_range(-10.0, 10.0),
                            y: y + 22.0,
                            vx: rand_range(-20.0, 20.0),
                            vy: rand_range(-65.0, -30.0),
                            life: 0.45,
                            max_life: 0.45,
                            size: 3.0,
                            color: [0.28, 0.82, 0.40],
                            gravity: -20.0,
                            kind: 0,
                        });
                    }
                }
                SimEvent::ManaGain { x, lane, amount } => {
                    let y = lane_y(lane) - 72.0;
                    self.fx.floats.push(FloatText {
                        x,
                        y,
                        vy: -34.0,
                        life: 0.80,
                        max_life: 0.80,
                        text: format!("+{} MP", amount),
                        color: [0.18, 0.44, 0.86],
                        size: 16.0,
                    });
                }
                SimEvent::Outcome(_) => {}
            }
        }
    }

    fn spawn_puff(&mut self, x: f32, y_off: f32, color: [f32; 3], n: usize) {
        for _ in 0..n {
            self.fx.particles.push(Particle {
                x: x + rand_range(-12.0, 12.0),
                y: crate::sim::GROUND_Y - y_off,
                vx: rand_range(-50.0, 50.0),
                vy: rand_range(-70.0, -10.0),
                life: 0.3,
                max_life: 0.3,
                size: rand_range(2.0, 4.0),
                color,
                gravity: 150.0,
                kind: 0,
            });
        }
    }

    /// Click/touch on the HUD: card spawns go straight to the sim.
    pub fn try_card(&mut self, ui: &Ui, _id: UnitId) -> bool {
        let _ = ui;
        false
    }
}

fn ink_color(team: Team, kind: UnitId) -> [f32; 3] {
    match team {
        Team::Player => [0.12, 0.12, 0.14],
        Team::Enemy => crate::render::theme::crayon(kind),
    }
}

/// Tiny deterministic-ish PRNG for cosmetic particle jitter (does not touch sim RNG).
fn rand_range(a: f32, b: f32) -> f32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEED: AtomicU32 = AtomicU32::new(0x1234_5678);
    let mut s = SEED.load(Ordering::Relaxed);
    s ^= s << 13;
    s ^= s >> 17;
    s ^= s << 5;
    SEED.store(s, Ordering::Relaxed);
    let t = (s % 10_000) as f32 / 10_000.0;
    a + (b - a) * t
}
