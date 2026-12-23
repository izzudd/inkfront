//! Shared frame loop used by the Android and web entry points (desktop has its own in
//! `src/main.rs` because it also carries the screenshot harness and keyboard shortcuts).

use macroquad::prelude::*;

use crate::app::ui::Ui;
use crate::app::{Action, App};
use crate::render;
use crate::storage;

fn window_conf() -> Conf {
    Conf {
        window_title: "INKFRONT".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: false,
        ..Default::default()
    }
}

pub async fn run() {
    let _ = window_conf();
    let profile = storage::load();
    let mut app = App::new(profile);
    loop {
        let dt = get_frame_time().min(0.1);
        let (sw, sh) = (screen_width(), screen_height());
        // Logical viewport: 16:9 or wider grows sideways (no black bars), narrower grows down.
        let (vw, vh) = theme::viewport_for(sw, sh);
        theme::set_viewport(vw, vh);
        crate::sim::set_view_w(vw);
        let scale = (sw / vw).min(sh / vh);
        let (mx, my) = mouse_position();
        let ui = Ui {
            mx: (mx - sw * 0.5) / scale + vw * 0.5,
            my: (my - sh * 0.5) / scale + vh * 0.5,
            down: touches().iter().any(|t| t.phase == TouchPhase::Started || t.phase == TouchPhase::Stationary || t.phase == TouchPhase::Moved)
                || is_mouse_button_down(MouseButton::Left),
            pressed: touches().iter().any(|t| t.phase == TouchPhase::Started) || is_mouse_button_pressed(MouseButton::Left),
            released: touches().iter().any(|t| t.phase == TouchPhase::Ended) || is_mouse_button_released(MouseButton::Left),
            time: app.time,
        };
        // Swipe / mouse-drag on the lane pans the battlefield camera on touch devices too.
        if let Some(sess) = app.battle.as_mut() {
            sess.handle_drag_pan(&ui);
            let (_, wy) = mouse_wheel();
            if wy.abs() > 0.01 {
                sess.set_cam_x(sess.cam_x - wy * 52.0);
            }
        }
        handle_shortcuts(&mut app, dt);
        #[cfg(target_os = "android")]
        if crate::android_entry::take_back_pressed() {
            app.apply(Action::Back);
        }
        app.update(dt, &ui);
        clear_background(theme::PAPER);
        let cam = Camera2D {
            // Positive zoom.y reproduces macroquad's y-down screen projection (see render notes).
            zoom: vec2(2.0 * scale / sw, 2.0 * scale / sh),
            target: vec2(vw * 0.5, vh * 0.5),
            ..Default::default()
        };
        set_camera(&cam);
        let actions = render::draw(&app, &ui);
        app.apply_all(actions);
        set_default_camera();
        if app.save_requested {
            storage::save(&app.profile);
            app.save_requested = false;
        }
        if app.quit {
            #[cfg(target_os = "android")]
            crate::android_entry::request_exit();
            app.quit = false;
        }
        next_frame().await;
    }
}

use crate::render::theme;

/// Keyboard shortcuts (web build; the desktop loop in `main.rs` has its own copy).
/// The matching hints are drawn on the HUD buttons when `theme::KEY_HINTS` is on.
fn handle_shortcuts(app: &mut App, dt: f32) {
    use macroquad::prelude::KeyCode;
    // 1..6 deploy the six loadout cards.
    for (i, key) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
    ]
    .iter()
    .enumerate()
    {
        if is_key_pressed(*key) {
            if let Some(sess) = app.battle.as_ref() {
                if let Some(id) = sess.battle.cfg.loadout.get(i).copied() {
                    app.apply(Action::Spawn(id));
                }
            }
        }
    }
    if is_key_pressed(KeyCode::A) {
        app.apply(Action::ToggleBowMode);
    }
    if is_key_pressed(KeyCode::U) {
        app.apply(Action::Statue);
    }
    if is_key_pressed(KeyCode::F) {
        app.apply(Action::ToggleSpeed);
    }
    if is_key_pressed(KeyCode::P) {
        app.apply(Action::TogglePause);
    }
    if is_key_pressed(KeyCode::Escape) {
        app.apply(Action::Back);
    }
    // Left / Right nudge the aim angle while the bow is in MANUAL mode.
    let mut delta = 0.0;
    if is_key_down(KeyCode::Left) {
        delta -= 2.0;
    }
    if is_key_down(KeyCode::Right) {
        delta += 2.0;
    }
    if delta != 0.0 {
        let manual = app.battle.as_ref().map_or(false, |s| s.battle.bow.manual);
        if manual {
            if let Some(sess) = app.battle.as_ref() {
                let a = sess.battle.bow.angle_deg + delta;
                app.apply(Action::AimAngle(a));
            }
        } else if let Some(sess) = app.battle.as_mut() {
            // Not aiming: Left/Right pan the wide battlefield.
            let c = sess.cam_x + delta * 0.5 * 680.0 * dt;
            sess.set_cam_x(c);
        }
    }
}
