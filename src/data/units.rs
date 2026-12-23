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
    /// Lobbed bomb: high arc, splash, usually sets things on fire.
    Bomb,
    /// Short-range lobbed acid/fire flask with small splash.
    Flask,
    /// Fireball called down from above the battlefield.
    Meteor,
    /// Spinning blade that flies forward and cuts through several enemies.
    Scythe,
    Orb,
}

impl AttackKind {
    pub fn is_ranged(self) -> bool {
        !matches!(self, AttackKind::Melee)
    }
}

/// On-hit status applied by a unit's attacks (or splash).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Effect {
    #[default]
    None,
    /// Damage over time.
    Burn { dps: f32, secs: f32 },
    /// Slowed movement and attack rate by `pct` (0..1).
    Chill { pct: f32, secs: f32 },
    /// Shoved away from the impact by `px`.
    Knock { px: f32 },
}

impl Effect {
    pub fn is_some(self) -> bool {
        !matches!(self, Effect::None)
    }
    pub fn label(self) -> &'static str {
        match self {
            Effect::None => "",
            Effect::Burn { .. } => "burn",
            Effect::Chill { .. } => "chill",
            Effect::Knock { .. } => "shove",
        }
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
    /// Minimum attack distance (siege blind spot). 0 = no blind spot.
    pub min_range: f32,
    pub speed: f32,
    pub attack: AttackKind,
    pub splash: f32,
    pub tower_mult: f32,
    pub can_hit_air: bool,
    pub can_hit_ground: bool,
    pub unlock_gems: u32,
    pub ascend_gems: u32,
    /// Gold-price weight for levels 1..9, sqrt(mana_cost / 10).
    pub gold_weight: f32,
    /// Crayon fill used when this class fights for the Color Tribe.
    pub color: [f32; 3],
    /// One-line role blurb shown in the shop.
    pub blurb: &'static str,
    /// Raiders ignore the front line: they dive past tanks toward ranged enemies.
    pub raider: bool,
    /// On-hit status applied by this unit's attacks.
    pub effect: Effect,
    /// How many enemies a projectile (scythe) can cut through.
    pub pierce: u32,
    /// Flat damage reduction per hit (bypassed by armor_pierce / Burn).
    pub armor: f32,
    /// Fraction damage reduction 0..0.6 (bypassed by armor_pierce / Burn).
    pub defense: f32,
    /// Chance 0..0.5 to dodge incoming non-true-strike attacks.
    pub evasion: f32,
    /// Base critical hit chance 0..1.
    pub crit_chance: f32,
    /// Ignores enemy armor and defense.
    pub armor_pierce: bool,
    /// Ignores enemy evasion (never misses).
    pub true_strike: bool,
    /// HP restored to an injured ally (or self) when attacking.
    pub heal_amt: f32,
}

pub struct TierDef {
    pub name: &'static str,
    pub hp_mult: f32,
    pub dmg_mult: f32,
    pub speed_mult: f32,
    pub range: Option<f32>,
    pub min_range: Option<f32>,
    pub atk_interval: Option<f32>,
    pub splash: Option<f32>,
    pub tower_mult: Option<f32>,
    pub attack: Option<AttackKind>,
    /// Overrides whether this form flies (hover, wings, melee swings miss).
    pub flying: Option<bool>,
    pub can_hit_air: Option<bool>,
    pub can_hit_ground: Option<bool>,
    pub effect: Option<Effect>,
    pub pierce: Option<u32>,
    pub armor: Option<f32>,
    pub defense: Option<f32>,
    pub evasion: Option<f32>,
    pub crit_chance: Option<f32>,
    pub armor_pierce: Option<bool>,
    pub true_strike: Option<bool>,
    pub heal_amt: Option<f32>,
}

const T1: TierDef = TierDef {
    name: "",
    hp_mult: 1.0,
    dmg_mult: 1.0,
    speed_mult: 1.0,
    range: None,
    min_range: None,
    atk_interval: None,
    splash: None,
    tower_mult: None,
    attack: None,
    flying: None,
    can_hit_air: None,
    can_hit_ground: None,
    effect: None,
    pierce: None,
    armor: None,
    defense: None,
    evasion: None,
    crit_chance: None,
    armor_pierce: None,
    true_strike: None,
    heal_amt: None,
};

static DEFS: [UnitDef; UNIT_COUNT] = [
    UnitDef {
        id: UnitId::Warrior,
        look: Look::Warrior,
        base_name: "Warrior",
        mana_cost: 10,
        cooldown: 0.70,
        hp: 67.0,
        dmg: 5.4,
        atk_interval: 0.80,
        range: 26.0,
        min_range: 0.0,
        speed: 95.0,
        attack: AttackKind::Melee,
        splash: 0.0,
        tower_mult: 1.00,
        can_hit_air: false,
        can_hit_ground: true,
        unlock_gems: 0,
        ascend_gems: 1,
        gold_weight: 1.00,
        color: [0.85, 0.23, 0.20],
        blurb: "Cheap ground frontline. Bodies now, bodies later - cannot hit fliers.",
        raider: false,
        effect: Effect::None,
        pierce: 0,
        armor: 0.5,
        defense: 0.0,
        evasion: 0.0,
        crit_chance: 0.08,
        armor_pierce: false,
        true_strike: false,
        heal_amt: 0.0,
    },
    UnitDef {
        id: UnitId::Ninja,
        look: Look::Ninja,
        base_name: "Ninja",
        mana_cost: 16,
        cooldown: 0.90,
        hp: 50.0,
        dmg: 10.4,
        atk_interval: 0.45,
        range: 28.0,
        min_range: 0.0,
        speed: 150.0,
        attack: AttackKind::Melee,
        splash: 0.0,
        tower_mult: 1.00,
        can_hit_air: false,
        can_hit_ground: true,
        unlock_gems: 2,
        ascend_gems: 1,
        gold_weight: 1.26,
        color: [0.40, 0.25, 0.80],
        blurb: "Fast melee raider. High dodge and crit vs ranged; blades burn.",
        raider: true,
        effect: Effect::Burn { dps: 1.5, secs: 2.0 },
        pierce: 0,
        armor: 0.0,
        defense: 0.0,
        evasion: 0.20,
        crit_chance: 0.14,
        armor_pierce: false,
        true_strike: false,
        heal_amt: 0.0,
    },
    UnitDef {
        id: UnitId::Gunner,
        look: Look::Gunner,
        base_name: "Gunner",
        mana_cost: 22,
        cooldown: 1.40,
        hp: 41.0,
        dmg: 7.0,
        atk_interval: 0.30,
        range: 145.0,
        min_range: 0.0,
        speed: 70.0,
        attack: AttackKind::Bullet,
        splash: 0.0,
        tower_mult: 1.00,
        can_hit_air: true,
        can_hit_ground: true,
        unlock_gems: 5,
        ascend_gems: 2,
        gold_weight: 1.55,
        color: [0.16, 0.62, 0.66],
        blurb: "Anti-air marksman. Never misses and crits fliers; fragile up close.",
        raider: false,
        effect: Effect::None,
        pierce: 0,
        armor: 0.0,
        defense: 0.0,
        evasion: 0.0,
        crit_chance: 0.12,
        armor_pierce: false,
        true_strike: true,
        heal_amt: 0.0,
    },
    UnitDef {
        id: UnitId::Cannon,
        look: Look::Cannon,
        base_name: "Cannon",
        mana_cost: 36,
        cooldown: 2.20,
        hp: 104.0,
        dmg: 16.6,
        atk_interval: 1.65,
        range: 195.0,
        min_range: 70.0,
        speed: 52.0,
        attack: AttackKind::Shell,
        splash: 45.0,
        tower_mult: 2.00,
        can_hit_air: false,
        can_hit_ground: true,
        unlock_gems: 8,
        ascend_gems: 3,
        gold_weight: 1.90,
        color: [0.93, 0.55, 0.13],
        blurb: "Armored ground siege. Crits armored foes; misses fliers and close units.",
        raider: false,
        effect: Effect::None,
        pierce: 0,
        armor: 2.0,
        defense: 0.12,
        evasion: 0.0,
        crit_chance: 0.08,
        armor_pierce: false,
        true_strike: false,
        heal_amt: 0.0,
    },
    UnitDef {
        id: UnitId::Wizard,
        look: Look::Wizard,
        base_name: "Black Wizard",
        mana_cost: 52,
        cooldown: 3.00,
        hp: 104.0,
        dmg: 16.5,
        atk_interval: 1.50,
        range: 175.0,
        min_range: 0.0,
        speed: 60.0,
        attack: AttackKind::Orb,
        splash: 55.0,
        tower_mult: 1.00,
        can_hit_air: true,
        can_hit_ground: true,
        unlock_gems: 12,
        ascend_gems: 5,
        gold_weight: 2.28,
        color: [0.55, 0.20, 0.62],
        blurb: "Area caster. Magic bypasses armor and dodge; Archwizard flies.",
        raider: false,
        effect: Effect::Chill { pct: 0.30, secs: 1.5 },
        pierce: 0,
        armor: 0.0,
        defense: 0.0,
        evasion: 0.0,
        crit_chance: 0.05,
        armor_pierce: true,
        true_strike: true,
        heal_amt: 0.0,
    },
    UnitDef {
        id: UnitId::Angel,
        look: Look::Angel,
        base_name: "Dark Angel",
        mana_cost: 76,
        cooldown: 4.00,
        hp: 76.0,
        dmg: 19.5,
        atk_interval: 1.05,
        range: 95.0,
        min_range: 0.0,
        speed: 125.0,
        attack: AttackKind::Scythe,
        splash: 0.0,
        tower_mult: 1.00,
        can_hit_air: true,
        can_hit_ground: true,
        unlock_gems: 18,
        ascend_gems: 7,
        gold_weight: 2.61,
        color: [0.90, 0.35, 0.55],
        blurb: "Flying skirmisher. Armor-piercing scythes; White/Sky Angels heal allies.",
        raider: true,
        effect: Effect::None,
        pierce: 2,
        armor: 0.0,
        defense: 0.0,
        evasion: 0.15,
        crit_chance: 0.12,
        armor_pierce: true,
        true_strike: false,
        heal_amt: 0.0,
    },
    UnitDef {
        id: UnitId::Golem,
        look: Look::Golem,
        base_name: "Stone Golem",
        mana_cost: 84,
        cooldown: 5.00,
        hp: 426.0,
        dmg: 21.5,
        atk_interval: 1.90,
        range: 34.0,
        min_range: 0.0,
        speed: 70.0,
        attack: AttackKind::Melee,
        splash: 0.0,
        tower_mult: 1.00,
        can_hit_air: false,
        can_hit_ground: true,
        unlock_gems: 26,
        ascend_gems: 10,
        gold_weight: 2.90,
        color: [0.45, 0.55, 0.30],
        blurb: "Heavy armored wall. Shrugs off chips; weak to magic and acid.",
        raider: false,
        effect: Effect::None,
        pierce: 0,
        armor: 5.0,
        defense: 0.20,
        evasion: 0.0,
        crit_chance: 0.05,
        armor_pierce: false,
        true_strike: false,
        heal_amt: 0.0,
    },
    UnitDef {
        id: UnitId::Goblin,
        look: Look::Goblin,
        base_name: "Green Goblin",
        mana_cost: 96,
        cooldown: 6.00,
        hp: 165.0,
        dmg: 27.5,
        atk_interval: 0.90,
        range: 52.0,
        min_range: 0.0,
        speed: 118.0,
        attack: AttackKind::Flask,
        splash: 28.0,
        tower_mult: 0.85,
        can_hit_air: false,
        can_hit_ground: true,
        unlock_gems: 36,
        ascend_gems: 13,
        gold_weight: 3.16,
        color: [0.30, 0.68, 0.28],
        blurb: "Acid bruiser. Armor-melting flasks burn clumps up close.",
        raider: false,
        effect: Effect::Burn { dps: 3.0, secs: 2.0 },
        pierce: 0,
        armor: 1.5,
        defense: 0.10,
        evasion: 0.08,
        crit_chance: 0.14,
        armor_pierce: true,
        true_strike: false,
        heal_amt: 0.0,
    },
];




static WARRIOR_TIERS: [TierDef; 3] = [
    TierDef { name: "Warrior", ..T1 },
    TierDef {
        name: "Spearman",
        hp_mult: 1.08,
        dmg_mult: 1.12,
        range: Some(34.0),
        ..T1
    },
    TierDef {
        name: "Shield Knight",
        hp_mult: 1.55,
        dmg_mult: 1.22,
        speed_mult: 0.92,
        range: Some(36.0),
        atk_interval: Some(0.85),
        splash: Some(24.0),
        armor: Some(4.0),
        defense: Some(0.18),
        heal_amt: Some(4.0),
        ..T1
    },
];
static NINJA_TIERS: [TierDef; 3] = [
    TierDef { name: "Ninja", ..T1 },
    TierDef {
        name: "Shadow Ninja",
        hp_mult: 1.05,
        dmg_mult: 1.12,
        range: Some(32.0),
        atk_interval: Some(0.41),
        effect: Some(Effect::Burn { dps: 2.5, secs: 3.0 }),
        ..T1
    },
    TierDef {
        name: "Storm Ninja",
        hp_mult: 1.15,
        dmg_mult: 1.20,
        speed_mult: 1.15,
        range: Some(36.0),
        atk_interval: Some(0.36),
        effect: Some(Effect::Burn { dps: 3.5, secs: 3.0 }),
        ..T1
    },
];
static GUNNER_TIERS: [TierDef; 3] = [
    TierDef { name: "Gunner", ..T1 },
    TierDef {
        name: "Rifleman",
        hp_mult: 1.05,
        dmg_mult: 1.12,
        range: Some(160.0),
        ..T1
    },
    TierDef {
        name: "Gatling Gunner",
        hp_mult: 1.15,
        dmg_mult: 0.70,
        speed_mult: 1.30,
        atk_interval: Some(0.18),
        range: Some(150.0),
        ..T1
    },
];
static CANNON_TIERS: [TierDef; 3] = [
    TierDef { name: "Cannon", ..T1 },
    TierDef {
        name: "Mortar",
        hp_mult: 1.0,
        dmg_mult: 1.12,
        range: Some(210.0),
        splash: Some(58.0),
        attack: Some(AttackKind::Bomb),
        effect: Some(Effect::Burn { dps: 5.0, secs: 2.5 }),
        ..T1
    },
    TierDef {
        name: "Siege Mortar",
        hp_mult: 1.0,
        dmg_mult: 1.32,
        range: Some(225.0),
        splash: Some(78.0),
        tower_mult: Some(2.4),
        attack: Some(AttackKind::Bomb),
        effect: Some(Effect::Burn { dps: 8.0, secs: 3.0 }),
        ..T1
    },
];
static WIZARD_TIERS: [TierDef; 3] = [
    TierDef { name: "Black Wizard", ..T1 },
    TierDef {
        name: "White Wizard",
        hp_mult: 1.08,
        dmg_mult: 1.12,
        range: Some(180.0),
        splash: Some(70.0),
        effect: Some(Effect::Knock { px: 46.0 }),
        ..T1
    },
    TierDef {
        name: "Archwizard",
        hp_mult: 1.15,
        dmg_mult: 1.22,
        range: Some(195.0),
        splash: Some(95.0),
        attack: Some(AttackKind::Meteor),
        flying: Some(true),
        effect: Some(Effect::Burn { dps: 12.0, secs: 3.0 }),
        ..T1
    },
];
static ANGEL_TIERS: [TierDef; 3] = [
    TierDef { name: "Dark Angel", flying: Some(true), ..T1 },
    TierDef {
        name: "White Angel",
        hp_mult: 1.08,
        dmg_mult: 1.10,
        speed_mult: 0.95,
        range: Some(105.0),
        pierce: Some(3),
        evasion: Some(0.18),
        heal_amt: Some(14.0),
        ..T1
    },
    TierDef {
        name: "Sky Angel",
        hp_mult: 1.10,
        dmg_mult: 1.10,
        speed_mult: 1.08,
        range: Some(115.0),
        pierce: Some(3),
        evasion: Some(0.22),
        heal_amt: Some(22.0),
        effect: Some(Effect::Chill { pct: 0.30, secs: 1.5 }),
        ..T1
    },
];
static GOLEM_TIERS: [TierDef; 3] = [
    TierDef { name: "Stone Golem", ..T1 },
    TierDef {
        name: "Veteran Golem",
        hp_mult: 1.15,
        dmg_mult: 1.12,
        range: Some(38.0),
        ..T1
    },
    TierDef {
        name: "Stone Colossus",
        hp_mult: 1.22,
        dmg_mult: 1.22,
        speed_mult: 1.06,
        range: Some(42.0),
        splash: Some(48.0),
        effect: Some(Effect::Knock { px: 28.0 }),
        ..T1
    },
];
static GOBLIN_TIERS: [TierDef; 3] = [
    TierDef { name: "Green Goblin", ..T1 },
    TierDef {
        name: "Hobgoblin",
        hp_mult: 1.12,
        dmg_mult: 1.15,
        range: Some(56.0),
        splash: Some(32.0),
        effect: Some(Effect::Burn { dps: 4.0, secs: 2.5 }),
        ..T1
    },
    TierDef {
        name: "Goblin King",
        hp_mult: 1.22,
        dmg_mult: 1.30,
        speed_mult: 1.06,
        range: Some(62.0),
        splash: Some(36.0),
        effect: Some(Effect::Burn { dps: 5.0, secs: 3.0 }),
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
    pub min_range: f32,
    pub speed: f32,
    pub splash: f32,
    pub tower_mult: f32,
    pub attack: AttackKind,
    pub flying: bool,
    pub can_hit_air: bool,
    pub can_hit_ground: bool,
    pub raider: bool,
    pub effect: Effect,
    pub pierce: u32,
    pub armor: f32,
    pub defense: f32,
    pub evasion: f32,
    pub crit_chance: f32,
    pub armor_pierce: bool,
    pub true_strike: bool,
    pub heal_amt: f32,
}

// ---------------------------------------------------------------- tuning overrides
//
// The bot-vs-bot tuner (examples/tune.rs) tries many candidate hp/damage multipliers in
// parallel. Overrides are thread-local and default to 1.0, so the shipped game always
// uses the numbers in `DEFS`. `examples/tune.rs` prints the multiplier it settled on.

#[derive(Clone, Copy)]
pub struct Tune {
    pub hp_mul: [f32; UNIT_COUNT],
    pub dmg_mul: [f32; UNIT_COUNT],
}

impl Default for Tune {
    fn default() -> Self {
        Tune { hp_mul: [1.0; UNIT_COUNT], dmg_mul: [1.0; UNIT_COUNT] }
    }
}

thread_local! {
    static TUNE: std::cell::RefCell<Tune> = std::cell::RefCell::new(Tune::default());
}

/// Set per-unit hp/damage multipliers for the current thread (balance tooling only).
pub fn set_tuning(t: Tune) {
    TUNE.with(|c| *c.borrow_mut() = t);
}

pub fn tuning() -> Tune {
    TUNE.with(|c| *c.borrow())
}

/// Resolve final numbers for a unit at a level. `hp_mult` / `dmg_mult` apply the
/// stage scaling used by the enemy ladder.
pub fn stats_at(id: UnitId, level: u8, hp_mult: f32, dmg_mult: f32) -> Stats {
    let d = def(id);
    let t = tier(id, level);
    let s = level_scale(level);
    let tune = tuning();
    let i = id.index();
    Stats {
        hp: d.hp * s * t.hp_mult * hp_mult * tune.hp_mul[i],
        dmg: d.dmg * s * t.dmg_mult * dmg_mult * tune.dmg_mul[i],
        atk_interval: t.atk_interval.unwrap_or(d.atk_interval),
        range: t.range.unwrap_or(d.range),
        min_range: t.min_range.unwrap_or(d.min_range),
        speed: d.speed * t.speed_mult,
        splash: t.splash.unwrap_or(d.splash),
        tower_mult: t.tower_mult.unwrap_or(d.tower_mult),
        attack: t.attack.unwrap_or(d.attack),
        flying: t.flying.unwrap_or(matches!(id, UnitId::Angel)),
        can_hit_air: t.can_hit_air.unwrap_or(d.can_hit_air),
        can_hit_ground: t.can_hit_ground.unwrap_or(d.can_hit_ground),
        raider: d.raider,
        effect: t.effect.unwrap_or(d.effect),
        pierce: t.pierce.unwrap_or(d.pierce),
        armor: t.armor.unwrap_or(d.armor),
        defense: t.defense.unwrap_or(d.defense),
        evasion: t.evasion.unwrap_or(d.evasion),
        crit_chance: t.crit_chance.unwrap_or(d.crit_chance),
        armor_pierce: t.armor_pierce.unwrap_or(d.armor_pierce),
        true_strike: t.true_strike.unwrap_or(d.true_strike),
        heal_amt: t.heal_amt.unwrap_or(d.heal_amt),
    }
}

/// True when the unit's form at `level` flies.
pub fn flying_at(id: UnitId, level: u8) -> bool {
    stats_at(id, level.max(1), 1.0, 1.0).flying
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

/// Mana refunded when an enemy unit of this class is killed.
pub fn mana_value(id: UnitId) -> u32 {
    ((def(id).mana_cost as f32) * 0.25).round().max(2.0) as u32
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
        assert_eq!(tier(UnitId::Warrior, 5).name, "Spearman");
        assert_eq!(tier(UnitId::Warrior, 10).name, "Shield Knight");
    }

    #[test]
    fn warrior_t3_stays_melee_and_cleaves() {
        assert_eq!(stats_at(UnitId::Warrior, 1, 1.0, 1.0).attack, AttackKind::Melee);
        assert_eq!(stats_at(UnitId::Warrior, 5, 1.0, 1.0).range, 34.0);
        let s = stats_at(UnitId::Warrior, 10, 1.0, 1.0);
        assert_eq!(s.attack, AttackKind::Melee);
        assert!(s.splash > 0.0);
        assert!(!s.can_hit_air);
    }

    #[test]
    fn level_scaling_is_eight_percent() {
        let a = stats_at(UnitId::Ninja, 1, 1.0, 1.0);
        let b = stats_at(UnitId::Gunner, 1, 1.0, 1.0);
        assert!((a.hp - def(UnitId::Ninja).hp).abs() < 0.01);
        assert!((b.dmg - def(UnitId::Gunner).dmg).abs() < 0.01);
        let s10 = stats_at(UnitId::Ninja, 10, 1.0, 1.0);
        // 1.72 level scale * 1.20 tier dmg
        assert!((s10.dmg - def(UnitId::Ninja).dmg * 1.72 * 1.20).abs() < 0.01);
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
