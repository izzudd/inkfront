//! Android entry point. The Java glue (`MainActivity`) calls `quad_main` on its worker
//! thread; desktop uses `src/main.rs` instead.

use macroquad::prelude::*;

use crate::app::App;
use crate::storage;

#[no_mangle]
pub extern "C" fn quad_main() {
    macroquad::Window::new("INKFRONT", game_loop());
}

/// Java bridge: `id.izzudd.inkfront.InkBridge.nativeSetFilesDir(String)`.
#[no_mangle]
pub extern "system" fn Java_id_izzudd_inkfront_InkBridge_nativeSetFilesDir<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    path: jni::objects::JString<'local>,
) {
    if let Ok(s) = env.get_string(&path) {
        let s: String = s.into();
        storage::set_android_files_dir(s);
    }
}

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

async fn game_loop() {
    let _ = window_conf();
    let profile = storage::load();
    let mut app = App::new(profile);
    loop {
        let dt = get_frame_time().min(0.1);
        let (sw, sh) = (screen_width(), screen_height());
        let scale = (sw / 1280.0).min(sh / 720.0);
        let (mx, my) = mouse_position();
        let ui = crate::app::ui::Ui {
            mx: (mx - sw * 0.5) / scale + 640.0,
            my: (my - sh * 0.5) / scale + 360.0,
            down: touches().iter().any(|t| t.phase == TouchPhase::Started || t.phase == TouchPhase::Stationary || t.phase == TouchPhase::Moved)
                || is_mouse_button_down(MouseButton::Left),
            pressed: touches().iter().any(|t| t.phase == TouchPhase::Started) || is_mouse_button_pressed(MouseButton::Left),
            released: touches().iter().any(|t| t.phase == TouchPhase::Ended) || is_mouse_button_released(MouseButton::Left),
            time: app.time,
        };
        app.update(dt, &ui);
        clear_background(crate::render::theme::DESK);
        let cam = Camera2D {
            zoom: vec2(2.0 * scale / sw, 2.0 * scale / sh),
            target: vec2(640.0, 360.0),
            ..Default::default()
        };
        set_camera(&cam);
        let actions = crate::render::draw(&app, &ui);
        app.apply_all(actions);
        set_default_camera();
        if app.save_requested {
            storage::save(&app.profile);
            app.save_requested = false;
        }
        next_frame().await;
    }
}
