//! Permanent upgrade lines, the in-battle Mana Statue, and the tower bow curves.

use serde::{Deserialize, Serialize};

pub const META_COUNT: usize = 8;
pub const META_MAX_LEVEL: u8 = 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MetaId {
    BowPower,
    BowSpeed,
    BowRange,
    CastleHp,
    ManaMax,
    ManaRegen,
    GoldGain,
    CoolTime,
}

pub const ALL_META: [MetaId; META_COUNT] = [
    MetaId::BowPower,
    MetaId::ManaMax,
    MetaId::ManaRegen,
    MetaId::GoldGain,
    MetaId::CastleHp,
    MetaId::CoolTime,
    MetaId::BowSpeed,
    MetaId::BowRange,
];

impl MetaId {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn def(self) -> &'static MetaDef {
        meta_def(self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MetaGroup {
    Bow,
    Castle,
    Mana,
    Economy,
}

pub struct MetaDef {
    pub id: MetaId,
    pub name: &'static str,
    pub group: MetaGroup,
    pub base_cost: u32,
    /// Short "+10% arrow damage" style effect string.
    pub effect: &'static str,
    pub blurb: &'static str,
}

static META_DEFS: [MetaDef; META_COUNT] = [
    MetaDef {
        id: MetaId::BowPower,
        name: "Bow Power",
        group: MetaGroup::Bow,
        base_cost: 120,
        effect: "+10% arrow damage",
        blurb: "Turret levels 5/10/15/20 add pierce, twin nock, castle bonus, blast.",
    },
    MetaDef {
        id: MetaId::BowSpeed,
        name: "Bow Speed",
        group: MetaGroup::Bow,
        base_cost: 110,
        effect: "+6% fire rate",
        blurb: "More arrows in the air per second.",
    },
    MetaDef {
        id: MetaId::BowRange,
        name: "Bow Range",
        group: MetaGroup::Bow,
        base_cost: 100,
        effect: "+5% bow reach",
        blurb: "Reach further down the lane before the enemy arrives.",
    },
    MetaDef {
        id: MetaId::CastleHp,
        name: "Castle HP",
        group: MetaGroup::Castle,
        base_cost: 140,
        effect: "+12% tower health",
        blurb: "Buys you more seconds to claw a battle back.",
    },
    MetaDef {
        id: MetaId::ManaMax,
        name: "Mana Max",
        group: MetaGroup::Mana,
        base_cost: 130,
        effect: "+10% mana capacity",
        blurb: "Bigger reservoir for saving up a war chest.",
    },
    MetaDef {
        id: MetaId::ManaRegen,
        name: "Mana Regen",
        group: MetaGroup::Mana,
        base_cost: 150,
        effect: "+8% mana regen",
        blurb: "The engine of the whole army. Never a bad buy.",
    },
    MetaDef {
        id: MetaId::GoldGain,
        name: "Gold Gain",
        group: MetaGroup::Economy,
        base_cost: 160,
        effect: "+8% gold earned",
        blurb: "More gold from every kill and every clear.",
    },
    MetaDef {
        id: MetaId::CoolTime,
        name: "Cool Time",
        group: MetaGroup::Economy,
        base_cost: 180,
        effect: "-3% unit cooldowns",
        blurb: "Cards come back faster. Caps at -60%.",
    },
];

pub fn meta_def(id: MetaId) -> &'static MetaDef {
    &META_DEFS[id.index()]
}

fn round5(x: f32) -> u32 {
    ((x / 5.0).round() * 5.0) as u32
}

/// Cost of the next level for a line currently at `level` (0..=19).
pub fn meta_cost(id: MetaId, level: u8) -> u32 {
    round5(meta_def(id).base_cost as f32 * (1.0 + 0.85 * level as f32))
}

pub fn meta_value_text(id: MetaId, level: u8) -> String {
    match id {
        MetaId::BowPower => format!("Bow damage {}", (bow_damage(level)).round() as u32),
        MetaId::BowSpeed => format!("Shots every {:.2}s", bow_interval(level)),
        MetaId::BowRange => format!("Reach {} px", bow_range_px(level).round() as u32),
        MetaId::CastleHp => format!("Tower HP {}", castle_hp(level).round() as u32),
        MetaId::ManaMax => format!("Max mana {}", (BASE_MANA_CAP * mana_cap_mult(level)).round() as u32),
        MetaId::ManaRegen => format!("{:.1} mana/s", BASE_MANA_REGEN * mana_regen_mult(level)),
        MetaId::GoldGain => format!("+{:.0}% gold", (gold_mult(level) - 1.0) * 100.0),
        MetaId::CoolTime => format!("Cooldowns -{:.0}%", (1.0 - cooldown_mult(level)) * 100.0),
    }
}

// ---------------------------------------------------------------- mana

pub const BASE_MANA_CAP: f32 = 120.0;
pub const BASE_MANA_REGEN: f32 = 7.0;
pub const START_MANA_FRACTION: f32 = 0.35;

pub fn mana_cap_mult(level: u8) -> f32 {
    1.0 + 0.10 * level.min(META_MAX_LEVEL) as f32
}

pub fn mana_regen_mult(level: u8) -> f32 {
    1.0 + 0.08 * level.min(META_MAX_LEVEL) as f32
}

// ---------------------------------------------------------------- gold / cooldown / castle

pub fn gold_mult(level: u8) -> f32 {
    1.0 + 0.08 * level.min(META_MAX_LEVEL) as f32
}

pub fn cooldown_mult(level: u8) -> f32 {
    (1.0 - 0.03 * level.min(META_MAX_LEVEL) as f32).max(0.4)
}

pub const BASE_CASTLE_HP: f32 = 1200.0;

pub fn castle_hp(level: u8) -> f32 {
    BASE_CASTLE_HP * (1.0 + 0.12 * level.min(META_MAX_LEVEL) as f32)
}

// ---------------------------------------------------------------- bow

pub const BOW_BASE_DAMAGE: f32 = 24.0;
pub const BOW_BASE_INTERVAL: f32 = 0.80;
pub const BOW_BASE_RANGE: f32 = 520.0;
pub const BOW_TOWER_BONUS_MULT: f32 = 1.5;
pub const BOW_BLAST_RADIUS: f32 = 40.0;

pub fn bow_damage(level: u8) -> f32 {
    BOW_BASE_DAMAGE * (1.0 + 0.11 * level.min(META_MAX_LEVEL) as f32)
}

pub fn bow_interval(level: u8) -> f32 {
    BOW_BASE_INTERVAL / (1.0 + 0.06 * level.min(META_MAX_LEVEL) as f32)
}

pub fn bow_range_px(level: u8) -> f32 {
    BOW_BASE_RANGE * (1.0 + 0.05 * level.min(META_MAX_LEVEL) as f32)
}

pub fn bow_pierce(level: u8) -> u32 {
    if level >= 10 {
        2
    } else if level >= 5 {
        1
    } else {
        0
    }
}

pub fn bow_tower_bonus(level: u8) -> f32 {
    if level >= 15 {
        BOW_TOWER_BONUS_MULT
    } else {
        1.0
    }
}

pub fn bow_splash(level: u8) -> f32 {
    if level >= 20 {
        BOW_BLAST_RADIUS
    } else {
        0.0
    }
}

// ---------------------------------------------------------------- in-battle mana statue

pub const STATUE_MAX_LEVEL: u8 = 5;
pub const STATUE_COSTS: [u32; 5] = [45, 80, 130, 200, 300];

/// Mana price of the next statue level, or None when maxed.
pub fn statue_cost(level: u8) -> Option<u32> {
    STATUE_COSTS.get(level as usize).copied()
}

pub fn statue_cap_mult(level: u8) -> f32 {
    1.0 + 0.10 * level.min(STATUE_MAX_LEVEL) as f32
}

pub fn statue_regen_mult(level: u8) -> f32 {
    1.0 + 0.15 * level.min(STATUE_MAX_LEVEL) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_costs_rise() {
        for id in ALL_META {
            let mut last = 0;
            for l in 0..META_MAX_LEVEL {
                let c = meta_cost(id, l);
                assert!(c > last, "{:?} level {} not rising", id, l);
                last = c;
            }
        }
    }

    #[test]
    fn bow_tower_breakpoints() {
        assert_eq!(bow_pierce(0), 0);
        assert_eq!(bow_pierce(5), 1);
        assert_eq!(bow_pierce(10), 2);
        assert_eq!(bow_tower_bonus(14), 1.0);
        assert!((bow_tower_bonus(15) - 1.5).abs() < 1e-6);
        assert_eq!(bow_splash(19), 0.0);
        assert!(bow_splash(20) > 0.0);
    }

    #[test]
    fn statue_table_has_five_levels() {
        assert_eq!(statue_cost(0), Some(45));
        assert_eq!(statue_cost(4), Some(300));
        assert_eq!(statue_cost(5), None);
    }

    #[test]
    fn cooldown_floor() {
        assert!((cooldown_mult(20) - 0.4).abs() < 1e-6);
        assert!((cooldown_mult(0) - 1.0).abs() < 1e-6);
    }
}
