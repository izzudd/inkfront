//! Entity records for units, projectiles and arrows.

use crate::data::units::{AttackKind, Effect, UnitId};
use crate::sim::types::{Team, LANES};

#[derive(Clone, Debug)]
pub struct Unit {
    pub id: u32,
    pub team: Team,
    pub kind: UnitId,
    pub tier: u8,
    pub level: u8,
    pub x: f32,
    pub lane: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub dmg: f32,
    pub atk_interval: f32,
    pub range: f32,
    pub min_range: f32,
    pub speed: f32,
    pub splash: f32,
    pub tower_mult: f32,
    pub attack: AttackKind,
    pub flying: bool,
    pub can_hit_air: bool,
    pub can_hit_ground: bool,
    /// Dives past tanks toward ranged enemies (Ninja, Angel).
    pub raider: bool,
    /// On-hit status this unit's attacks carry.
    pub effect: Effect,
    /// Enemies a scythe projectile can cut through.
    pub pierce: u32,
    pub armor: f32,
    pub defense: f32,
    pub evasion: f32,
    pub crit_chance: f32,
    pub armor_pierce: bool,
    pub true_strike: bool,
    pub heal_amt: f32,
    /// Remaining burn time / damage per second while burning.
    pub burn_t: f32,
    pub burn_dps: f32,
    /// Remaining chill time / slow fraction while chilled.
    pub chill_t: f32,
    pub chill_pct: f32,
    pub atk_cd: f32,
    pub swing: f32,
    pub hit_flash: f32,
    pub walk_dist: f32,
    pub is_moving: bool,
    pub dead: bool,
    pub spawned_at: f32,
    pub target: Option<u32>,
    pub tower_target: bool,
}

impl Unit {
    pub fn is_attacking(&self) -> bool {
        self.swing > 0.0
    }
    /// Height of the unit's feet above the ground lane.
    pub fn altitude(&self) -> f32 {
        if self.flying {
            crate::sim::types::FLY_ALTITUDE
        } else {
            0.0
        }
    }
    /// Approximate body height in px, used by the renderer and bow collision.
    pub fn body_h(&self) -> f32 {
        match self.kind {
            UnitId::Golem => 74.0,
            UnitId::Goblin => 58.0,
            UnitId::Cannon => 46.0,
            _ => 46.0,
        }
    }
    pub fn lane_index(&self) -> usize {
        (self.lane as usize) % LANES
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShotKind {
    Bullet,
    Orb,
    Shell,
    /// High-arcing bomb that explodes on landing (may also burn).
    Bomb,
    /// Short-range lobbed acid/fire flask with small splash.
    Flask,
    /// Fireball falling from the sky onto the target.
    Meteor,
    /// Spinning blade that flies forward and cuts through several enemies.
    Scythe,
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub id: u32,
    pub team: Team,
    pub kind: ShotKind,
    pub x: f32,
    pub h: f32,
    pub target: Option<u32>,
    pub target_tower: bool,
    pub tx: f32,
    pub th: f32,
    pub can_hit_air: bool,
    pub can_hit_ground: bool,
    pub armor_pierce: bool,
    pub true_strike: bool,
    pub crit_chance: f32,
    pub attacker_kind: UnitId,
    pub speed: f32,
    pub dmg: f32,
    pub splash: f32,
    pub tower_mult: f32,
    /// Status applied on impact.
    pub effect: Effect,
    /// Enemies left that a scythe can still cut through.
    pub pierce_left: u32,
    /// Distance travelled so far / maximum distance (scythes).
    pub travel: f32,
    pub max_travel: f32,
    /// Units already hit by this projectile.
    pub hit: Vec<u32>,
    /// Flight direction along the lane axis.
    pub dir: f32,
    pub t: f32,
    pub flight: f32,
    pub start_x: f32,
    pub start_h: f32,
    pub arc: f32,
    pub dead: bool,
}

#[derive(Clone, Debug)]
pub struct Arrow {
    pub x: f32,
    pub h: f32,
    pub vx: f32,
    pub vh: f32,
    pub dmg: f32,
    pub pierce: u32,
    pub tower_bonus: f32,
    pub splash: f32,
    pub hit: Vec<u32>,
    pub hit_tower: bool,
    pub dead: bool,
    pub age: f32,
}
