//! Balance bands from spec.md §14, measured with the bot-vs-bot duel harness.

use inkfront::sim::bot::run_campaign;
use inkfront::sim::duel::{all_tactics, matrix};

/// Tactics 0..8 are single-class spam; 8..13 are compositions.
const LEVELS: [u8; 3] = [1, 5, 10];
const SPAM: usize = 8;
const FIRST_COMBO: usize = 8;
const TACTICS: usize = 13;

fn stats(level: u8) -> (Vec<Vec<f32>>, Vec<f32>) {
    let (m, _, _) = matrix(&all_tactics(), level, &[1, 2]);
    let mean: Vec<f32> = (0..TACTICS)
        .map(|i| (0..TACTICS).filter(|j| *j != i).map(|j| m[i][j]).sum::<f32>() / (TACTICS - 1) as f32)
        .collect();
    (m, mean)
}

#[test]
fn single_class_spam_cannot_win_the_field() {
    for lvl in LEVELS {
        let (_, mean) = stats(lvl);
        for s in 0..SPAM {
            assert!(
                mean[s] <= 0.82,
                "level {}: pure spam of class {} wins {:.0}% of its matchups",
                lvl,
                s,
                mean[s] * 100.0
            );
        }
    }
}

#[test]
fn every_spam_class_has_a_composition_counter() {
    for lvl in LEVELS {
        let (m, _) = stats(lvl);
        for s in 0..SPAM {
            let best = (FIRST_COMBO..TACTICS).map(|c| m[c][s]).fold(0.0f32, f32::max);
            assert!(
                best >= 0.65,
                "level {}: spamming class {} is not beaten by any composition (best {:.2})",
                lvl,
                s,
                best
            );
        }
    }
}

#[test]
fn compositions_beat_pure_spam() {
    for lvl in LEVELS {
        let (m, _) = stats(lvl);
        let vs_spam = |c: usize| (0..SPAM).map(|s| m[c][s]).sum::<f32>() / SPAM as f32;
        assert!(vs_spam(9) >= 0.64, "level {}: tank+dps only wins {:.2} vs pure spam", lvl, vs_spam(9));
        assert!(vs_spam(12) >= 0.55, "level {}: the adaptive comp only wins {:.2} vs pure spam", lvl, vs_spam(12));
    }
}

#[test]
fn no_composition_is_unbeatable() {
    for lvl in LEVELS {
        let (m, _) = stats(lvl);
        for c in FIRST_COMBO..TACTICS {
            let counter = (0..TACTICS).filter(|j| *j != c).map(|j| m[j][c]).fold(0.0f32, f32::max);
            assert!(
                counter >= 0.55,
                "level {}: composition {} has no counter (best {:.2})",
                lvl,
                c,
                counter
            );
        }
    }
}

#[test]
fn early_stages_are_gentle() {
    let res = run_campaign(3, 4);
    assert!(res.reached_stage >= 3, "bot reached only stage {}", res.reached_stage);
    assert_eq!(res.stages.len(), 3);
    for s in &res.stages {
        assert!(s.attempts <= 3, "stage {} took {} attempts", s.stage, s.attempts);
        assert!(s.seconds_total < 600.0, "stage {} took {:.0}s", s.stage, s.seconds_total);
    }
}

#[test]
fn campaign_curve_is_playable() {
    let res = run_campaign(25, 6);
    let wins: Vec<_> = res.stages.iter().filter(|s| s.won).collect();
    assert!(wins.len() >= 20, "bot only cleared {} of 25 stages", wins.len());
    let avg: f32 = wins.iter().map(|s| s.attempts as f32).sum::<f32>() / wins.len() as f32;
    assert!((1.0..=2.2).contains(&avg), "avg attempts {:.2} outside the 1.0-2.2 band", avg);
    let bow: f32 = wins.iter().map(|s| s.bow_share).sum::<f32>() / wins.len() as f32;
    assert!((0.08..=0.45).contains(&bow), "bow share {:.2} outside the band", bow);
    let prof = &res.profile;
    assert!(prof.total_meta_levels() > 0, "bot never bought an upgrade");
    assert!(prof.gold < 100_000, "gold is inflating: {}", prof.gold);
}
