//! Core rule tests against the public simulation API.

use inkfront::data::units::UnitId;
use inkfront::sim::*;

fn cfg(stage: u32) -> BattleConfig {
    BattleConfig::for_stage(stage)
}

fn cfg_with(loadout: Vec<UnitId>, levels: &[(UnitId, u8)]) -> BattleConfig {
    let mut c = cfg(1);
    c.loadout = loadout;
    for (id, lvl) in levels {
        c.levels[id.index()] = *lvl;
    }
    c
}

#[test]
fn spawn_spends_mana_and_starts_cooldown() {
    let mut b = Battle::new(cfg(1));
    let start = b.mana;
    assert!(b.try_spawn(UnitId::Warrior));
    assert!((b.mana - (start - 10.0)).abs() < 0.01);
    assert_eq!(b.alive_count(Team::Player), 1);
    // Immediate second spawn is blocked by global lock and/or cooldown.
    assert!(!b.try_spawn(UnitId::Warrior));
    b.simulate(0.8);
    assert!(b.try_spawn(UnitId::Warrior));
    assert_eq!(b.alive_count(Team::Player), 2);
}

#[test]
fn spawn_refused_without_mana_or_loadout() {
    let mut b = Battle::new(cfg(1));
    b.mana = 0.0;
    assert!(!b.try_spawn(UnitId::Warrior));
    assert_eq!(b.alive_count(Team::Player), 0);

    // Ninja is not in the default loadout.
    let mut b2 = Battle::new(cfg(1));
    b2.mana = 500.0;
    assert!(!b2.try_spawn(UnitId::Ninja));
}

#[test]
fn unit_levels_raise_hp() {
    let mut b = Battle::new(cfg_with(vec![UnitId::Warrior], &[(UnitId::Warrior, 1)]));
    assert!(b.try_spawn(UnitId::Warrior));
    let hp1 = b.units[0].max_hp;
    let mut b10 = Battle::new(cfg_with(vec![UnitId::Warrior], &[(UnitId::Warrior, 10)]));
    assert!(b10.try_spawn(UnitId::Warrior));
    let hp10 = b10.units[0].max_hp;
    // 1.72 level scale * 1.55 tier 3 hp (Shield Knight)
    assert!((hp10 / hp1 - 1.72 * 1.55).abs() < 0.01, "hp1={} hp10={}", hp1, hp10);
}

#[test]
fn soldiers_march_and_break_the_enemy_tower() {
    let mut c = cfg(1);
    c.mana_cap = 5000.0;
    c.mana_regen = 500.0;
    c.cooldown_mult = 0.1;
    c.loadout = vec![UnitId::Goblin];
    c.levels[UnitId::Goblin.index()] = 10;
    let mut b = Battle::new(c);
    let mut t = 0.0;
    while b.outcome().is_none() && t < 120.0 {
        b.try_spawn(UnitId::Goblin);
        b.simulate(0.25);
        t += 0.25;
    }
    assert_eq!(b.outcome(), Some(Outcome::Victory), "battle state: {:?}", b);
    assert_eq!(b.tower_hp(Team::Enemy), 0.0);
    assert!(b.kills() > 0);
    assert!(b.gold_earned() > 0);
}

#[test]
fn weak_tower_falls_to_the_first_raid() {
    let mut c = cfg(1);
    c.player_tower_hp = 30.0;
    let mut b = Battle::new(c);
    let mut t = 0.0;
    while b.outcome().is_none() && t < 120.0 {
        b.simulate(0.25);
        t += 0.25;
    }
    assert_eq!(b.outcome(), Some(Outcome::Defeat), "state {:?}", b);
    assert_eq!(b.tower_hp(Team::Player), 0.0);
}

#[test]
fn bow_auto_fires_and_damages_the_enemy() {
    let mut b = Battle::new(cfg(1));
    b.simulate(45.0);
    assert!(b.stats.arrows_fired > 3, "arrows fired: {}", b.stats.arrows_fired);
    assert!(b.stats.bow_damage > 0.0, "bow damage: {}", b.stats.bow_damage);
}

#[test]
fn bow_manual_mode_and_angle_clamp() {
    let mut c = cfg(1);
    c.bow_manual = true;
    c.bow_angle = 30.0;
    let mut b = Battle::new(c);
    b.simulate(4.0);
    assert!(b.stats.arrows_fired >= 3, "manual arrows: {}", b.stats.arrows_fired);
    assert!(b.bow.manual);
    b.set_bow_angle(200.0);
    assert!((b.bow.angle_deg - 70.0).abs() < 0.01);
    b.set_bow_manual(false);
    b.simulate(1.0);
    assert!(!b.bow.manual);
}

#[test]
fn statue_upgrade_raises_cap_and_regen() {
    let mut b = Battle::new(cfg(1));
    let cap0 = b.mana_cap();
    let regen0 = b.mana_regen();
    b.mana = 40.0;
    assert!(!b.try_upgrade_statue());
    b.mana = 45.0;
    assert!(b.try_upgrade_statue());
    assert_eq!(b.statue_level, 1);
    assert!((b.mana_cap() - cap0 * 1.10).abs() < 0.01);
    assert!((b.mana_regen() - regen0 * 1.15).abs() < 0.01);
    assert!((b.mana - 0.0).abs() < 0.01);
    for _ in 0..10 {
        b.mana = 1000.0;
        let _ = b.try_upgrade_statue();
    }
    assert_eq!(b.statue_level, 5);
    assert!(b.next_statue_cost().is_none());
}

#[test]
fn ranged_units_stop_before_the_tower() {
    let mut c = cfg_with(vec![UnitId::Gunner], &[(UnitId::Gunner, 1)]);
    c.mana_cap = 500.0;
    let mut b = Battle::new(c);
    assert!(b.try_spawn(UnitId::Gunner));
    b.simulate(40.0);
    for u in b.units.iter().filter(|u| u.team == Team::Player) {
        assert!(u.x <= ENEMY_FRONT + 0.01, "gunner at {}", u.x);
    }
}

#[test]
fn determinism_same_seed_same_battle() {
    let run = || {
        let mut c = cfg(7);
        c.loadout = vec![UnitId::Warrior];
        c.mana_cap = 400.0;
        c.mana_regen = 30.0;
        c.seed = 42;
        let mut b = Battle::new(c);
        for tick in 0..3600 {
            if tick % 7 == 0 {
                b.try_spawn(UnitId::Warrior);
            }
            if tick == 900 {
                b.try_upgrade_statue();
            }
            b.step(MAX_STEP);
        }
        (
            b.tower_hp(Team::Player).to_bits(),
            b.tower_hp(Team::Enemy).to_bits(),
            b.units.iter().map(|u| (u.id, u.x.to_bits(), u.hp.to_bits())).collect::<Vec<_>>(),
            b.kills(),
            b.gold_earned(),
            b.outcome().map(|o| format!("{:?}", o)),
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn enemy_scaling_uses_stage_numbers() {
    let b1 = Battle::new(cfg(1));
    let b20 = Battle::new(cfg(20));
    assert!(b20.tower_max_hp(Team::Enemy) > b1.tower_max_hp(Team::Enemy) * 2.0);
    assert!(b20.enemy_hp_mult > b1.enemy_hp_mult);
    assert!(b20.enemy_mana_regen > b1.enemy_mana_regen);
    assert!(b20.ai.roster.len() > b1.ai.roster.len());
}

#[test]
fn camera_pans_with_the_runtime_view_width() {
    // Wide screens widen the visible lane window instead of adding black bars.
    assert_eq!(view_w(), VIEW_W);
    set_view_w(1600.0);
    assert_eq!(view_w(), 1600.0);
    set_view_w(99_999.0);
    assert_eq!(view_w(), WORLD_W);
    set_view_w(VIEW_W);
    assert_eq!(view_w(), VIEW_W);
}

#[test]
fn drag_pan_scrolls_and_clamps_the_camera() {
    use inkfront::app::battle::BattleSession;
    use inkfront::app::ui::Ui;
    use inkfront::data::profile::Profile;
    let p = Profile::new_game();
    let mut s = BattleSession::new(&p, 1);
    set_view_w(VIEW_W);
    let mk = |mx: f32, down: bool, pressed: bool| Ui { mx, my: 300.0, down, pressed, released: false, time: 0.0 };
    // Finger down at 600, drag left to 380 -> the camera looks 220 px further right.
    s.handle_drag_pan(&mk(600.0, true, true));
    s.handle_drag_pan(&mk(380.0, true, false));
    assert!((s.cam_x - 220.0).abs() < 0.01, "cam {}", s.cam_x);
    // Lifting the finger ends the drag; moving afterwards must not scroll.
    s.handle_drag_pan(&mk(100.0, false, false));
    assert!(!s.dragging_cam);
    s.handle_drag_pan(&mk(20.0, true, false));
    assert!((s.cam_x - 220.0).abs() < 0.01, "cam after release {}", s.cam_x);
    // Dragging past the left edge clamps at 0 instead of going negative.
    let far = (s.cam_x).abs();
    s.handle_drag_pan(&mk(600.0, true, true));
    s.handle_drag_pan(&mk(3000.0, true, false));
    assert_eq!(s.cam_x, 0.0);
    let _ = far;
}
