use inkfront::sim::duel::{all_tactics, matrix, summarize};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let levels: Vec<u8> = if args.len() > 1 {
        args[1].split(',').filter_map(|s| s.parse().ok()).collect()
    } else {
        vec![1, 5, 10]
    };
    let nseeds: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let seeds: Vec<u64> = (1..=nseeds).collect();
    for level in levels {
        let tactics = all_tactics();
        let t0 = Instant::now();
        let (m, dur, draws) = matrix(&tactics, level, &seeds);
        let elapsed = t0.elapsed().as_secs_f32();
        let s = summarize(&m, dur, draws);
        println!("\n=== unit level {} ({} tactics, {} seeds, {:.1}s) ===", level, tactics.len(), seeds.len(), elapsed);
        print!("{:<16}", "tactic");
        for t in &tactics {
            print!("{:>6}", &t.name()[..6.min(t.name().len())]);
        }
        println!("{:>8}{:>8}{:>8}", "mean", "counter", "mix");
        for (i, t) in tactics.iter().enumerate() {
            print!("{:<16}", t.name());
            for j in 0..tactics.len() {
                print!("{:>6.2}", m[i][j]);
            }
            println!("{:>8.2}{:>8.2}{:>8.2}", s.row_means[i], s.best_response[i], s.mix[i]);
        }
        println!(
            "dominance {:.3} | eq entropy {:.3} | avg duel {:.1}s | draws {:.1}%",
            s.dominance,
            s.entropy,
            s.avg_seconds,
            s.draw_rate * 100.0
        );
        // Focused targets: spam must not dominate; compositions must beat spam.
        let n = tactics.len();
        let mut worst_spam_mean = 0.0f32;
        let mut min_best_comp = 1.0f32;
        let mut worst_spam = String::new();
        for i in 0..8 {
            let mean = s.row_means[i];
            if mean > worst_spam_mean {
                worst_spam_mean = mean;
                worst_spam = tactics[i].name();
            }
            let mut best_comp = 0.0f32;
            for c in 8..12 {
                best_comp = best_comp.max(m[c][i]);
            }
            min_best_comp = min_best_comp.min(best_comp);
        }
        let mut comp_vs_spam = Vec::new();
        for c in 8..n {
            let avg: f32 = (0..8).map(|j| m[c][j]).sum::<f32>() / 8.0;
            comp_vs_spam.push(format!("{}={:.2}", &tactics[c].name()[6..], avg));
        }
        println!(
            "spam: worst mean {:.2} ({}), weakest spam counter {:.2} | comp vs spam: {}",
            worst_spam_mean,
            worst_spam,
            min_best_comp,
            comp_vs_spam.join(" ")
        );
    }
}
