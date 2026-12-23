//! Desktop entry point (development + verification target). The Android build uses
//! `src/android_entry.rs`; both share everything else.

use macroquad::prelude::*;

use inkfront::app::ui::Ui;
use inkfront::app::{Action, App, Screen, ShopTab};
use inkfront::data::profile::Profile;
use inkfront::data::units::{def, UnitId};
use inkfront::render;
use inkfront::sim::Team;
use inkfront::storage;

fn window_conf() -> Conf {
    // INKFONT_WIN=1600x720 lets the screenshot harness exercise wide viewports.
    let (ww, wh) = std::env::var("INKFONT_WIN")
        .ok()
        .and_then(|s| {
            let mut it = s.split('x');
            Some((it.next()?.parse::<i32>().ok()?, it.next()?.parse::<i32>().ok()?))
        })
        .unwrap_or((1280, 720));
    Conf {
        window_title: "INKFRONT — Endless Doodle War".to_owned(),
        window_width: ww,
        window_height: wh,
        window_resizable: true,
        high_dpi: false,
        ..Default::default()
    }
}

/// A hand-made mid-game save used for screenshots and manual smoke tests.
fn demo_profile() -> Profile {
    let mut p = Profile::new_game();
    p.gold = 1240;
    p.gems = 14;
    p.cleared_max = 14;
    p.best_stage = 15;
    p.unit_levels = [8, 6, 5, 4, 3, 2, 0, 0];
    p.meta = [4, 3, 2, 3, 3, 2, 4, 1];
    p.loadout = [true, true, true, true, true, false, false, false];
    p.sanitize();
    p
}

#[cfg(not(target_os = "android"))]
fn auto_spawn(app: &mut App) {
    if let Some(sess) = app.battle.as_mut() {
        let b = &sess.battle;
        if b.outcome().is_some() {
            return;
        }
        let cap = b.mana_cap();
        let affordable: Vec<UnitId> = b.cfg.loadout.iter().copied().filter(|id| b.card_affordable(*id)).collect();
        if affordable.is_empty() {
            return;
        }
        let pick = if b.mana >= cap * 0.70 {
            *affordable.iter().max_by_key(|id| def(**id).mana_cost).unwrap()
        } else if b.alive_count(Team::Player) < 5 {
            *affordable.iter().min_by_key(|id| def(**id).mana_cost).unwrap()
        } else {
            return;
        };
        sess.battle.try_spawn(pick);
    }
}

/// Prepare a scripted screenshot state. Returns the label written to stdout.
#[cfg(not(target_os = "android"))]
fn setup_shot(app: &mut App, name: &str) {
    let empty = Ui { mx: -500.0, my: -500.0, ..Default::default() };
    match name {
        "title" => {
            app.profile = demo_profile();
            app.screen = Screen::Title;
        }
        "stage" => {
            app.profile = demo_profile();
            app.screen = Screen::StageSelect;
            app.selected_stage = 15;
        }
        "shop" => {
            app.profile = demo_profile();
            app.screen = Screen::Shop;
            app.shop_tab = ShopTab::Units;
        }
        "shop2" => {
            app.profile = demo_profile();
            app.screen = Screen::Shop;
            app.shop_tab = ShopTab::Fortress;
        }
        "help" => {
            app.screen = Screen::Help;
        }
        "settings" => {
            app.profile = demo_profile();
            app.profile.settings.music = false;
            app.screen = Screen::Settings;
        }
        "battle" | "battle_late" | "pause" => {
            let (stage, secs) = if name == "battle_late" { (15u32, 46.0) } else { (8u32, 24.0) };
            app.profile = demo_profile();
            app.start_battle(stage);
            let mut t = 0.0;
            while t < secs {
                auto_spawn(app);
                app.update(1.0 / 60.0, &empty);
                t += 1.0 / 60.0;
            }
            if name == "pause" {
                app.apply(Action::TogglePause);
            }
        }
        "result" | "defeat" => {
            app.profile = demo_profile();
            let stage = if name == "result" { 1 } else { 30 };
            if name == "defeat" {
                app.profile.meta = [0; 8];
                app.profile.unit_levels = [2, 1, 1, 0, 0, 0, 0, 0];
                app.profile.loadout = [true, true, true, false, false, false, false, false];
                app.profile.best_stage = 31;
                app.profile.cleared_max = 30;
            }
            app.start_battle(stage);
            let mut guard = 0;
            loop {
                auto_spawn(app);
                app.update(1.0 / 60.0, &empty);
                guard += 1;
                if app.battle.as_ref().map_or(true, |s| s.result.is_some()) || guard > 60 * 600 {
                    break;
                }
            }
            // Let the overlay animation finish
            for _ in 0..40 {
                app.update(1.0 / 60.0, &empty);
            }
        }
        "clash" | "clash_late" => {
            // Maxed roster vs a late-stage Color Tribe: used to eyeball flying, shots and statuses.
            let mut p = Profile::new_game();
            p.gold = 99_999;
            p.gems = 999;
            p.cleared_max = 33;
            p.best_stage = 34;
            p.unit_levels = [10, 10, 10, 10, 10, 10, 10, 10];
            p.meta = [20, 20, 20, 20, 20, 20, 20, 20];
            p.loadout = [false, true, false, true, true, true, true, true];
            p.sanitize();
            app.profile = p;
            app.start_battle(34);
            if let Some(sess) = app.battle.as_mut() {
                sess.set_cam_x((inkfront::sim::WORLD_W - inkfront::sim::VIEW_W) * 0.5);
            }
            let secs = if name == "clash_late" { 33.0 } else { 17.0 };
            let mut t = 0.0;
            while t < secs {
                auto_spawn(app);
                app.update(1.0 / 60.0, &empty);
                t += 1.0 / 60.0;
            }
        }
        "real_title" => {
            app.profile = Profile::new_game();
            app.screen = Screen::Title;
        }
        other => {
            eprintln!("unknown shot '{other}'");
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let shot = std::env::var("INKFONT_SHOT").ok();
    let animate = std::env::var("INKFONT_ANIMATE").is_ok();
    let profile = if shot.is_some() { Profile::new_game() } else { storage::load() };
    let mut app = App::new(profile);
    if let Some(name) = shot.as_deref() {
        setup_shot(&mut app, name);
    }
    let mut frame: u32 = 0;
    loop {
        let dt = get_frame_time().min(0.1);
        let (sw, sh) = (screen_width(), screen_height());
        // Logical viewport: 16:9 or wider grows sideways (no black bars), narrower grows down.
        let (vw, vh) = render::theme::viewport_for(sw, sh);
        render::theme::set_viewport(vw, vh);
        inkfront::sim::set_view_w(vw);
        let scale = (sw / vw).min(sh / vh);
        let (mx, my) = mouse_position();
        let ui = Ui {
            mx: (mx - sw * 0.5) / scale + vw * 0.5,
            my: (my - sh * 0.5) / scale + vh * 0.5,
            down: is_mouse_button_down(MouseButton::Left),
            pressed: is_mouse_button_pressed(MouseButton::Left),
            released: is_mouse_button_released(MouseButton::Left),
            time: app.time,
        };

        // desktop convenience: number keys 1..6 deploy cards
        if ui.pressed || ui.down {
            // no-op; card clicks are handled by the HUD
        }
        for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6].iter().enumerate() {
            if is_key_pressed(*key) {
                if let Some(sess) = app.battle.as_ref() {
                    if let Some(id) = sess.battle.cfg.loadout.get(i).copied() {
                        app.apply(Action::Spawn(id));
                    }
                }
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            app.apply(Action::Back);
        }
        if is_key_pressed(KeyCode::F12) {
            let img = get_screen_data();
            let path = format!("/tmp/inkfront_f12_{}.png", frame);
            img.export_png(&path);
            println!("screenshot {path}");
        }

        if let Some(sess) = app.battle.as_mut() {
            // Arrow keys / A & D pan the battlefield camera smoothly.
            let pan_speed = 680.0 * dt;
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                sess.set_cam_x(sess.cam_x - pan_speed);
            }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                sess.set_cam_x(sess.cam_x + pan_speed);
            }
            // Mouse wheel scrolls horizontally.
            let (_, wy) = mouse_wheel();
            if wy.abs() > 0.01 {
                sess.set_cam_x(sess.cam_x - wy * 52.0);
            }
            // Drag/swipe on the battlefield canvas (between HUD top & bottom) to scroll.
            sess.handle_drag_pan(&ui);
        }
        if shot.is_none() || animate || frame < 3 {
            app.update(dt, &ui);
        }
        clear_background(render::theme::PAPER);
        let cam = Camera2D {
            // NOTE: macroquad multiplies zoom.y by -1 for screen renders, so a positive
            // zoom.y here reproduces its pixel-perfect y-down projection.
            zoom: vec2(2.0 * scale / sw, 2.0 * scale / sh),
            target: vec2(vw * 0.5, vh * 0.5),
            ..Default::default()
        };
        set_camera(&cam);
        let actions = render::draw(&app, &ui);
        app.apply_all(actions);
        set_default_camera();

        if app.save_requested {
            if shot.is_none() {
                storage::save(&app.profile);
            }
            app.save_requested = false;
        }
        if app.quit {
            break;
        }

        frame += 1;
        next_frame().await;
    }
}
