//! Debug trace: build the ReferenceBot profile for a stage, play it, print the board every 5s.

use inkfront::data::profile::{BattleReport, Profile};
use inkfront::sim::bot::{auto_spend, bot_step, play_battle};
use inkfront::sim::{Battle, BattleConfig, Outcome, Team, MAX_STEP};
use std::collections::BTreeMap;

fn main() {
    let stage: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut p = Profile::new_game();
    for s in 1..stage {
        for attempt in 1..=12 {
            let cfg = BattleConfig::from_profile(&p, s);
            let r = play_battle(&cfg, s as u64 * 1000 + attempt as u64);
            let rep = BattleReport { stage: s, won: r.outcome == Some(Outcome::Victory), gold: r.gold, kills: r.kills, seconds: r.seconds };
            p.apply_report(&rep);
            auto_spend(&mut p);
            if rep.won { break; }
        }
    }
    println!("profile before stage {}: gold {} gems {} meta {} units {:?} loadout {:?}", stage, p.gold, p.gems, p.total_meta_levels(), p.unit_levels, p.loadout_units());
    let cfg = BattleConfig::from_profile(&p, stage);
    println!("cfg: cap {:.0} regen {:.1} tower {:.0} manifest {:?}", cfg.mana_cap, cfg.mana_regen, cfg.player_tower_hp, cfg.loadout);
    for run in 0..3u64 {
        let mut c = cfg.clone();
        c.seed = stage as u64 * 1000 + run + 1;
        let mut b = Battle::new(c);
        let mut next = 0.0f32;
        while b.outcome().is_none() && b.time < 300.0 {
            bot_step(&mut b);
            b.step(MAX_STEP);
            b.events.clear();
            if b.time >= next {
                next += 10.0;
                let mut pc: BTreeMap<&str, usize> = BTreeMap::new();
                for u in b.units.iter().filter(|u| u.team == Team::Player && !u.dead) { *pc.entry(inkfront::data::units::def(u.kind).base_name).or_default() += 1; }
                let mut ec: BTreeMap<&str, usize> = BTreeMap::new();
                for u in b.units.iter().filter(|u| u.team == Team::Enemy && !u.dead) { *ec.entry(inkfront::data::units::def(u.kind).base_name).or_default() += 1; }
                println!("t={:5.1} mana={:5.0} P_hp={:5.0} E_hp={:6.0} P={:?} E={:?}", b.time, b.mana, b.tower_hp(Team::Player), b.tower_hp(Team::Enemy), pc, ec);
            }
        }
        println!("run {}: outcome {:?} at {:.1}s P_hp {:.0} E_hp {:.0}", run, b.outcome(), b.time, b.tower_hp(Team::Player), b.tower_hp(Team::Enemy));
    }
}
