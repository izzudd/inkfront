//! The single persistent save: gold, gems, unlocked units, upgrade levels, settings.

use serde::{Deserialize, Serialize};

use super::stages::{clear_gold, gems_first_clear, replay_gold};
use super::units::{
    def, display_name, gold_to_level, level_up_cost, unit_tier_after, UnitId, ALL_UNITS, LOADOUT_SLOTS,
    MAX_LEVEL, UNIT_COUNT,
};
use super::upgrades::{
    cooldown_mult, gold_mult, mana_cap_mult, mana_regen_mult, meta_cost, MetaId, META_COUNT,
    META_MAX_LEVEL,
};

pub const SAVE_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub auto_aim: bool,
    pub speed_x2: bool,
    pub manual_angle: f32,
    pub show_help_on_first_battle: bool,
    /// Toggle sound effects.
    #[serde(default = "yes")]
    pub sound: bool,
    /// Toggle the background music loop.
    #[serde(default = "yes")]
    pub music: bool,
    /// Toggle screen shake on tower hits, explosions and frenzy.
    #[serde(default = "yes")]
    pub screen_shake: bool,
}

fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            auto_aim: true,
            speed_x2: false,
            manual_angle: 45.0,
            show_help_on_first_battle: true,
            sound: true,
            music: true,
            screen_shake: true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Lifetime {
    pub battles: u32,
    pub wins: u32,
    pub losses: u32,
    pub kills: u64,
    pub gold_earned: u64,
    pub gems_earned: u64,
    pub play_seconds: f64,
    pub best_clear_seconds: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub version: u32,
    pub gold: u32,
    pub gems: u32,
    /// Highest stage the player may enter (cleared_max + 1).
    pub best_stage: u32,
    /// Highest stage cleared at least once.
    pub cleared_max: u32,
    /// 0 = locked, 1..=10 = current level.
    pub unit_levels: [u8; UNIT_COUNT],
    pub loadout: [bool; UNIT_COUNT],
    pub meta: [u8; META_COUNT],
    pub settings: Settings,
    pub lifetime: Lifetime,
}

impl Default for Profile {
    fn default() -> Self {
        Profile::new_game()
    }
}

/// What a battle produced, before profile-level bonuses and stage rewards.
#[derive(Clone, Copy, Debug, Default)]
pub struct BattleReport {
    pub stage: u32,
    pub won: bool,
    pub gold: u32,
    pub kills: u32,
    pub seconds: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AppliedRewards {
    pub gold: u32,
    pub gems: u32,
    pub first_clear: bool,
    pub advanced_to: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitUpgrade {
    pub gold: u32,
    pub gems: u32,
    pub from_level: u8,
    pub to_level: u8,
    pub is_ascend: bool,
}

impl Profile {
    pub fn new_game() -> Profile {
        let mut unit_levels = [0u8; UNIT_COUNT];
        unit_levels[UnitId::Warrior.index()] = 1;
        let mut loadout = [false; UNIT_COUNT];
        loadout[UnitId::Warrior.index()] = true;
        Profile {
            version: SAVE_VERSION,
            gold: 60,
            gems: 0,
            best_stage: 1,
            cleared_max: 0,
            unit_levels,
            loadout,
            meta: [0u8; META_COUNT],
            settings: Settings::default(),
            lifetime: Lifetime::default(),
        }
    }

    /// Repair anything a corrupt or hand-edited save could have broken.
    pub fn sanitize(&mut self) {
        self.version = SAVE_VERSION;
        self.best_stage = self.best_stage.max(1);
        if self.cleared_max >= self.best_stage {
            self.cleared_max = self.best_stage - 1;
        }
        if self.best_stage > self.cleared_max + 1 {
            self.best_stage = self.cleared_max + 1;
        }
        self.unit_levels[UnitId::Warrior.index()] = self.unit_levels[UnitId::Warrior.index()].clamp(1, MAX_LEVEL);
        for l in self.unit_levels.iter_mut() {
            if *l > MAX_LEVEL {
                *l = MAX_LEVEL;
            }
        }
        for m in self.meta.iter_mut() {
            if *m > META_MAX_LEVEL {
                *m = META_MAX_LEVEL;
            }
        }
        // Selected flags only make sense for unlocked units.
        for i in 0..ALL_UNITS.len() {
            if self.unit_levels[i] == 0 {
                self.loadout[i] = false;
            }
        }
        if self.loadout.iter().filter(|b| **b).count() > LOADOUT_SLOTS || self.loadout.iter().filter(|b| **b).count() == 0 {
            self.reset_loadout();
        }
        self.settings.manual_angle = self.settings.manual_angle.clamp(15.0, 70.0);
    }

    fn reset_loadout(&mut self) {
        self.loadout = [false; UNIT_COUNT];
        let mut remaining = LOADOUT_SLOTS;
        for (i, id) in ALL_UNITS.iter().enumerate() {
            if self.unit_levels[i] > 0 && remaining > 0 {
                self.loadout[i] = true;
                remaining -= 1;
                let _ = id;
            }
        }
    }

    // ------------------------------------------------------------ units

    pub fn unlocked(&self, id: UnitId) -> bool {
        self.unit_levels[id.index()] > 0
    }

    pub fn level(&self, id: UnitId) -> u8 {
        self.unit_levels[id.index()]
    }

    pub fn unlocked_count(&self) -> usize {
        self.unit_levels.iter().filter(|l| **l > 0).count()
    }

    /// Gem price to unlock, or None when already unlocked (Warrior is always free).
    pub fn unlock_cost(&self, id: UnitId) -> Option<u32> {
        if self.unlocked(id) {
            None
        } else {
            Some(def(id).unlock_gems)
        }
    }

    pub fn try_unlock(&mut self, id: UnitId) -> Result<(), &'static str> {
        if self.unlocked(id) {
            return Err("Already unlocked");
        }
        let cost = def(id).unlock_gems;
        if self.gems < cost {
            return Err("Not enough gems");
        }
        self.gems -= cost;
        self.unit_levels[id.index()] = 1;
        // Auto-include in the loadout if there is room.
        if self.loadout.iter().filter(|b| **b).count() < LOADOUT_SLOTS {
            self.loadout[id.index()] = true;
        }
        Ok(())
    }

    pub fn next_unit_upgrade(&self, id: UnitId) -> Option<UnitUpgrade> {
        let lvl = self.level(id);
        if lvl == 0 || lvl >= MAX_LEVEL {
            return None;
        }
        let to = lvl + 1;
        let is_ascend = to == MAX_LEVEL;
        Some(UnitUpgrade {
            gold: level_up_cost(id, lvl),
            gems: if is_ascend { def(id).ascend_gems } else { 0 },
            from_level: lvl,
            to_level: to,
            is_ascend,
        })
    }

    pub fn try_upgrade_unit(&mut self, id: UnitId) -> Result<(), &'static str> {
        let up = self.next_unit_upgrade(id).ok_or("Unit is maxed or locked")?;
        if self.gold < up.gold {
            return Err("Not enough gold");
        }
        if self.gems < up.gems {
            return Err("Not enough gems");
        }
        self.gold -= up.gold;
        self.gems -= up.gems;
        self.unit_levels[id.index()] = up.to_level;
        Ok(())
    }

    /// Gold to buy a unit from its current level up to `target` (ignoring gems).
    pub fn gold_remaining_to_max(&self, id: UnitId) -> u32 {
        let lvl = self.level(id);
        if lvl == 0 {
            def(id)
                .unlock_gems
                .checked_sub(0)
                .map(|_| gold_to_level(id, 1, MAX_LEVEL))
                .unwrap_or(0)
        } else if lvl >= MAX_LEVEL {
            0
        } else {
            gold_to_level(id, lvl, MAX_LEVEL)
        }
    }

    // ------------------------------------------------------------ meta lines

    pub fn meta_level(&self, id: MetaId) -> u8 {
        self.meta[id.index()]
    }

    pub fn next_meta_cost(&self, id: MetaId) -> Option<u32> {
        let lvl = self.meta_level(id);
        if lvl >= META_MAX_LEVEL {
            None
        } else {
            Some(meta_cost(id, lvl))
        }
    }

    pub fn try_upgrade_meta(&mut self, id: MetaId) -> Result<(), &'static str> {
        let cost = self.next_meta_cost(id).ok_or("Already maxed")?;
        if self.gold < cost {
            return Err("Not enough gold");
        }
        self.gold -= cost;
        self.meta[id.index()] += 1;
        Ok(())
    }

    pub fn total_meta_levels(&self) -> u32 {
        self.meta.iter().map(|m| *m as u32).sum()
    }

    // ------------------------------------------------------------ derived multipliers

    pub fn mana_cap_mult(&self) -> f32 {
        mana_cap_mult(self.meta_level(MetaId::ManaMax))
    }
    pub fn mana_regen_mult(&self) -> f32 {
        mana_regen_mult(self.meta_level(MetaId::ManaRegen))
    }
    pub fn gold_mult(&self) -> f32 {
        gold_mult(self.meta_level(MetaId::GoldGain))
    }
    pub fn cooldown_mult(&self) -> f32 {
        cooldown_mult(self.meta_level(MetaId::CoolTime))
    }

    // ------------------------------------------------------------ loadout

    pub fn is_selected(&self, id: UnitId) -> bool {
        self.loadout[id.index()] && self.unlocked(id)
    }

    pub fn selected_count(&self) -> usize {
        ALL_UNITS.iter().filter(|id| self.is_selected(**id)).count()
    }

    /// Toggle a unit in the loadout. Returns the new state, or None if refused
    /// (locked unit, or trying to add a 7th card, or removing the last card).
    pub fn toggle_loadout(&mut self, id: UnitId) -> Option<bool> {
        if !self.unlocked(id) {
            return None;
        }
        let i = id.index();
        if self.loadout[i] {
            if self.selected_count() <= 1 {
                return None;
            }
            self.loadout[i] = false;
            Some(false)
        } else {
            if self.selected_count() >= LOADOUT_SLOTS {
                return None;
            }
            self.loadout[i] = true;
            Some(true)
        }
    }

    /// Units that will appear as cards, in roster order.
    pub fn loadout_units(&self) -> Vec<UnitId> {
        let mut v: Vec<UnitId> = ALL_UNITS.iter().copied().filter(|id| self.is_selected(*id)).collect();
        if v.is_empty() {
            v.push(UnitId::Warrior);
        }
        v.truncate(LOADOUT_SLOTS);
        v
    }

    // ------------------------------------------------------------ battles

    /// Enter the next undefeated stage, or `best_stage`.
    pub fn frontier_stage(&self) -> u32 {
        self.cleared_max + 1
    }

    pub fn stage_cleared(&self, stage: u32) -> bool {
        stage <= self.cleared_max
    }

    /// Preview of a stage's first-clear gold and gem payout.
    pub fn preview_rewards(&self, stage: u32) -> (u32, u32) {
        let gm = self.gold_mult();
        let gold = if self.stage_cleared(stage) {
            replay_gold(stage, gm)
        } else {
            clear_gold(stage, gm)
        };
        let gems = if self.stage_cleared(stage) {
            0
        } else {
            gems_first_clear(stage)
        };
        (gold, gems)
    }

    /// Apply a finished battle. Gold from the battle itself is already scaled by
    /// Gold Gain; this adds the clear bonus and gem payouts.
    pub fn apply_report(&mut self, r: &BattleReport) -> AppliedRewards {
        let mut out = AppliedRewards::default();
        self.lifetime.battles += 1;
        self.lifetime.kills += r.kills as u64;
        self.lifetime.play_seconds += r.seconds as f64;
        let gm = self.gold_mult();
        let first_clear = r.won && !self.stage_cleared(r.stage);
        let bonus = if r.won {
            if first_clear {
                clear_gold(r.stage, gm)
            } else {
                replay_gold(r.stage, gm)
            }
        } else {
            0
        };
        let gems = if first_clear { gems_first_clear(r.stage) } else { 0 };
        // Losing still pays, but at half rate: this keeps failed attempts from being
        // a better farm than winning while never making a retry feel wasted.
        let battle_gold = if r.won { r.gold } else { r.gold / 2 };
        out.gold = battle_gold + bonus;
        out.gems = gems;
        out.first_clear = first_clear;
        self.gold += out.gold;
        self.gems += out.gems;
        self.lifetime.gold_earned += out.gold as u64;
        self.lifetime.gems_earned += gems as u64;
        if r.won {
            self.lifetime.wins += 1;
            if first_clear {
                let secs = r.seconds.max(0.1);
                if self.lifetime.best_clear_seconds == 0.0 || secs < self.lifetime.best_clear_seconds {
                    self.lifetime.best_clear_seconds = secs;
                }
                self.cleared_max = r.stage;
                self.best_stage = self.cleared_max + 1;
                out.advanced_to = Some(self.best_stage);
            }
        } else {
            self.lifetime.losses += 1;
        }
        self.sanitize();
        out
    }

    /// Name of the current tier for shop display, e.g. "Veteran Warrior".
    pub fn unit_title(&self, id: UnitId) -> &'static str {
        display_name(id, self.level(id).max(1))
    }

    pub fn tier_after_next(&self, id: UnitId) -> Option<&'static str> {
        self.next_unit_upgrade(id).map(|u| {
            let name = unit_tier_after(id, u.to_level);
            name
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_game_has_warrior_only() {
        let p = Profile::new_game();
        assert!(p.unlocked(UnitId::Warrior));
        assert_eq!(p.unlocked_count(), 1);
        assert_eq!(p.loadout_units(), vec![UnitId::Warrior]);
        assert_eq!(p.best_stage, 1);
        assert_eq!(p.gems, 0);
    }

    #[test]
    fn unlocking_spends_gems_and_autofills_loadout() {
        let mut p = Profile::new_game();
        let price = crate::data::units::def(UnitId::Ninja).unlock_gems;
        p.gems = price + 5;
        assert!(p.try_unlock(UnitId::Ninja).is_ok());
        assert_eq!(p.gems, 5);
        assert!(p.unlocked(UnitId::Ninja));
        assert!(p.is_selected(UnitId::Ninja));
        assert!(p.try_unlock(UnitId::Ninja).is_err());
    }

    #[test]
    fn cannot_unlock_without_gems() {
        let mut p = Profile::new_game();
        assert!(p.try_unlock(UnitId::Ninja).is_err());
        assert!(!p.unlocked(UnitId::Ninja));
    }

    #[test]
    fn ascension_needs_gems() {
        let mut p = Profile::new_game();
        p.gold = 1_000_000;
        for _ in 0..8 {
            p.try_upgrade_unit(UnitId::Warrior).unwrap();
        }
        assert_eq!(p.level(UnitId::Warrior), 9);
        let up = p.next_unit_upgrade(UnitId::Warrior).unwrap();
        assert!(up.is_ascend);
        assert_eq!(up.gems, 1);
        assert!(p.try_upgrade_unit(UnitId::Warrior).is_err());
        p.gems = 1;
        p.try_upgrade_unit(UnitId::Warrior).unwrap();
        assert_eq!(p.level(UnitId::Warrior), 10);
        assert_eq!(p.unit_title(UnitId::Warrior), "Shield Knight");
        assert!(p.next_unit_upgrade(UnitId::Warrior).is_none());
    }

    #[test]
    fn loadout_respects_six_slots() {
        let mut p = Profile::new_game();
        p.gems = 1000;
        for id in ALL_UNITS.iter().skip(1) {
            p.try_unlock(*id).unwrap();
        }
        assert_eq!(p.unlocked_count(), 8);
        assert!(p.selected_count() <= LOADOUT_SLOTS);
        // Deselect everything allowed, then try to re-select 7
        for id in ALL_UNITS {
            if p.is_selected(id) {
                p.toggle_loadout(id);
            }
        }
        assert_eq!(p.selected_count(), 1);
        let mut added = 0;
        for id in ALL_UNITS {
            if !p.is_selected(id) && p.toggle_loadout(id).is_some() {
                added += 1;
            }
        }
        assert_eq!(added, LOADOUT_SLOTS - 1);
        assert_eq!(p.selected_count(), LOADOUT_SLOTS);
    }

    #[test]
    fn report_advances_stage_and_pays_first_clear() {
        let mut p = Profile::new_game();
        let r = BattleReport { stage: 1, won: true, gold: 80, kills: 12, seconds: 55.0 };
        let aw = p.apply_report(&r);
        assert!(aw.first_clear);
        assert_eq!(aw.gems, 1);
        assert_eq!(aw.gold, 80 + clear_gold(1, 1.0));
        assert_eq!(p.cleared_max, 1);
        assert_eq!(p.best_stage, 2);
        // Replay pays half bonus, no gems
        let r2 = BattleReport { stage: 1, won: true, gold: 80, kills: 10, seconds: 50.0 };
        let aw2 = p.apply_report(&r2);
        assert!(!aw2.first_clear);
        assert_eq!(aw2.gems, 0);
        assert_eq!(aw2.gold, 80 + replay_gold(1, 1.0));
    }

    #[test]
    fn defeat_pays_no_bonus() {
        let mut p = Profile::new_game();
        let g0 = p.gold;
        let r = BattleReport { stage: 1, won: false, gold: 30, kills: 5, seconds: 40.0 };
        let aw = p.apply_report(&r);
        // Defeat pays half of the battle's kill gold and no clear bonus.
        assert_eq!(aw.gold, 15);
        assert_eq!(aw.gems, 0);
        assert_eq!(p.gold, g0 + 15);
        assert_eq!(p.best_stage, 1);
        assert_eq!(p.lifetime.losses, 1);
    }

    #[test]
    fn serde_roundtrip_and_sanitize() {
        let mut p = Profile::new_game();
        p.gold = 1234;
        p.gems = 9;
        p.try_unlock(UnitId::Ninja).unwrap();
        p.try_upgrade_meta(MetaId::ManaRegen).unwrap();
        let json = serde_json::to_string(&p).unwrap();
        let mut back: Profile = serde_json::from_str(&json).unwrap();
        assert_eq!(back.gold, p.gold);
        assert_eq!(back.unit_levels, p.unit_levels);
        assert_eq!(back.meta, p.meta);
        // Corrupt values get clamped
        back.unit_levels[3] = 200;
        back.best_stage = 99;
        back.cleared_max = 0;
        back.sanitize();
        assert_eq!(back.unit_levels[3], MAX_LEVEL);
        assert_eq!(back.best_stage, 1);
    }

    #[test]
    fn old_saves_get_audio_and_shake_on() {
        let json = r#"{"gold": 50, "settings": {"auto_aim": false}}"#;
        let p: Profile = serde_json::from_str(json).unwrap();
        assert!(p.settings.sound);
        assert!(p.settings.music);
        assert!(p.settings.screen_shake);
        assert!(!p.settings.auto_aim);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let p: Profile = serde_json::from_str("{}").unwrap();
        assert!(p.unlocked(UnitId::Warrior));
        assert_eq!(p.best_stage, 1);
    }
}
