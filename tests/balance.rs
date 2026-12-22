//! Balance bands from spec.md section 7, measured with the ReferenceBot.

use inkfront::data::units::{def, ALL_UNITS};
use inkfront::sim::bot::{probe_unit, run_campaign};

#[test]
fn unit_efficiency_is_within_band() {
    let probes: Vec<_> = ALL_UNITS.iter().map(|u| probe_unit(*u, 1)).collect();
    let mean: f32 = probes.iter().map(|p| p.efficiency).sum::<f32>() / probes.len() as f32;
    for p in &probes {
        let ratio = p.efficiency / mean;
        assert!(
            (0.65..=1.35).contains(&ratio),
            "{} is {}% off the mean efficiency ({:.2} vs {:.2})",
            def(p.id).base_name,
            (ratio - 1.0) * 100.0,
            p.efficiency,
            mean
        );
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
