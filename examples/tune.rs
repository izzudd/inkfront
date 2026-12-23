//! Bot-vs-bot balance tuner.
//!
//! Searches per-unit hp/damage multipliers so the tactic matrix has no dominant spam
//! strategy: every single-class spam is counterable, role-based compositions beat pure
//! spam, and no class is useless. Run: `cargo run --release --example tune -- [iters]`.

use inkfront::data::units::{def, set_tuning, Tune, UnitId, ALL_UNITS, UNIT_COUNT};
use inkfront::sim::duel::{all_tactics, matrix, replicator, mix_entropy, summarize, SPAM_TACTICS};
use std::time::Instant;

const LEVELS: [u8; 3] = [1, 5, 10];
const SEEDS: [u64; 2] = [1, 2];
const SPAM: usize = 8;

struct Report {
    loss: f32,
    per_level: Vec<LevelReport>,
}

struct LevelReport {
    level: u8,
    d_spam_all: f32,
    d_spam_sub: f32,
    min_spam_sub: f32,
    combo_vs_spam: [f32; 4],
    combo_max_all: f32,
    adaptive_vs_spam: f32,
    min_counter: f32,
    min_combo_counter: f32,
    entropy_spam: f32,
}

fn evaluate(t: &Tune) -> Report {
    set_tuning(*t);
    let tactics = all_tactics(); // 0..8 spam, 8 swarm, 9 tankdps, 10 siege, 11 adaptive
    let mut per_level = Vec::new();
    let mut total = 0.0f32;
    for level in LEVELS {
        let (m, _dur, _draws) = matrix(&tactics, level, &SEEDS);
        let n = tactics.len();
        let row_mean = |i: usize, only: Option<usize>| -> f32 {
            let mut s = 0.0;
            let mut c = 0;
            for j in 0..n {
                if j == i || (only.is_some() && j >= only.unwrap()) {
                    continue;
                }
                s += m[i][j];
                c += 1;
            }
            s / c.max(1) as f32
        };
        let mut d_spam_all = 0.0f32;
        let mut d_spam_sub = 0.0f32;
        let mut min_spam_sub = 1.0f32;
        let mut min_counter = 1.0f32;
        for i in 0..SPAM {
            d_spam_all = d_spam_all.max(row_mean(i, None));
            let sub = row_mean(i, Some(SPAM));
            d_spam_sub = d_spam_sub.max(sub);
            min_spam_sub = min_spam_sub.min(sub);
            let mut counter = 0.0f32;
            for j in 0..n {
                if j != i {
                    counter = counter.max(m[j][i]);
                }
            }
            min_counter = min_counter.min(counter);
        }
        let vs_spam = |i: usize| -> f32 {
            let mut s = 0.0;
            for j in 0..SPAM {
                s += m[i][j];
            }
            s / SPAM as f32
        };
        let combo_vs_spam = [vs_spam(8), vs_spam(9), vs_spam(10), vs_spam(11)];
        let adaptive_vs_spam = vs_spam(12);
        let mut combo_max_all = 0.0f32;
        let mut min_combo_counter = 1.0f32;
        for c in 8..13usize {
            combo_max_all = combo_max_all.max(row_mean(c, None));
            if c < 12 {
                let mut counter = 0.0f32;
                for j in 0..n {
                    if j != c {
                        counter = counter.max(m[j][c]);
                    }
                }
                min_combo_counter = min_combo_counter.min(counter);
            }
        }
        // entropy of the spam-only subgame
        let mut sub = vec![vec![0.0f32; SPAM]; SPAM];
        for i in 0..SPAM {
            for j in 0..SPAM {
                sub[i][j] = m[i][j];
            }
        }
        let entropy_spam = mix_entropy(&replicator(&sub));

        // Targets: every single-class spam is beaten by a composition; no composition
        // is unbeatable; no class is dead weight; nothing dominates the whole field.
        let mut l = 0.0f32;
        for i in 0..SPAM {
            let mut best_comp = 0.0f32;
            for c in 8..12 {
                best_comp = best_comp.max(m[c][i]);
            }
            l += 2.0 * (0.65 - best_comp).max(0.0);
        }
        for c in 8..12 {
            let mut counter = 0.0f32;
            for j in 0..n {
                if j != c {
                    counter = counter.max(m[j][c]);
                }
            }
            l += 2.0 * (0.60 - counter).max(0.0);
            let mut rm = 0.0f32;
            let mut cnt = 0.0f32;
            for j in 0..n {
                if j != c {
                    rm += m[c][j];
                    cnt += 1.0;
                }
            }
            l += 3.0 * (rm / cnt - 0.72).max(0.0);
        }
        let mut max_all = 0.0f32;
        for i in 0..n {
            let mut rm = 0.0f32;
            for j in 0..n {
                if j != i {
                    rm += m[i][j];
                }
            }
            max_all = max_all.max(rm / (n - 1) as f32);
        }
        l += 3.0 * (max_all - 0.70).max(0.0);
        l += 1.5 * (0.30 - min_spam_sub).max(0.0);
        total += l;
        per_level.push(LevelReport {
            level,
            d_spam_all,
            d_spam_sub,
            min_spam_sub,
            combo_vs_spam,
            combo_max_all,
            adaptive_vs_spam,
            min_counter,
            min_combo_counter,
            entropy_spam,
        });
    }
    Report { loss: total, per_level }
}

fn main() {
    std::env::set_var("RUST_BACKTRACE", "0");
    let iters: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(40);
    let start: Tune = Tune::default();
    let t0 = Instant::now();
    let mut best = start;
    let mut best_rep = evaluate(&best);
    println!("start loss {:.4}  ({:.1}s)", best_rep.loss, t0.elapsed().as_secs_f32());
    for lr in &best_rep.per_level {
        println!(
            "  L{}: spam_all {:.2} spam_sub {:.2} min_spam {:.2} combo_vs_spam {:?} combo_max {:.2} adaptive {:.2} min_counter {:.2} min_combo_counter {:.2} H {:.2}",
            lr.level, lr.d_spam_all, lr.d_spam_sub, lr.min_spam_sub, lr.combo_vs_spam, lr.combo_max_all, lr.adaptive_vs_spam, lr.min_counter, lr.min_combo_counter, lr.entropy_spam
        );
    }

    // Tiny deterministic RNG (xorshift64*).
    let mut seed: u64 = 0x1234_5678_9abc_def1;
    let mut rnd = move || -> f32 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        ((seed >> 11) as f64 / (1u64 << 53) as f64) as f32
    };
    let children = 4usize;
    let mut sigma = 0.10f32;
    let mut stall = 0usize;
    for it in 0..iters {
        // sample children
        let mut cands: Vec<Tune> = Vec::new();
        for _ in 0..children {
            let mut c = best;
            for i in 0..UNIT_COUNT {
                if rnd() < 0.35 {
                    let g = (rnd() + rnd() + rnd() - 1.5) * 1.2; // approx gaussian
                    c.hp_mul[i] = (c.hp_mul[i] * (sigma * g).exp()).clamp(0.75, 1.35);
                }
                if rnd() < 0.35 {
                    let g = (rnd() + rnd() + rnd() - 1.5) * 1.2;
                    c.dmg_mul[i] = (c.dmg_mul[i] * (sigma * g).exp()).clamp(0.75, 1.35);
                }
            }
            cands.push(c);
        }
        let results: Vec<Report> = std::thread::scope(|scope| {
            let handles: Vec<_> = cands
                .iter()
                .map(|c| {
                    let c = *c;
                    scope.spawn(move || evaluate(&c))
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut improved = false;
        for (ci, rep) in results.iter().enumerate() {
            if rep.loss + 1e-4 < best_rep.loss {
                best = cands[ci];
                best_rep = Report { loss: rep.loss, per_level: rep.per_level.iter().map(|x| LevelReport { ..*x }).collect() };
                improved = true;
            }
        }
        if improved {
            stall = 0;
            sigma = (sigma * 1.05).min(0.16);
            println!("it {:3}: loss {:.4} sigma {:.3}  ({:.0}s)", it, best_rep.loss, sigma, t0.elapsed().as_secs_f32());
        } else {
            stall += 1;
            if stall >= 6 {
                sigma = (sigma * 0.6).max(0.02);
                stall = 0;
            }
        }
    }
    println!("\n=== best loss {:.4} after {:.0}s ===", best_rep.loss, t0.elapsed().as_secs_f32());
    for lr in &best_rep.per_level {
        println!(
            "  L{}: spam_all {:.2} spam_sub {:.2} min_spam {:.2} combo_vs_spam [{:.2} {:.2} {:.2} {:.2}] combo_max {:.2} adaptive {:.2} min_counter {:.2} min_combo_counter {:.2} H {:.2}",
            lr.level, lr.d_spam_all, lr.d_spam_sub, lr.min_spam_sub, lr.combo_vs_spam[0], lr.combo_vs_spam[1], lr.combo_vs_spam[2], lr.combo_vs_spam[3], lr.combo_max_all, lr.adaptive_vs_spam, lr.min_counter, lr.min_combo_counter, lr.entropy_spam
        );
    }
    println!("\nmultipliers:");
    for u in ALL_UNITS {
        let i = u.index();
        println!("  {:<14} hp x{:.3}  dmg x{:.3}", def(u).base_name, best.hp_mul[i], best.dmg_mul[i]);
    }
    // show tuned base numbers for baking
    set_tuning(best);
    println!("\nbaked level-1 stats:");
    for u in ALL_UNITS {
        let s = inkfront::data::units::stats_at(u, 1, 1.0, 1.0);
        println!(
            "  {:<14} cost {:>3}  hp {:>6.1}  dmg {:>5.1}  int {:.2}  range {:>5.1}  splash {:>4.1}  dps {:>5.1}",
            def(u).base_name, def(u).mana_cost, s.hp, s.dmg, s.atk_interval, s.range, s.splash, s.dmg / s.atk_interval
        );
    }
    let (m, _d, _dr) = matrix(&all_tactics(), 5, &[1, 2, 3]);
    let sm = summarize(&m, 0.0, 0.0);
    println!("\nlevel 5 matrix with tuned stats: dominance {:.3} entropy {:.3}", sm.dominance, sm.entropy);
    let tactics = all_tactics();
    print!("{:<16}", "tactic");
    for t in &tactics {
        print!("{:>6}", &t.name()[..6.min(t.name().len())]);
    }
    println!("   mean");
    for (i, t) in tactics.iter().enumerate() {
        print!("{:<16}", t.name());
        for j in 0..tactics.len() {
            print!("{:>6.2}", m[i][j]);
        }
        println!("{:>7.2}", sm.row_means[i]);
    }
    let _ = (SPAM_TACTICS, UnitId::Warrior);
}
