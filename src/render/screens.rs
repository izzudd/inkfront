//! Menu screens: title, stage select (with loadout picker) and how-to-play.

use macroquad::prelude::*;

use crate::data::stages::{self, tempo};
use crate::data::units::{def, display_name, flying_at, tier_index, UnitId, ALL_UNITS, LOADOUT_SLOTS};
use crate::data::upgrades;

use super::icons::{class_icon, unit_doodle, unit_portrait, DoodlePose};
use super::sketch::*;
use super::theme::*;
use crate::app::ui::{Rect, Ui};
use crate::app::{Action, App, SettingId, ShopTab};

/// Shared header for menu screens: title, currency readout and a BACK button.
pub fn menu_header(ui: &Ui, app: &App, title: &str, actions: &mut Vec<Action>, back: Action) {
    let dx = menu_dx();
    label(title, 64.0 + dx, 66.0, 46.0, INK, Align::Left, false);
    // squiggle underline
    ink_stroke(vec2(62.0 + dx, 78.0), vec2(62.0 + dx + text_w(title, 46.0) + 12.0, 78.0), 3.4, INK, 1301);
    currency_bar(ui, app, 700.0 + dx, 44.0);
    if button(ui, Rect::new(1096.0 + dx, 22.0, 152.0, 50.0), "< BACK", PAPER_DIM, PAPER_CARD, true, 1302) {
        actions.push(back);
    }
}

pub fn currency_bar(ui: &Ui, app: &App, x: f32, y: f32) {
    let _ = ui;
    let r = Rect::new(x, 18.0, 372.0, 56.0);
    ink_box(r, with_alpha(PAPER_CARD, 0.9), INK, 2.4, 1303);
    coin(vec2(r.x + 30.0, r.y + 28.0), 15.0);
    label(&format!("{}", app.profile.gold), r.x + 52.0, r.y + 37.0, 28.0, INK, Align::Left, false);
    gem(vec2(r.x + 212.0, r.y + 28.0), 15.0);
    label(&format!("{}", app.profile.gems), r.x + 234.0, r.y + 37.0, 28.0, INK, Align::Left, false);
    let _ = y;
}

pub fn toast_view(app: &App) {
    if let Some((msg, t)) = &app.toast {
        let a = (t / 0.4).clamp(0.0, 1.0).min(1.0);
        let w = text_w(msg, 24.0) + 56.0;
        let r = Rect::new((vw() - w) * 0.5, vh() - 74.0, w, 50.0);
        draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, with_alpha(INK, 0.25 * a));
        ink_box(r, with_alpha(PAPER_CARD, a), with_alpha(INK, a), 2.6, 1304);
        label_mid(msg, r.center().0, r.center().1, 24.0, with_alpha(INK, a));
    }
}

// ---------------------------------------------------------------- title

pub fn draw_title(app: &App, ui: &Ui, actions: &mut Vec<Action>) {
    paper_page();
    let t = app.time;

    // logo
    draw_text("INKFRONT", vw() * 0.5 - text_w("INKFRONT", 118.0) * 0.5 + 6.0, 168.0 + 7.0, 118.0, with_alpha(INK, 0.18));
    label("INKFRONT", vw() * 0.5, 168.0, 118.0, INK, Align::Center, false);
    ink_stroke(vec2(vw() * 0.5 - 306.0, 186.0), vec2(vw() * 0.5 + 306.0, 186.0), 5.0, INK, 1311);
    ink_stroke(vec2(vw() * 0.5 - 250.0, 198.0), vec2(vw() * 0.5 + 250.0, 198.0), 3.0, with_alpha(INK, 0.7), 1321);
    label("ENDLESS  DOODLE  WAR", vw() * 0.5, 244.0, 34.0, C_RED_DARK, Align::Center, false);

    // marching doodles: the Black & White Tribe on the left, the Color Tribe on the right
    let gy = 400.0;
    for (i, (id, lvl)) in [(UnitId::Warrior, 5), (UnitId::Ninja, 2), (UnitId::Gunner, 1), (UnitId::Wizard, 1)]
        .iter()
        .enumerate()
    {
        let x = vw() * 0.5 - 510.0 + i as f32 * 78.0 + ((t * 0.6 + i as f32).fract() * 6.0);
        unit_doodle(*id, tier_index(*lvl), false, vec2(x, gy), 1.15, t, i as f32 * 0.31, 0.0, false, flying_at(*id, *lvl), DoodlePose { walk_dist: t * 90.0 + i as f32 * 14.0, is_moving: true, hit_flash: 0.0, in_ui: true });
    }
    for (i, (id, lvl)) in [(UnitId::Goblin, 3), (UnitId::Cannon, 2), (UnitId::Angel, 1), (UnitId::Golem, 2)]
        .iter()
        .enumerate()
    {
        let x = vw() * 0.5 + 510.0 - i as f32 * 78.0;
        unit_doodle(*id, tier_index(*lvl), true, vec2(x, gy), 1.15, t, i as f32 * 0.47, 0.0, true, flying_at(*id, *lvl), DoodlePose { walk_dist: t * 75.0 + i as f32 * 11.0, is_moving: true, hit_flash: 0.0, in_ui: true });
    }
    // VS burst
    let vc = vec2(vw() * 0.5, 356.0);
    let pulse = 1.0 + (t * 2.4).sin() * 0.04;
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        draw_line(vc.x + a.cos() * 46.0 * pulse, vc.y + a.sin() * 46.0 * pulse, vc.x + a.cos() * 62.0 * pulse, vc.y + a.sin() * 62.0 * pulse, 3.0, with_alpha(C_RED, 0.55));
    }
    label_mid("VS", vc.x, vc.y, 64.0, INK);
    draw_line(62.0, gy + 6.0, vw() - 62.0, gy + 6.0, 3.0, INK);

    // buttons
    if button(ui, Rect::new(vw() * 0.5 - 180.0, 428.0, 360.0, 78.0), "PLAY", Color::new(0.80, 0.92, 0.80, 1.0), Color::new(0.88, 0.97, 0.86, 1.0), true, 1331) {
        actions.push(Action::GoStageSelect);
    }
    if button(ui, Rect::new(vw() * 0.5 - 272.0, 518.0, 256.0, 58.0), "UPGRADES", Color::new(0.99, 0.94, 0.80, 1.0), Color::new(1.0, 0.97, 0.86, 1.0), true, 1332) {
        actions.push(Action::GoShop(ShopTab::Units));
    }
    if button(ui, Rect::new(vw() * 0.5 + 16.0, 518.0, 256.0, 58.0), "SETTINGS", Color::new(0.86, 0.93, 0.99, 1.0), Color::new(0.92, 0.97, 1.0, 1.0), true, 1335) {
        actions.push(Action::GoSettings);
    }
    if button(ui, Rect::new(vw() * 0.5 - 150.0, 590.0, 300.0, 56.0), "HOW TO PLAY", PAPER_DIM, PAPER_CARD, true, 1333) {
        actions.push(Action::GoHelp);
    }

    // top corners
    let r = Rect::new(40.0, 26.0, 400.0, 56.0);
    ink_box(r, with_alpha(PAPER_CARD, 0.9), INK, 2.4, 1334);
    coin(vec2(r.x + 32.0, r.y + 28.0), 15.0);
    label(&format!("{}", app.profile.gold), r.x + 54.0, r.y + 37.0, 28.0, INK, Align::Left, false);
    gem(vec2(r.x + 214.0, r.y + 28.0), 15.0);
    label(&format!("{}", app.profile.gems), r.x + 236.0, r.y + 37.0, 28.0, INK, Align::Left, false);

    let best = if app.profile.cleared_max == 0 { "NO STAGE CLEARED YET".to_string() } else { format!("BEST  STAGE {}", app.profile.cleared_max) };
    label(&best, vw() - 44.0, 62.0, 26.0, INK, Align::Right, false);
    label("v1.1.1  |  no ads, no purchases, no pay-to-win", vw() - 44.0, vh() - 26.0, 18.0, INK_SOFT, Align::Right, false);
    label("A fan tribute to Cartoon Wars (2010)", 44.0, vh() - 26.0, 18.0, INK_SOFT, Align::Left, false);
    toast_view(app);
}

// ---------------------------------------------------------------- stage select

pub fn draw_stage_select(app: &App, ui: &Ui, actions: &mut Vec<Action>) {
    paper_page();
    menu_header(ui, app, "STAGE SELECT", actions, Action::GoTitle);

    let s = app.selected_stage;
    let card = Rect::new(64.0 + menu_dx(), 100.0, 648.0, 576.0);
    draw_rectangle(card.x + 6.0, card.y + 7.0, card.w, card.h, with_alpha(INK, 0.18));
    ink_box(card, PAPER_CARD, INK, 3.4, 1341);

    let cleared = app.profile.stage_cleared(s);
    let tempo_now = tempo(s);
    label(&format!("STAGE {}", s), card.x + 30.0, card.y + 74.0, 56.0, INK, Align::Left, false);
    // tempo badge
    let badge = Rect::new(card.right() - 208.0, card.y + 24.0, 178.0, 44.0);
    ink_box(badge, with_alpha(tempo_color(tempo_now), 0.85), INK, 2.4, 1342);
    label_mid(tempo_now.label().to_uppercase().as_str(), badge.center().0, badge.center().1, 22.0, INK);
    wrap_label(tempo_now.blurb(), card.x + 30.0, card.y + 112.0, 21.0, INK_SOFT, 380.0, 26.0);

    // enemy keep preview
    let hp = stages::enemy_tower_hp(s);
    super::battlefield::tower_preview(card.x + 520.0, card.y + 250.0, 0.78, true);
    label(&format!("COLOR KEEP  {:.0} HP", hp), card.x + 520.0, card.y + 282.0, 19.0, INK, Align::Center, true);
    label(&format!("Enemy HP x{:.2}  DMG x{:.2}", stages::enemy_hp_mult(s), stages::enemy_dmg_mult(s)), card.x + 520.0, card.y + 306.0, 18.0, INK_SOFT, Align::Center, false);

    // rewards
    let (gold, gems) = app.profile.preview_rewards(s);
    let ry = card.y + 338.0;
    ink_box(Rect::new(card.x + 24.0, ry, 600.0, 66.0), PAPER_DIM, INK, 2.2, 1343);
    label(if cleared { "REPLAY REWARD" } else { "FIRST CLEAR" }, card.x + 40.0, ry + 26.0, 18.0, INK_SOFT, Align::Left, false);
    coin(vec2(card.x + 190.0, ry + 34.0), 14.0);
    label(&format!("+{}", gold), card.x + 210.0, ry + 42.0, 26.0, INK, Align::Left, false);
    if gems > 0 {
        gem(vec2(card.x + 330.0, ry + 34.0), 14.0);
        label(&format!("+{}", gems), card.x + 350.0, ry + 42.0, 26.0, INK, Align::Left, false);
    } else {
        label("no gems on replays", card.x + 316.0, ry + 40.0, 19.0, INK_FAINT, Align::Left, false);
    }
    if cleared {
        label("CLEARED", card.right() - 40.0, ry + 42.0, 26.0, C_GREEN_DARK, Align::Right, false);
    }

    // enemy roster
    label("WHAT WAITS FOR YOU", card.x + 30.0, card.y + 430.0, 19.0, INK_SOFT, Align::Left, false);
    let roster = stages::enemy_roster(s);
    for (i, id) in roster.iter().enumerate() {
        let cx = card.x + 46.0 + i as f32 * 74.0;
        let cy = card.y + 492.0;
        unit_doodle(*id, 0, true, vec2(cx, cy), 0.82, app.time, i as f32 * 0.4, 0.0, true, flying_at(*id, 1), DoodlePose { in_ui: true, ..Default::default() });
    }

    // stage navigation
    let prev_ok = s > 1;
    if button(ui, Rect::new(card.x + 24.0, card.bottom() - 78.0, 84.0, 58.0), "<", PAPER_DIM, PAPER_CARD, prev_ok, 1345) {
        actions.push(Action::StageStep(-1));
    }
    let next_ok = s < app.profile.best_stage;
    if button(ui, Rect::new(card.right() - 108.0, card.bottom() - 78.0, 84.0, 58.0), ">", PAPER_DIM, PAPER_CARD, next_ok, 1346) {
        actions.push(Action::StageStep(1));
    }
    let can_deploy = app.profile.selected_count() > 0;
    if button(ui, Rect::new(card.x + 130.0, card.bottom() - 78.0, card.w - 260.0, 58.0), &format!("DEPLOY  |  STAGE {}", s), Color::new(0.82, 0.93, 0.80, 1.0), Color::new(0.90, 0.98, 0.87, 1.0), can_deploy, 1347) {
        actions.push(Action::StartStage(s));
    }
    // progress strip: little ticks for cleared stages around s
    let base_y = card.y + 304.0;
    label("PROGRESS", card.x + 30.0, base_y - 10.0, 17.0, INK_SOFT, Align::Left, false);
    let window = 9i64;
    for k in -4..=4i64 {
        let st = s as i64 + k;
        if st < 1 || st > app.profile.best_stage as i64 {
            continue;
        }
        let cx = card.x + 324.0 + k as f32 * 34.0;
        let done = app.profile.stage_cleared(st as u32);
        let cur = st as u32 == s;
        let r = Rect::new(cx - 14.0, base_y - 28.0, 28.0, 26.0);
        draw_rectangle(r.x, r.y, r.w, r.h, if done { C_GREEN } else if cur { C_GOLD } else { PAPER_DIM });
        ink_rect(r, if cur { 2.6 } else { 1.6 }, INK, 1350 + k as u32);
        label_mid(&format!("{}", st), r.center().0, r.center().1, 16.0, if done { PAPER_CARD } else { INK });
    }

    // ---------- loadout panel
    let panel = Rect::new(730.0 + menu_dx(), 100.0, 486.0, 576.0);
    draw_rectangle(panel.x + 6.0, panel.y + 7.0, panel.w, panel.h, with_alpha(INK, 0.18));
    ink_box(panel, PAPER_CARD, INK, 3.4, 1361);
    label(&format!("LOADOUT  {}/{}", app.profile.selected_count(), LOADOUT_SLOTS), panel.x + 24.0, panel.y + 42.0, 30.0, INK, Align::Left, false);
    label("tap to include or exclude", panel.right() - 20.0, panel.y + 42.0, 17.0, INK_SOFT, Align::Right, false);

    for (i, id) in ALL_UNITS.iter().enumerate() {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let r = Rect::new(panel.x + 18.0 + col * 232.0, panel.y + 62.0 + row * 108.0, 220.0, 100.0);
        let unlocked = app.profile.unlocked(*id);
        let selected = app.profile.is_selected(*id);
        let hover = ui.hover(r);
        let fill = if !unlocked {
            PAPER_DIM
        } else if selected {
            if hover { Color::new(0.85, 0.95, 0.83, 1.0) } else { Color::new(0.90, 0.97, 0.88, 1.0) }
        } else if hover {
            Color::new(0.99, 0.96, 0.84, 1.0)
        } else {
            PAPER_CARD
        };
        ink_box(r, fill, if selected { C_GREEN_DARK } else if unlocked { INK } else { INK_FAINT }, if selected { 3.6 } else { 2.2 }, 1370 + i as u32);
        let cell = Rect::new(r.x + 6.0, r.y + 6.0, 84.0, 88.0);
        if unlocked {
            unit_portrait(*id, app.profile.level(*id), false, cell, app.time, false);
            let lvl = app.profile.level(*id);
            let name_sz = if def(*id).base_name.len() > 10 { 16.5 } else { 19.0 };
            label(def(*id).base_name, r.x + 96.0, r.y + 32.0, name_sz, INK, Align::Left, false);
            label(&format!("L{} | {} mana", lvl, def(*id).mana_cost), r.x + 96.0, r.y + 56.0, 16.0, INK_SOFT, Align::Left, false);
            label(display_name(*id, lvl), r.x + 96.0, r.y + 82.0, 16.0, INK_SOFT, Align::Left, false);
            if selected {
                let bc = vec2(r.right() - 15.0, r.y + 15.0);
                draw_circle(bc.x, bc.y, 9.5, C_GREEN);
                ink_circle(bc, 9.5, 1.8, INK, 1380);
                draw_line(bc.x - 4.2, bc.y, bc.x - 1.2, bc.y + 3.4, 2.4, PAPER_CARD);
                draw_line(bc.x - 1.2, bc.y + 3.4, bc.x + 4.4, bc.y - 4.2, 2.4, PAPER_CARD);
            }
        } else {
            label(def(*id).base_name, r.x + 16.0, r.y + 32.0, 19.0, INK_SOFT, Align::Left, false);
            label("LOCKED", r.x + 16.0, r.y + 58.0, 17.0, INK_SOFT, Align::Left, false);
            gem(vec2(r.right() - 62.0, r.y + 76.0), 11.0);
            label(&format!("{}", def(*id).unlock_gems), r.right() - 18.0, r.y + 83.0, 22.0, INK_SOFT, Align::Right, false);
            label("in UPGRADES", r.x + 16.0, r.y + 82.0, 15.0, INK_SOFT, Align::Left, false);
        }
        if ui.click(r) {
            if unlocked {
                actions.push(Action::ToggleLoadout(*id));
            } else {
                actions.push(Action::GoShop(ShopTab::Units));
            }
        }
    }
    label("Loadout: up to 6 cards. Locked units are bought with gems in UPGRADES.", panel.center().0, panel.bottom() - 12.0, 15.0, INK_SOFT, Align::Center, false);
    toast_view(app);
}

fn tempo_color(t: stages::Tempo) -> Color {
    match t {
        stages::Tempo::Balanced => Color::new(0.72, 0.84, 0.95, 1.0),
        stages::Tempo::Swarm => Color::new(0.98, 0.88, 0.55, 1.0),
        stages::Tempo::Siege => Color::new(0.95, 0.72, 0.55, 1.0),
        stages::Tempo::Elite => Color::new(0.90, 0.62, 0.80, 1.0),
    }
}

// ---------------------------------------------------------------- how to play

pub fn draw_help(app: &App, ui: &Ui, actions: &mut Vec<Action>) {
    paper_page();
    menu_header(ui, app, "HOW TO PLAY", actions, Action::GoTitle);
    let items: [(&str, &str); 6] = [
        ("CALL YOUR TROOPS", "Tap a card at the bottom to spend MANA and send a unit down the lane. Every card has its own cooldown. Mana refills by itself."),
        ("HOLD THE LINE", "Units fight the nearest enemy in reach, then hammer the Color Keep. Lose the castle and you lose. Drag the lane or use the arrows to pan the wide field."),
        ("USE THE BOW", "The tower bow fires for free. AUTO aims at the closest enemy; tap the bow panel to switch to MANUAL and drag the slider to lob arrows yourself. Burns and chills show above units."),
        ("BUY THE MANA STATUE", "Mid-battle, spend mana on the Mana Statue (top-left) to raise regen and max mana for that battle. It resets next fight."),
        ("GROW STRONGER", "Gold from kills buys levels: every unit has 10 levels and changes form at L5 and at ASCENSION (L10, costs gems). The Archwizard flies and drops meteors."),
        ("GO ENDLESS", "Clear a stage to unlock the next one and earn gems on first clear. The Color Tribe gets stronger every stage - and goes ENRAGED after 150 seconds, so stalled battles end badly."),
    ];
    let mut y = 112.0;
    for (i, (head, body)) in items.iter().enumerate() {
        let r = Rect::new(64.0 + menu_dx(), y, W - 128.0, 86.0);
        ink_box(r, PAPER_CARD, with_alpha(INK, 0.85), 2.2, 1400 + i as u32);
        let c = vec2(r.x + 44.0, r.y + 44.0);
        draw_circle(c.x, c.y, 24.0, with_alpha(C_GOLD, 0.55));
        ink_circle(c, 24.0, 2.0, INK, 1410 + i as u32);
        label_mid(&format!("{}", i + 1), c.x, c.y, 26.0, INK);
        label(head, r.x + 86.0, r.y + 32.0, 25.0, INK, Align::Left, false);
        wrap_label(body, r.x + 86.0, r.y + 58.0, 19.0, INK_SOFT, r.w - 108.0, 22.0);
        y += 94.0;
    }
    if KEY_HINTS {
        label("KEYS   1-6 deploy   A bow mode   Left/Right aim or pan   U mana statue   F speed   P pause", vw() * 0.5, vh() - 22.0, 18.0, INK_SOFT, Align::Center, false);
    } else {
        label("No ads. No purchases. No energy. Gems come only from clearing new stages.", vw() * 0.5, vh() - 22.0, 20.0, INK_SOFT, Align::Center, false);
    }
    toast_view(app);
}

// ---------------------------------------------------------------- settings

/// Settings screen: sound effects, music and screen shake toggles.
pub fn draw_settings(app: &App, ui: &Ui, actions: &mut Vec<Action>) {
    paper_page();
    menu_header(ui, app, "SETTINGS", actions, Action::GoTitle);

    let s = &app.profile.settings;
    let rows: [(SettingId, &str, &str, bool); 3] = [
        (SettingId::Sound, "SOUND EFFECTS", "Deploys, arrows, cannon blasts, loot, statue upgrades, victory and defeat stings.", s.sound),
        (SettingId::Music, "MUSIC", "The looping doodle-march soundtrack. Plays on the menus and in battle.", s.music),
        (SettingId::ScreenShake, "SCREEN SHAKE", "Camera kick when a castle is hit, a shell lands or the Color Tribe goes enraged.", s.screen_shake),
    ];
    let mut y = 126.0;
    for (i, (id, title, desc, on)) in rows.iter().enumerate() {
        let r = Rect::new(96.0 + menu_dx(), y, W - 192.0, 108.0);
        let hover = ui.hover(r);
        draw_rectangle(r.x + 4.0, r.y + 5.0, r.w, r.h, with_alpha(INK, 0.16));
        ink_box(r, if hover { Color::new(0.995, 0.978, 0.92, 1.0) } else { PAPER_CARD }, INK, 2.8, 1700 + i as u32);
        label(title, r.x + 34.0, r.y + 46.0, 32.0, INK, Align::Left, false);
        wrap_label(desc, r.x + 34.0, r.y + 78.0, 19.0, INK_SOFT, r.w - 360.0, 22.0);
        let sw = Rect::new(r.right() - 236.0, r.y + 28.0, 190.0, 52.0);
        toggle_switch(ui, sw, *on, 1710 + i as u32);
        label(if *on { "ON" } else { "OFF" }, sw.x - 20.0, sw.center().1 + 9.0, 26.0, if *on { C_GREEN_DARK } else { INK_SOFT }, Align::Right, false);
        if ui.click(r) {
            actions.push(Action::ToggleSetting(*id));
        }
        y += 124.0;
    }

    label("Settings are saved automatically. All audio is synthesised on the device:", vw() * 0.5, y + 28.0, 21.0, INK_SOFT, Align::Center, false);
    label("no downloads, no ads, no purchases.", vw() * 0.5, y + 56.0, 21.0, INK_SOFT, Align::Center, false);
    if button(ui, Rect::new(vw() * 0.5 - 150.0, y + 84.0, 300.0, 60.0), "DONE", Color::new(0.80, 0.92, 0.80, 1.0), Color::new(0.88, 0.97, 0.86, 1.0), true, 1720) {
        actions.push(Action::GoTitle);
    }
    toast_view(app);
}

/// Confirmation dialog shown when pressing Back / Escape on the Title screen.
pub fn draw_exit_confirm(ui: &Ui, actions: &mut Vec<Action>) {
    draw_rectangle(0.0, 0.0, vw(), vh(), with_alpha(INK, 0.48));
    let panel = Rect::new((vw() - 480.0) * 0.5, (vh() - 250.0) * 0.5, 480.0, 250.0);
    draw_rectangle(panel.x + 6.0, panel.y + 8.0, panel.w, panel.h, with_alpha(INK, 0.35));
    ink_box(panel, PAPER_CARD, INK, 3.6, 1801);
    label("QUIT GAME?", panel.center().0, panel.y + 68.0, 40.0, INK, Align::Center, false);
    label("Progress is saved automatically.", panel.center().0, panel.y + 106.0, 20.0, INK_SOFT, Align::Center, false);
    let by = panel.bottom() - 88.0;
    if button(ui, Rect::new(panel.x + 42.0, by, 186.0, 58.0), "CANCEL", PAPER_DIM, PAPER_CARD, true, 1802) {
        actions.push(Action::CancelExit);
    }
    if button(ui, Rect::new(panel.right() - 228.0, by, 186.0, 58.0), "QUIT", Color::new(0.95, 0.72, 0.70, 1.0), Color::new(0.99, 0.82, 0.80, 1.0), true, 1803) {
        actions.push(Action::ConfirmExit);
    }
}

fn toggle_switch(ui: &Ui, r: Rect, on: bool, seed: u32) {
    let hover = ui.hover(r);
    let track = if on { Color::new(0.60, 0.85, 0.62, 1.0) } else { PAPER_DIM };
    let fill = if hover { tint(track, 0.25) } else { track };
    draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, with_alpha(INK, 0.2));
    ink_box(r, fill, INK, 2.8, seed);
    let kx = if on { r.right() - r.h * 0.5 - 2.0 } else { r.x + r.h * 0.5 + 2.0 };
    let c = vec2(kx, r.center().1);
    draw_circle(c.x, c.y, r.h * 0.5 - 6.0, PAPER_CARD);
    ink_circle(c, r.h * 0.5 - 6.0, 2.4, INK, seed + 1);
    if on {
        draw_circle(c.x, c.y, 4.5, C_GREEN_DARK);
    }
}
