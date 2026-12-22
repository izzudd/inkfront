//! Debug trace: run the ReferenceBot at a stage and print the state every 5 seconds.

use inkfront::data::profile::Profile;
use inkfront::data::units::UnitId;
use inkfront::sim::bot::{auto_spend, play_battle};
use inkfront::sim::{Battle, BattleConfig, Outcome, Team, MAX_STEP};
use inkfront::data::profile::BattleReport;

fn main() {
    let stage: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let runs: u32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    // Build a profile that has cleared `stage-1` by botting from 1.
    let mut p = Profile::new_game();
    for s in 1..stage {
        for attempt in 1..=8 {
            let cfg = BattleConfig::from_profile(&p, s);
            let r = play_battle(&cfg, s as u64 * 1000 + attempt as u64);
            let rep = BattleReport { stage: s, won: r.outcome == Some(Outcome::Victory), gold: r.gold, kills: r.kills, seconds: r.seconds };
            p.apply_report(&rep);
            auto_spend(&mut p);
            if rep.won { break; }
        }
    }
    println!("profile before stage {}: gold {} gems {} meta_total {} units {:?} loadout {:?}", stage, p.gold, p.gems, p.total_meta_levels(), p.unit_levels, p.loadout_units());
    let cfg = BattleConfig::from_profile(&p, stage);
    println!("cfg: cap {} regen {} tower {} bow {} {} {} loadout {:?}", cfg.mana_cap, cfg.mana_regen, cfg.player_tower_hp, cfg.bow_power, cfg.bow_speed, cfg.bow_range, cfg.loadout);
    for run in 0..runs {
        let mut c = cfg.clone();
        c.seed = stage as u64 * 1000 + run as u64 + 1;
        let mut b = Battle::new(c);
        let mut next = 0.0;
        while b.outcome().is_none() && b.time < 300.0 {
            // replicate bot_act
            if b.statue_level < 3 { if let Some(cost) = b.next_statue_cost() { if b.time > 15.0 && b.mana >= cost as f32 + 25.0 { b.try_upgrade_statue(); } } }
            let affordable: Vec<UnitId> = b.cfg.loadout.iter().copied().filter(|id| b.card_affordable(*id)).collect();
            if !affordable.is_empty() {
                let pick = if b.mana >= b.mana_cap() * 0.92 {
                    *affordable.iter().min_by_key(|id| inkfront::data::units::def(**id).mana_cost).unwrap()
                } else {
                    *affordable.iter().max_by_key(|id| inkfront::data::units::def(**id).mana_cost).unwrap()
                };
                b.try_spawn(pick);
            }
            b.step(MAX_STEP);
            b.events.clear();
            if b.time >= next {
                next += 5.0;
                let pw: Vec<_> = b.units.iter().filter(|u| u.team == Team::Player).map(|u| format!("{:?}@{:.0}:{:.0}", u.kind, u.x, u.hp)).collect();
                let ew = b.units.iter().filter(|u| u.team == Team::Enemy).count();
                println!("t={:5.1} mana={:5.1}/{:3.0} P_hp={:5.0} E_hp={:5.0} P={} E={} bow_arrows={} | {}", b.time, b.mana, b.mana_cap(), b.tower_hp(Team::Player), b.tower_hp(Team::Enemy), pw.len(), ew, b.stats.arrows_fired, pw.join(" "));
            }
        }
        println!("run {} outcome {:?} at {:.1}s kills {} gold {} bow_dmg {:.0} unit_dmg {:.0} tower_dmg {:.0} dmg_taken {:.0}", run, b.outcome(), b.time, b.kills(), b.gold_earned(), b.stats.bow_damage, b.stats.unit_damage, b.stats.tower_damage, b.stats.damage_taken);
    }
}
