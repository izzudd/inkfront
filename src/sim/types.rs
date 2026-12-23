//! Shared simulation vocabulary: teams, outcomes, events, layout constants.

pub const VIEW_W: f32 = 1280.0;

/// Runtime view width: wider screens show more of the battlefield instead of black bars.
static DYN_VIEW_W: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Width of the visible lane window in world pixels (>= VIEW_W, <= WORLD_W).
pub fn view_w() -> f32 {
    let b = DYN_VIEW_W.load(std::sync::atomic::Ordering::Relaxed);
    if b == 0 {
        VIEW_W
    } else {
        f32::from_bits(b)
    }
}

/// Set by the frame loop each time the window size changes.
pub fn set_view_w(w: f32) {
    DYN_VIEW_W.store(w.clamp(VIEW_W, WORLD_W).to_bits(), std::sync::atomic::Ordering::Relaxed);
}
pub const VIEW_H: f32 = 720.0;
/// Full scrollable battlefield width (Cartoon Wars style).
pub const WORLD_W: f32 = 2048.0;

/// Logical layout in sim space. y is "height above ground"; the renderer maps it.
pub const GROUND_Y: f32 = 512.0; // screen y of the lane ground line
pub const PLAYER_TOWER_X: f32 = 96.0;
pub const ENEMY_TOWER_X: f32 = WORLD_W - 96.0;
pub const TOWER_HALF_W: f32 = 44.0;
pub const PLAYER_FRONT: f32 = PLAYER_TOWER_X + TOWER_HALF_W;
pub const ENEMY_FRONT: f32 = ENEMY_TOWER_X - TOWER_HALF_W;
pub const LANES: usize = 5;
pub const LANE_SPREAD: f32 = 5.5;
pub const MAX_ALIVE_PLAYER: usize = 48;
pub const MAX_STEP: f32 = 1.0 / 60.0;
pub const GLOBAL_LOCK: f32 = 0.10;
/// How far past its attack range a raider will chase a ranged enemy.
pub const RAIDER_DIVE_REACH: f32 = 190.0;
pub const TRICKLE_GOLD_PER_SEC: f32 = 0.5;
pub const BOW_X: f32 = 146.0;
pub const BOW_H: f32 = 196.0;
pub const BOW_ARROW_SPEED: f32 = 760.0;
pub const BOW_GRAVITY: f32 = 520.0;
/// Screen height above the ground lane for flying units.
pub const FLY_ALTITUDE: f32 = 80.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Team {
    Player,
    Enemy,
}

impl Team {
    pub fn opponent(self) -> Team {
        match self {
            Team::Player => Team::Enemy,
            Team::Enemy => Team::Player,
        }
    }
    /// +1 for player units (they march right), -1 for enemy units.
    pub fn dir(self) -> f32 {
        match self {
            Team::Player => 1.0,
            Team::Enemy => -1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Victory,
    Defeat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DamageSource {
    Unit,
    Bow,
    /// Damage over time from a burn / poison.
    Burn,
}

#[derive(Clone, Debug)]
pub enum SimEvent {
    Spawned { team: Team, id: u32, kind: crate::data::units::UnitId },
    Died { team: Team, id: u32, kind: crate::data::units::UnitId, x: f32, lane: u8, gold: u32 },
    Hit { x: f32, lane: u8, amount: f32, heavy: bool },
    TowerHit { team: Team, amount: f32, heavy: bool },
    ArrowFired { x: f32, h: f32 },
    ArrowHit { x: f32, h: f32 },
    ShellImpact { x: f32, h: f32, splash: f32 },
    MeteorImpact { x: f32, splash: f32 },
    Frost { x: f32, h: f32 },
    Gust { x: f32, h: f32 },
    FlaskImpact { x: f32, h: f32, splash: f32 },
    MeleeSlash { x: f32, lane: u8, altitude: f32, dir: f32, heavy: bool },
    MuzzleFlash { x: f32, h: f32, dir: f32 },
    Miss { x: f32, lane: u8, altitude: f32 },
    Crit { x: f32, lane: u8, altitude: f32, amount: f32 },
    Heal { x: f32, lane: u8, altitude: f32, amount: f32 },
    ManaGain { x: f32, lane: u8, amount: u32 },
    StatueUpgraded { level: u8 },
    FrenzyStarted,
    Outcome(Outcome),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BattleStats {
    pub units_spawned: u32,
    pub kills: u32,
    pub bow_damage: f32,
    pub unit_damage: f32,
    pub tower_damage: f32,
    pub arrows_fired: u32,
    pub bow_hits: u32,
    pub damage_taken: f32,
}
