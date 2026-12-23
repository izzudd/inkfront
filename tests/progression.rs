//! Progression economy tests: costs, gem budget, unlocks, loadout rules.

use inkfront::data::profile::Profile;
use inkfront::data::stages::{clear_gold, gems_first_clear, replay_gold};
use inkfront::data::units::{def, gold_to_level, level_up_cost, UnitId, ALL_UNITS, MAX_LEVEL, UNIT_COUNT};
use inkfront::data::upgrades::{meta_cost, MetaId, ALL_META, META_MAX_LEVEL};

#[test]
fn total_unlock_gems_are_reachable_by_stage_40() {
    let cost: u32 = ALL_UNITS.iter().map(|u| def(*u).unlock_gems).sum();
    let gems: u32 = (1..=40).map(gems_first_clear).sum();
    assert!(gems > cost, "gems by stage 40 ({}) must cover all unlocks ({})", gems, cost);
    // But not by stage 10: the roster has to be earned.
    let early: u32 = (1..=10).map(gems_first_clear).sum();
    assert!(early < cost);
}

#[test]
fn gem_income_is_monotonic_and_bounded() {
    let mut last = 0;
    for s in 1..200u32 {
        let g = gems_first_clear(s);
        assert!(g >= last || s % 10 != 0, "drop at stage {}", s);
        assert!(g <= 13, "stage {} pays {} gems (too many)", s, g);
        last = g;
    }
}

#[test]
fn replay_pays_half_of_first_clear() {
    for s in 1..50u32 {
        let full = clear_gold(s, 1.0);
        let half = replay_gold(s, 1.0);
        assert!(half <= full);
        assert!((full as f32 * 0.5 - half as f32).abs() <= 1.0);
    }
}

#[test]
fn maxing_everything_costs_a_campaign_not_a_fortune() {
    let meta_total: u32 = ALL_META
        .iter()
        .map(|m| (0..META_MAX_LEVEL).map(|l| meta_cost(*m, l)).sum::<u32>())
        .sum();
    let unit_total: u32 = ALL_UNITS.iter().map(|u| gold_to_level(*u, 1, MAX_LEVEL)).sum();
    let total = meta_total + unit_total;
    // Sanity: the whole tech tree should sit in a range the ReferenceBot's income
    // curve can pay for around stage 60 (see examples/balance_report.rs).
    assert!((150_000..320_000).contains(&total), "total gold cost {}", total);
}

#[test]
fn a_fresh_save_can_always_act() {
    let p = Profile::new_game();
    assert!(p.gold > 0, "start with a little gold so the shop has something to sell");
    assert_eq!(p.unlocked_count(), 1);
}

#[test]
fn unit_levels_never_skip_tiers() {
    let mut p = Profile::new_game();
    p.gold = 10_000_000;
    p.gems = 10_000;
    let mut seen = Vec::new();
    for _ in 0..12 {
        match p.next_unit_upgrade(UnitId::Warrior) {
            Some(up) => {
                assert_eq!(up.to_level, up.from_level + 1);
                assert_eq!(up.is_ascend, up.to_level == MAX_LEVEL);
                assert!(p.try_upgrade_unit(UnitId::Warrior).is_ok());
                seen.push(up.to_level);
            }
            None => break,
        }
    }
    assert_eq!(seen, vec![2, 3, 4, 5, 6, 7, 8, 9, 10]);
    assert_eq!(p.unit_title(UnitId::Warrior), "Shield Knight");
}

#[test]
fn meta_lines_cap_at_twenty() {
    let mut p = Profile::new_game();
    p.gold = 100_000_000;
    for m in ALL_META {
        for _ in 0..(META_MAX_LEVEL + 5) {
            let _ = p.try_upgrade_meta(m);
        }
        assert_eq!(p.meta_level(m), META_MAX_LEVEL);
        assert!(p.next_meta_cost(m).is_none());
    }
    assert!(p.total_meta_levels() as usize == ALL_META.len() * META_MAX_LEVEL as usize);
}

#[test]
fn stage_gate_opens_only_in_order() {
    let mut p = Profile::new_game();
    assert_eq!(p.frontier_stage(), 1);
    let win = |stage: u32| inkfront::data::profile::BattleReport { stage, won: true, gold: 50, kills: 5, seconds: 30.0 };
    p.apply_report(&win(1));
    assert_eq!(p.frontier_stage(), 2);
    assert!(p.stage_cleared(1));
    assert!(!p.stage_cleared(2));
    assert_eq!(p.preview_rewards(2).1, gems_first_clear(2));
    // Replaying stage 1 gives no gems
    assert_eq!(p.preview_rewards(1).1, 0);
}

#[test]
fn constants_are_sane() {
    assert_eq!(UNIT_COUNT, 8);
    assert!(level_up_cost(UnitId::Warrior, 1) < level_up_cost(UnitId::Goblin, 9));
    assert!(meta_cost(MetaId::GoldGain, 0) >= 100);
}
