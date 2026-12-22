//! Headless balance harness: plays the campaign with ReferenceBot and prints the
//! evidence table for spec.md section 7.

use inkfront::data::profile::Profile;
use inkfront::data::units::{def, ALL_UNITS, UnitId};
use inkfront::data::upgrades::{MetaId, ALL_META};
use inkfront::sim::bot::{probe_unit, run_campaign};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let max_stage: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(65);
    let max_attempts: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(12);

    println!("INKFRONT balance report — ReferenceBot, no replays, max {} attempts/stage\n", max_attempts);
    let res = run_campaign(max_stage, max_attempts);

    println!("{:>3} {:>4} {:>8} {:>8} {:>7} {:>5} {:>7} {:>5} {:>6} {:>4}  {}", "stg", "try", "secs", "gold_b", "gold_a", "gems", "bow%", "meta", "ulevel", "unlk", "bought");
    for s in &res.stages {
        let p = &res.profile; // final profile; per-stage detail comes from the run log
        let _ = p;
        let last: Vec<&String> = s.purchases.iter().rev().take(3).collect();
        let last: Vec<String> = last.into_iter().rev().cloned().collect();
        println!(
            "{:>3} {:>4} {:>8.0} {:>8} {:>7} {:>5} {:>6.0}% {:>5} {:>6} {:>4}  {}",
            s.stage,
            s.attempts,
            s.seconds_total,
            s.gold_before,
            s.gold_after,
            s.gems_after,
            s.bow_share * 100.0,
            s.meta_total,
            s.unit_levels_sum,
            s.unlocked,
            last.join(", ")
        );
    }

    // Summary statistics
    let wins: Vec<_> = res.stages.iter().filter(|s| s.won).collect();
    let first_try = wins.iter().filter(|s| s.attempts == 1).count();
    println!("\nCleared stages: {} / {} (reached stage {})", wins.len(), res.stages.len(), res.reached_stage);
    println!("First-try clears: {} / {}", first_try, wins.len());
    let avg_attempts_4_60: f32 = {
        let v: Vec<_> = wins.iter().filter(|s| (4..=60).contains(&s.stage)).map(|s| s.attempts as f32).collect();
        if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 }
    };
    println!("Avg attempts stages 4..60: {:.2}", avg_attempts_4_60);
    println!("Total battle time: {:.0}s = {:.2}h", res.total_seconds, res.total_seconds / 3600.0);
    let t50: f32 = res.stages.iter().filter(|s| s.stage <= 50).map(|s| s.seconds_total).sum();
    println!("Battle time through stage 50: {:.0}s = {:.2}h", t50, t50 / 3600.0);
    let bow_avg: f32 = {
        let v: Vec<f32> = wins.iter().map(|s| s.bow_share).collect();
        if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 }
    };
    println!("Bow share of damage (avg): {:.1}%", bow_avg * 100.0);
    println!("Lifetime gold earned: {}  gems earned: {}", res.profile.lifetime.gold_earned, res.profile.lifetime.gems_earned);
    // Income curve samples
    for mark in [5u32, 10, 20, 30, 40, 50, 60] {
        if let Some(s) = res.stages.iter().find(|s| s.stage == mark) {
            println!("  stage {:>2}: earned_cum {:>7}  spent_cum {:>7}  meta {:>3}  ulevels {:>2}", mark, s.earned_cum, s.spent_cum, s.meta_total, s.unit_levels_sum);
        }
    }
    println!("\nMana regen lvl {}  max lvl {}  gold lvl {}  cooldown lvl {}  castle lvl {}  bow pow {} speed {} range {}",
        res.profile.meta_level(MetaId::ManaRegen), res.profile.meta_level(MetaId::ManaMax),
        res.profile.meta_level(MetaId::GoldGain), res.profile.meta_level(MetaId::CoolTime),
        res.profile.meta_level(MetaId::CastleHp), res.profile.meta_level(MetaId::BowPower),
        res.profile.meta_level(MetaId::BowSpeed), res.profile.meta_level(MetaId::BowRange));
    println!("Units: {}", ALL_UNITS.iter().map(|u| format!("{} L{}", def(*u).base_name, res.profile.level(*u))).collect::<Vec<_>>().join(", "));

    // Unit efficiency probes (level 1, stage 1 duel vs three warriors).
    println!("\nUnit probe (level 1 vs 3 warriors): damage + tower + 0.6*absorbed per mana");
    let mut probes = Vec::new();
    for id in ALL_UNITS {
        let pr = probe_unit(id, 1);
        probes.push(pr);
    }
    let mean: f32 = probes.iter().map(|p| p.efficiency).sum::<f32>() / probes.len() as f32;
    println!("{:<16} {:>5} {:>8} {:>7} {:>8} {:>6} {:>8} {:>7}", "unit", "mana", "dmg", "tower", "absorb", "kills", "eff", "vs avg");
    for p in &probes {
        println!(
            "{:<16} {:>5} {:>8.0} {:>7.0} {:>8.0} {:>6} {:>8.2} {:>6.0}%",
            def(p.id).base_name, p.cost, p.damage, p.tower_damage, p.absorbed, p.killed_enemies, p.efficiency,
            (p.efficiency / mean - 1.0) * 100.0
        );
    }
    let worst = probes.iter().max_by(|a, b| (a.efficiency / mean).partial_cmp(&(b.efficiency / mean)).unwrap()).unwrap();
    let best = probes.iter().min_by(|a, b| (a.efficiency / mean).partial_cmp(&(b.efficiency / mean)).unwrap()).unwrap();
    println!("Mean efficiency {:.2}; spread {:.2}x ({} best, {} worst)", mean, worst.efficiency / best.efficiency, def(best.id).base_name, def(worst.id).base_name);
}

fn unit_label(s: &inkfront::sim::bot::StageRun) -> String {
    let _ = s;
    String::from("-")
}
