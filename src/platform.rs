//! Shared frame loop used by the Android and web entry points (desktop has its own in
//! `src/main.rs` because it also carries the screenshot harness and keyboard shortcuts).

use macroquad::prelude::*;

use crate::app::ui::Ui;
use crate::app::App;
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
        let scale = (sw / 1280.0).min(sh / 720.0);
        let (mx, my) = mouse_position();
        let ui = Ui {
            mx: (mx - sw * 0.5) / scale + 640.0,
            my: (my - sh * 0.5) / scale + 360.0,
            down: touches().iter().any(|t| t.phase == TouchPhase::Started || t.phase == TouchPhase::Stationary || t.phase == TouchPhase::Moved)
                || is_mouse_button_down(MouseButton::Left),
            pressed: touches().iter().any(|t| t.phase == TouchPhase::Started) || is_mouse_button_pressed(MouseButton::Left),
            released: touches().iter().any(|t| t.phase == TouchPhase::Ended) || is_mouse_button_released(MouseButton::Left),
            time: app.time,
        };
        app.update(dt, &ui);
        clear_background(theme::DESK);
        let cam = Camera2D {
            // Positive zoom.y reproduces macroquad's y-down screen projection (see render notes).
            zoom: vec2(2.0 * scale / sw, 2.0 * scale / sh),
            target: vec2(640.0, 360.0),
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
        next_frame().await;
    }
}

use crate::render::theme;
