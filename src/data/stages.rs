//! Endless ladder: per-stage enemy scaling, tempo cycle, roster unlocks and rewards.

use super::units::{UnitId, ALL_UNITS};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tempo {
    #[default]
    Balanced,
    Swarm,
    Siege,
    Elite,
}

impl Tempo {
    pub fn label(self) -> &'static str {
        match self {
            Tempo::Balanced => "Balanced",
            Tempo::Swarm => "Swarm",
            Tempo::Siege => "Siege",
            Tempo::Elite => "Elite",
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            Tempo::Balanced => "A bit of everything.",
            Tempo::Swarm => "Cheap bodies, fast cadence. Bring area damage.",
            Tempo::Siege => "Heavy hitters in small numbers. Break the push.",
            Tempo::Elite => "Slow build-up, then big monsters. Hold your bow.",
        }
    }
    /// Seconds between enemy deployment decisions.
    pub fn think_interval(self) -> f32 {
        match self {
            Tempo::Balanced => 0.90,
            Tempo::Swarm => 0.55,
            Tempo::Siege => 1.45,
            Tempo::Elite => 1.70,
        }
    }
}

/// Stage 1 is Balanced; the cycle then runs Swarm, Siege, Elite.
pub fn tempo(stage: u32) -> Tempo {
    match (stage.max(1) - 1) % 4 {
        0 => Tempo::Balanced,
        1 => Tempo::Swarm,
        2 => Tempo::Siege,
        _ => Tempo::Elite,
    }
}

/// Stage at which each class joins the enemy roster (index = UnitId index).
pub const ROSTER_UNLOCK: [u32; 8] = [1, 3, 6, 10, 14, 19, 26, 32];

/// Seconds into a battle when the Color Tribe's frenzy begins. From then on their
/// damage ramps up, so a stalled battle resolves itself instead of stalling forever.
pub const FRENZY_START: f32 = 150.0;
pub const FRENZY_RAMP_PER_SEC: f32 = 0.004; // +0.4% damage per second after FRENZY_START

pub fn enemy_hp_mult(stage: u32) -> f32 {
    1.0 + 0.033 * (stage.max(1) - 1) as f32
}

pub fn enemy_dmg_mult(stage: u32) -> f32 {
    1.0 + 0.028 * (stage.max(1) - 1) as f32
}

pub fn enemy_tower_hp(stage: u32) -> f32 {
    4800.0 * (1.0 + 0.092 * (stage.max(1) - 1) as f32)
}

pub fn enemy_mana_cap(stage: u32) -> f32 {
    120.0 + 2.2 * (stage.max(1) - 1) as f32
}

pub fn enemy_mana_regen(stage: u32) -> f32 {
    6.0 + 0.092 * (stage.max(1) - 1) as f32
}

pub fn enemy_max_alive(stage: u32) -> usize {
    (6 + stage / 2).min(40) as usize
}

pub fn enemy_roster(stage: u32) -> Vec<UnitId> {
    ALL_UNITS
        .iter()
        .enumerate()
        .filter(|(i, _)| stage >= ROSTER_UNLOCK[*i])
        .map(|(_, u)| *u)
        .collect()
}

/// Gold for clearing a stage (first clear; replays get half via `replay_gold`).
pub fn clear_gold(stage: u32, gold_mult: f32) -> u32 {
    ((30.0 + 14.0 * stage as f32) * gold_mult).round() as u32
}

pub fn replay_gold(stage: u32, gold_mult: f32) -> u32 {
    (clear_gold(stage, gold_mult) as f32 * 0.5).round() as u32
}

/// Gems for the first clear of a stage, including the every-10th-stage milestone.
pub fn gems_first_clear(stage: u32) -> u32 {
    let base = (1 + stage / 4).min(8);
    let milestone = if stage % 10 == 0 { 5 } else { 0 };
    base + milestone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tempo_cycle() {
        assert_eq!(tempo(1), Tempo::Balanced);
        assert_eq!(tempo(2), Tempo::Swarm);
        assert_eq!(tempo(3), Tempo::Siege);
        assert_eq!(tempo(4), Tempo::Elite);
        assert_eq!(tempo(5), Tempo::Balanced);
    }

    #[test]
    fn roster_grows_with_stage() {
        assert_eq!(enemy_roster(1), vec![UnitId::Warrior]);
        assert_eq!(enemy_roster(3).len(), 2);
        assert_eq!(enemy_roster(5).len(), 2);
        assert_eq!(enemy_roster(6).len(), 3);
        assert_eq!(enemy_roster(50).len(), 8);
    }

    #[test]
    fn scaling_is_monotonic() {
        for s in 1..120u32 {
            assert!(enemy_tower_hp(s + 1) > enemy_tower_hp(s));
            assert!(enemy_hp_mult(s + 1) > enemy_hp_mult(s));
            assert!(enemy_dmg_mult(s + 1) > enemy_dmg_mult(s));
            assert!(enemy_mana_regen(s + 1) > enemy_mana_regen(s));
        }
    }
}
