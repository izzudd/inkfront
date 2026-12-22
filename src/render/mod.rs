//! Rendering dispatch. Every screen draws itself and returns a list of actions
//! for the app to apply (immediate-mode UI, single source of truth in `App`).

pub mod battlefield;
pub mod hud;
pub mod icons;
pub mod screens;
pub mod shop;
pub mod sketch;
pub mod theme;

use crate::app::battle::BattleSession;
use crate::app::ui::Ui;
use crate::app::{Action, App, Screen};


pub fn draw(app: &App, ui: &Ui) -> Vec<Action> {
    let mut actions: Vec<Action> = Vec::new();
    if let Some(sess) = app.battle.as_ref() {
        draw_battle(app, sess, ui, &mut actions);
    } else {
        match app.screen {
            Screen::Title => screens::draw_title(app, ui, &mut actions),
            Screen::StageSelect => screens::draw_stage_select(app, ui, &mut actions),
            Screen::Shop => shop::draw_shop(app, ui, &mut actions),
            Screen::Help => screens::draw_help(app, ui, &mut actions),
            Screen::Settings => screens::draw_settings(app, ui, &mut actions),
        }
    }
    // Global desktop shortcuts (ignored on touch devices)
    use macroquad::prelude::*;
    if is_key_pressed(KeyCode::Escape) {
        if app.battle.is_some() {
            actions.push(Action::TogglePause);
        } else if app.screen != Screen::Title {
            actions.push(Action::GoTitle);
        }
    }
    actions
}

pub fn draw_battle(app: &App, sess: &BattleSession, ui: &Ui, actions: &mut Vec<Action>) {
    battlefield::draw_battlefield(sess, ui, app.profile.settings.screen_shake);
    hud::draw_hud(sess, ui, actions);
    if let Some(res) = sess.result.as_ref() {
        hud::draw_result(res, ui, actions, app.time);
    } else if sess.show_pause_menu {
        hud::draw_pause_menu(sess, ui, actions);
    }
}
