//! Unit roster: eight classes, three tier forms each, and all derived stat math.
//! Pure data — no engine imports, no platform imports.

use serde::{Deserialize, Serialize};

pub const UNIT_COUNT: usize = 8;
pub const MAX_LEVEL: u8 = 10;
pub const LOADOUT_SLOTS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum UnitId {
    Warrior,
    Ninja,
    Gunner,
    Cannon,
    Wizard,
    Angel,
    Golem,
    Goblin,
}

pub const ALL_UNITS: [UnitId; UNIT_COUNT] = [
    UnitId::Warrior,
    UnitId::Ninja,
    UnitId::Gunner,
    UnitId::Cannon,
    UnitId::Wizard,
    UnitId::Angel,
    UnitId::Golem,
    UnitId::Goblin,
];

impl UnitId {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn from_index(i: usize) -> Option<UnitId> {
        ALL_UNITS.get(i).copied()
    }
    pub fn def(self) -> &'static UnitDef {
        def(self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttackKind {
    Melee,
    Bullet,
    Shell,
    Orb,
}

impl AttackKind {
    pub fn is_ranged(self) -> bool {
        !matches!(self, AttackKind::Melee)
    }
}

/// How a unit looks on the page. Renderer switches on this.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Warrior,
    Ninja,
    Gunner,
    Cannon,
    Wizard,
    Angel,
    Golem,
    Goblin,
}

pub struct UnitDef {
    pub id: UnitId,
    pub look: Look,
    pub base_name: &'static str,
    pub mana_cost: u32,
    pub cooldown: f32,
    pub hp: f32,
    pub dmg: f32,
    pub atk_interval: f32,
    pub range: f32,
    pub speed: f32,
    pub attack: AttackKind,
    pub splash: f32,
    pub tower_mult: f32,
    pub unlock_gems: u32,
    pub ascend_gems: u32,
    /// Gold-price weight for levels 1..9, sqrt(mana_cost / 10).
    pub gold_weight: f32,
    /// Crayon fill used when this class fights for the Color Tribe.
    pub color: [f32; 3],
    /// One-line role blurb shown in the shop.
    pub blurb: &'static str,
}

pub struct TierDef {
    pub name: &'static str,
    pub hp_mult: f32,
    pub dmg_mult: f32,
    pub speed_mult: f32,
    pub range: Option<f32>,
    pub atk_interval: Option<f32>,
    pub splash: Option<f32>,
    pub tower_mult: Option<f32>,
    pub attack: Option<AttackKind>,
}

const T1: TierDef = TierDef {
    name: "",
    hp_mult: 1.0,
    dmg_mult: 1.0,
    speed_mult: 1.0,
    range: None,
    atk_interval: None,
    splash: None,
    tower_mult: None,
    attack: None,
};

static DEFS: [UnitDef; UNIT_COUNT] = [
    UnitDef {
        id: UnitId::Warrior,
        look: Look::Warrior,
        base_name: "Warrior",
        mana_cost: 10,
        cooldown: 0.70,
        hp: 60.0,
        dmg: 8.0,
        atk_interval: 0.80,
        range: 26.0,
        speed: 95.0,
        attack: AttackKind::Melee,
        splash: 0.0,
        tower_mult: 1.0,
        unlock_gems: 0,
        ascend_gems: 1,
        gold_weight: 1.00,
        color: [0.85, 0.23, 0.20],
        blurb: "Cheap, quick to call, never wasted.",
    },
    UnitDef {
        id: UnitId::Ninja,
        look: Look::Ninja,
        base_name: "Ninja",
        mana_cost: 16,
        cooldown: 0.90,
        hp: 54.0,
        dmg: 13.0,
        atk_interval: 0.45,
        range: 28.0,
        speed: 155.0,
        attack: AttackKind::Melee,
        splash: 0.0,
        tower_mult: 1.0,
        unlock_gems: 3,
        ascend_gems: 1,
        gold_weight: 1.26,
        color: [0.40, 0.25, 0.80],
        blurb: "Fastest runner. Spam him and he is everywhere.",
    },
    UnitDef {
        id: UnitId::Gunner,
        look: Look::Gunner,
        base_name: "Gunner",
        mana_cost: 22,
        cooldown: 1.40,
        hp: 50.0,
        dmg: 8.5,
        atk_interval: 0.28,
        range: 135.0,
        speed: 70.0,
        attack: AttackKind::Bullet,
        splash: 0.0,
        tower_mult: 1.0,
        unlock_gems: 6,
        ascend_gems: 2,
        gold_weight: 1.55,
        color: [0.16, 0.62, 0.66],
        blurb: "Long arm, steady chip damage from behind the line.",
    },
    UnitDef {
        id: UnitId::Cannon,
        look: Look::Cannon,
        base_name: "Cannon",
        mana_cost: 36,
        cooldown: 2.20,
        hp: 100.0,
        dmg: 20.0,
        atk_interval: 1.70,
        range: 165.0,
        speed: 52.0,
        attack: AttackKind::Shell,
        splash: 45.0,
        tower_mult: 2.0,
        unlock_gems: 10,
        ascend_gems: 3,
        gold_weight: 1.90,
        color: [0.93, 0.55, 0.13],
        blurb: "Slow siege gun. Loves castles and clumps of enemies.",
    },
    UnitDef {
        id: UnitId::Wizard,
        look: Look::Wizard,
        base_name: "Black Wizard",
        mana_cost: 52,
        cooldown: 3.00,
        hp: 95.0,
        dmg: 24.0,
        atk_interval: 1.50,
        range: 175.0,
        speed: 60.0,
        attack: AttackKind::Orb,
        splash: 55.0,
        tower_mult: 1.0,
        unlock_gems: 16,
        ascend_gems: 5,
        gold_weight: 2.28,
        color: [0.55, 0.20, 0.62],
        blurb: "Area caster. One orb erases a row of warriors.",
    },
    UnitDef {
        id: UnitId::Angel,
        look: Look::Angel,
        base_name: "Dark Angel",
        mana_cost: 76,
        cooldown: 4.00,
        hp: 118.0,
        dmg: 27.0,
        atk_interval: 1.25,
        range: 185.0,
        speed: 120.0,
        attack: AttackKind::Orb,
        splash: 45.0,
        tower_mult: 1.0,
        unlock_gems: 24,
        ascend_gems: 7,
        gold_weight: 2.61,
        color: [0.90, 0.35, 0.55],
        blurb: "Flying striker. Fast, long reach, hits hard.",
    },
    UnitDef {
        id: UnitId::Golem,
        look: Look::Golem,
        base_name: "Stone Golem",
        mana_cost: 84,
        cooldown: 5.00,
        hp: 380.0,
        dmg: 28.0,
        atk_interval: 1.90,
        range: 34.0,
        speed: 78.0,
        attack: AttackKind::Melee,
        splash: 0.0,
        tower_mult: 1.0,
        unlock_gems: 34,
        ascend_gems: 10,
        gold_weight: 2.90,
        color: [0.45, 0.55, 0.30],
        blurb: "Walking wall. Soaks arrows so your casters can work.",
    },
    UnitDef {
        id: UnitId::Goblin,
        look: Look::Goblin,
        base_name: "Green Goblin",
        mana_cost: 108,
        cooldown: 6.00,
        hp: 260.0,
        dmg: 32.0,
        atk_interval: 0.95,
        range: 155.0,
        speed: 110.0,
        attack: AttackKind::Bullet,
        splash: 35.0,
        tower_mult: 1.0,
        unlock_gems: 46,
        ascend_gems: 13,
        gold_weight: 3.16,
        color: [0.30, 0.68, 0.28],
        blurb: "Elite closer. Expensive, and worth every drop of mana.",
    },
];

static WARRIOR_TIERS: [TierDef; 3] = [
    TierDef { name: "Warrior", ..T1 },
    TierDef {
        name: "Veteran Warrior",
        hp_mult: 1.10,
        dmg_mult: 1.15,
        range: Some(44.0),
        ..T1
    },
    TierDef {
        name: "Robin Hood",
        hp_mult: 1.20,
        dmg_mult: 1.00,
        speed_mult: 0.80,
        range: Some(150.0),
        atk_interval: Some(0.90),
        attack: Some(AttackKind::Bullet),
        ..T1
    },
];
static NINJA_TIERS: [TierDef; 3] = [
    TierDef { name: "Ninja", ..T1 },
    TierDef {
        name: "Shadow Ninja",
        hp_mult: 1.0,
        dmg_mult: 1.15,
        range: Some(70.0),
        atk_interval: Some(0.40),
        attack: Some(AttackKind::Bullet),
        ..T1
    },
    TierDef {
        name: "Storm Ninja",
        hp_mult: 1.0,
        dmg_mult: 1.30,
        speed_mult: 1.10,
        range: Some(130.0),
        atk_interval: Some(0.40),
        attack: Some(AttackKind::Bullet),
        ..T1
    },
];
static GUNNER_TIERS: [TierDef; 3] = [
    TierDef { name: "Gunner", ..T1 },
    TierDef {
        name: "Rifleman",
        hp_mult: 1.0,
        dmg_mult: 1.20,
        range: Some(150.0),
        ..T1
    },
    TierDef {
        name: "Gatling Gunner",
        hp_mult: 1.15,
        dmg_mult: 0.95,
        speed_mult: 1.60,
        atk_interval: Some(0.18),
        ..T1
    },
];
static CANNON_TIERS: [TierDef; 3] = [
    TierDef { name: "Cannon", ..T1 },
    TierDef {
        name: "Mortar",
        hp_mult: 1.0,
        dmg_mult: 1.20,
        range: Some(200.0),
        splash: Some(60.0),
        ..T1
    },
    TierDef {
        name: "Siege Mortar",
        hp_mult: 1.0,
        dmg_mult: 1.35,
        splash: Some(85.0),
        tower_mult: Some(2.5),
        ..T1
    },
];
static WIZARD_TIERS: [TierDef; 3] = [
    TierDef { name: "Black Wizard", ..T1 },
    TierDef {
        name: "White Wizard",
        hp_mult: 1.10,
        dmg_mult: 1.20,
        splash: Some(70.0),
        ..T1
    },
    TierDef {
        name: "Archwizard",
        hp_mult: 1.10,
        dmg_mult: 1.40,
        range: Some(195.0),
        splash: Some(100.0),
        ..T1
    },
];
static ANGEL_TIERS: [TierDef; 3] = [
    TierDef { name: "Dark Angel", ..T1 },
    TierDef {
        name: "White Angel",
        hp_mult: 1.25,
        dmg_mult: 1.25,
        speed_mult: 0.90,
        ..T1
    },
    TierDef {
        name: "Sky Angel",
        hp_mult: 1.25,
        dmg_mult: 1.40,
        speed_mult: 1.15,
        splash: Some(60.0),
        ..T1
    },
];
static GOLEM_TIERS: [TierDef; 3] = [
    TierDef { name: "Stone Golem", ..T1 },
    TierDef {
        name: "Veteran Golem",
        hp_mult: 1.20,
        dmg_mult: 1.20,
        range: Some(40.0),
        ..T1
    },
    TierDef {
        name: "Stone Colossus",
        hp_mult: 1.35,
        dmg_mult: 1.35,
        speed_mult: 1.10,
        splash: Some(40.0),
        ..T1
    },
];
static GOBLIN_TIERS: [TierDef; 3] = [
    TierDef { name: "Green Goblin", ..T1 },
    TierDef {
        name: "Hobgoblin",
        hp_mult: 1.20,
        dmg_mult: 1.20,
        splash: Some(45.0),
        ..T1
    },
    TierDef {
        name: "Goblin King",
        hp_mult: 1.35,
        dmg_mult: 1.40,
        speed_mult: 1.10,
        splash: Some(55.0),
        ..T1
    },
];

pub fn def(id: UnitId) -> &'static UnitDef {
    &DEFS[id.index()]
}

fn tiers(id: UnitId) -> &'static [TierDef; 3] {
    match id {
        UnitId::Warrior => &WARRIOR_TIERS,
        UnitId::Ninja => &NINJA_TIERS,
        UnitId::Gunner => &GUNNER_TIERS,
        UnitId::Cannon => &CANNON_TIERS,
        UnitId::Wizard => &WIZARD_TIERS,
        UnitId::Angel => &ANGEL_TIERS,
        UnitId::Golem => &GOLEM_TIERS,
        UnitId::Goblin => &GOBLIN_TIERS,
    }
}

/// Tier index 0, 1, 2 for a given level (1..=10).
pub fn tier_index(level: u8) -> usize {
    let l = level.clamp(1, MAX_LEVEL);
    if l >= 10 {
        2
    } else if l >= 5 {
        1
    } else {
        0
    }
}

pub fn tier(id: UnitId, level: u8) -> &'static TierDef {
    &tiers(id)[tier_index(level)]
}

pub fn level_scale(level: u8) -> f32 {
    let l = level.clamp(1, MAX_LEVEL) as f32;
    1.0 + 0.08 * (l - 1.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub hp: f32,
    pub dmg: f32,
    pub atk_interval: f32,
    pub range: f32,
    pub speed: f32,
    pub splash: f32,
    pub tower_mult: f32,
    pub attack: AttackKind,
    pub flying: bool,
}

/// Resolve final numbers for a unit at a level. `hp_mult` / `dmg_mult` apply the
/// stage scaling used by the enemy ladder.
pub fn stats_at(id: UnitId, level: u8, hp_mult: f32, dmg_mult: f32) -> Stats {
    let d = def(id);
    let t = tier(id, level);
    let s = level_scale(level);
    Stats {
        hp: d.hp * s * t.hp_mult * hp_mult,
        dmg: d.dmg * s * t.dmg_mult * dmg_mult,
        atk_interval: t.atk_interval.unwrap_or(d.atk_interval),
        range: t.range.unwrap_or(d.range),
        speed: d.speed * t.speed_mult,
        splash: t.splash.unwrap_or(d.splash),
        tower_mult: t.tower_mult.unwrap_or(d.tower_mult),
        attack: t.attack.unwrap_or(d.attack),
        flying: matches!(id, UnitId::Angel),
    }
}

/// Name the unit will carry at `level` (used for "next: Veteran Warrior" previews).
pub fn unit_tier_after(id: UnitId, level: u8) -> &'static str {
    tier(id, level).name
}

pub fn display_name(id: UnitId, level: u8) -> &'static str {
    let l = if level == 0 { 1 } else { level };
    tier(id, l).name
}

fn round5(x: f32) -> u32 {
    ((x / 5.0).round() * 5.0) as u32
}

/// Gold needed to step from `level` to `level + 1` (level 1..=9). The final
/// step also requires `ascend_gems`.
pub fn level_up_cost(id: UnitId, level: u8) -> u32 {
    let l = level as f32;
    round5((60.0 + 50.0 * l) * def(id).gold_weight)
}

/// Total gold to bring a freshly unlocked unit to `level` (currently at 1).
pub fn gold_to_level(id: UnitId, from: u8, to: u8) -> u32 {
    let mut total = 0;
    let mut l = from;
    while l < to {
        total += level_up_cost(id, l);
        l += 1;
    }
    total
}

/// Gold dropped by an enemy unit of this class on this stage.
pub fn gold_value(id: UnitId, stage: u32, gold_mult: f32) -> u32 {
    let s = stage.max(1) as f32;
    ((2.0 + 0.28 * def(id).mana_cost as f32) * (1.0 + 0.035 * (s - 1.0)) * gold_mult).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_boundaries() {
        assert_eq!(tier_index(1), 0);
        assert_eq!(tier_index(4), 0);
        assert_eq!(tier_index(5), 1);
        assert_eq!(tier_index(9), 1);
        assert_eq!(tier_index(10), 2);
        assert_eq!(tier(UnitId::Warrior, 5).name, "Veteran Warrior");
        assert_eq!(tier(UnitId::Warrior, 10).name, "Robin Hood");
    }

    #[test]
    fn warrior_t3_becomes_ranged() {
        assert_eq!(stats_at(UnitId::Warrior, 1, 1.0, 1.0).attack, AttackKind::Melee);
        assert_eq!(stats_at(UnitId::Warrior, 5, 1.0, 1.0).range, 44.0);
        let s = stats_at(UnitId::Warrior, 10, 1.0, 1.0);
        assert_eq!(s.attack, AttackKind::Bullet);
        assert!(s.range > 100.0);
    }

    #[test]
    fn level_scaling_is_eight_percent() {
        let a = stats_at(UnitId::Ninja, 1, 1.0, 1.0);
        let b = stats_at(UnitId::Gunner, 1, 1.0, 1.0);
        assert!((a.hp - def(UnitId::Ninja).hp).abs() < 0.01);
        assert!((b.dmg - def(UnitId::Gunner).dmg).abs() < 0.01);
        let s10 = stats_at(UnitId::Ninja, 10, 1.0, 1.0);
        // 1.72 level scale * 1.30 tier dmg
        assert!((s10.dmg - def(UnitId::Ninja).dmg * 1.72 * 1.30).abs() < 0.01);
    }

    #[test]
    fn unlock_prices_are_monotonic() {
        let mut last = 0;
        for id in ALL_UNITS.iter().skip(1) {
            assert!(def(*id).unlock_gems > last, "{:?} unlock not increasing", id);
            last = def(*id).unlock_gems;
        }
        assert_eq!(def(UnitId::Warrior).unlock_gems, 0);
    }

    #[test]
    fn gold_costs_rise_with_level() {
        for id in ALL_UNITS {
            let mut last = 0;
            for l in 1..10 {
                let c = level_up_cost(id, l);
                assert!(c > last, "{:?} level {} cost not rising", id, l);
                assert_eq!(c % 5, 0);
                last = c;
            }
        }
    }
}
