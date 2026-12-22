//! Difficulty sweep: for a few fixed upgrade tiers, find the highest stage the
//! ReferenceBot can beat, and the typical battle length per stage band.

use inkfront::data::profile::Profile;
use inkfront::data::units::ALL_UNITS;
use inkfront::data::upgrades::ALL_META;
use inkfront::sim::bot::{bot_loadout, play_battle};
use inkfront::sim::{BattleConfig, Outcome};

fn profile_at(meta: u8, unit_level: u8) -> Profile {
    let mut p = Profile::new_game();
    for u in ALL_UNITS { p.unit_levels[u.index()] = unit_level; }
    for m in ALL_META { p.meta[m.index()] = meta; }
    let roster = bot_loadout(&p);
    p.loadout = [false; 8];
    for id in roster {
        p.loadout[id.index()] = true;
    }
    p
}

fn main() {
    let tiers: Vec<(u8, u8)> = vec![(0, 1), (4, 3), (8, 5), (12, 7), (16, 9), (20, 10)];
    for (meta, lvl) in tiers {
        let p = profile_at(meta, lvl);
        let mut wall = 0;
        let mut secs = Vec::new();
        for stage in 1..=80u32 {
            let cfg = BattleConfig::from_profile(&p, stage);
            let r = play_battle(&cfg, stage as u64 * 17 + 3);
            if r.outcome == Some(Outcome::Victory) { wall = stage; secs.push(r.seconds); } else { break; }
        }
        let avg = if secs.is_empty() { 0.0 } else { secs.iter().sum::<f32>() / secs.len() as f32 };
        println!("meta={:>2} unit=L{:<2} -> clears up to stage {:>3}  avg battle {:.0}s  (first10 {:.0}s, last5 {:.0}s)",
            meta, lvl, wall, avg,
            secs.iter().take(10).sum::<f32>() / 10.0_f32.min(secs.len() as f32),
            secs.iter().rev().take(5).sum::<f32>() / 5.0_f32.min(secs.len() as f32));
    }
}
