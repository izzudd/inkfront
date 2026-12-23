//! Battle HUD: mana bar, castle HP bars, unit cards, bow panel, statue, speed/pause,
//! and the pause / result overlays.

use macroquad::prelude::*;

use crate::data::units::{def, display_name, tier_index, UnitId};
use crate::sim::Team;

use super::icons::{class_icon, unit_portrait};
use super::sketch::*;
use super::theme::*;
use crate::app::battle::{BattleResultView, BattleSession};
use crate::app::ui::{Rect, Ui};
use crate::app::{Action, ShopTab};

pub fn draw_hud(sess: &BattleSession, ui: &Ui, actions: &mut Vec<Action>) {
    let b = &sess.battle;
    let t = b.time;

    // ---------- top bars
    draw_hp_bar(player_hp_rect(), b.tower_hp(Team::Player), b.tower_max_hp(Team::Player), "YOUR CASTLE", false);
    draw_hp_bar(enemy_hp_rect(), b.tower_hp(Team::Enemy), b.tower_max_hp(Team::Enemy), &format!("COLOR KEEP | STAGE {}", sess.stage), true);
    draw_mana_bar(sess);

    // ---------- statue / speed / pause
    draw_statue_button(sess, ui, actions);
    speed_button(sess, ui, actions);
    pause_button(ui, actions);

    // ---------- cards
    let loadout = &b.cfg.loadout;
    for (i, id) in loadout.iter().take(6).enumerate() {
        let r = card_rect(i);
        let (affordable, frac) = b.card_state(*id);
        let hover = ui.hover(r);
        let pressed = hover && ui.down && affordable;
        let rr = if pressed { r.inset(2.0) } else { r };
        let fill = if affordable {
            if hover { Color::new(0.99, 0.96, 0.86, 1.0) } else { PAPER_CARD }
        } else {
            PAPER_DIM
        };
        draw_rectangle(rr.x + 3.0, rr.y + 4.0, rr.w, rr.h, with_alpha(INK, 0.20));
        ink_box(rr, fill, if affordable { INK } else { INK_FAINT }, if affordable { 3.0 } else { 2.2 }, 900 + i as u32);
        // portrait
        let lvl = b.cfg.levels[id.index()].max(1);
        let cell = Rect::new(rr.x + 10.0, rr.y + 6.0, rr.w - 20.0, 64.0);
        unit_portrait(*id, lvl, false, cell, t, !affordable && frac <= 0.0);
        // name
        let name = display_name(*id, lvl);
        label(name, rr.center().0, rr.y + 86.0, 18.0, if affordable { INK } else { INK_SOFT }, Align::Center, false);
        // cost
        crate::render::sketch::coin(vec2(rr.x + 18.0, rr.y + 18.0), 9.0);
        label(&format!("{}", def(*id).mana_cost), rr.x + 30.0, rr.y + 26.0, 21.0, if affordable { INK } else { C_RED_DARK }, Align::Left, true);
        // tier pips
        let ti = tier_index(lvl) as usize;
        for k in 0..3 {
            let c = vec2(rr.right() - 14.0 - (2 - k) as f32 * 11.0, rr.y + 15.0);
            if k <= ti {
                draw_circle(c.x, c.y, 4.2, if k == 2 { C_GOLD } else { INK });
            } else {
                ink_circle(c, 4.2, 1.4, INK_FAINT, 950 + k as u32);
            }
        }
        // cooldown shade
        if frac > 0.0 {
            draw_rectangle(rr.x + 1.5, rr.y + 1.5, rr.w - 3.0, (rr.h - 3.0) * frac, with_alpha(INK, 0.38));
            let secs = b.cooldowns[id.index()];
            label(&format!("{:.1}", secs.max(0.0)), rr.center().0, rr.y + 62.0, 22.0, PAPER_CARD, Align::Center, false);
        }
        if KEY_HINTS {
            // Web only: hotkey tab on the card ("1".."6").
            key_tab(rr, &format!("{}", i + 1), 970 + i as u32);
        }
        if affordable && ui.click(r) {
            actions.push(Action::Spawn(*id));
        }
    }

    // ---------- bow panel
    draw_bow_panel(sess, ui, actions, t);

    // ---------- Cartoon-Wars minimap / camera scroll bar
    draw_minimap(sess, ui, actions);

    // ---------- frenzy countdown warning
    let enemy_left = (crate::data::stages::FRENZY_START - t).max(0.0);
    if b.frenzy > 1.0 {
        let s = format!("ENRAGED  x{:.2}", b.frenzy);
        label(&s, vw() * 0.5, 134.0, 24.0, C_RED_DARK, Align::Center, true);
    } else if enemy_left < 20.0 && b.outcome().is_none() {
        let s = format!("Color Tribe frenzy in {:.0}s", enemy_left);
        label(&s, vw() * 0.5, 134.0, 20.0, C_RED_DARK, Align::Center, true);
    }
}

fn draw_minimap(sess: &BattleSession, ui: &Ui, actions: &mut Vec<Action>) {
    let b = &sess.battle;
    let world_w = crate::sim::WORLD_W;
    let view_w = crate::sim::view_w();
    let r = Rect::new((vw() - 420.0) * 0.5, 78.0, 420.0, 28.0);
    // Paper backing
    ink_box(r, with_alpha(PAPER_CARD, 0.90), INK, 2.2, 60);
    // Ground line inside minimap
    draw_line(r.x + 6.0, r.bottom() - 7.0, r.right() - 6.0, r.bottom() - 7.0, 1.4, with_alpha(INK_SOFT, 0.6));
    // Tower markers
    let px = r.x + (crate::sim::PLAYER_TOWER_X / world_w) * r.w;
    let ex = r.x + (crate::sim::ENEMY_TOWER_X / world_w) * r.w;
    draw_rectangle(px - 3.0, r.y + 6.0, 6.0, 15.0, C_GREEN);
    draw_rectangle(ex - 3.0, r.y + 6.0, 6.0, 15.0, C_RED);
    // Unit dots
    for u in b.units.iter() {
        if u.dead {
            continue;
        }
        let ux = r.x + (u.x / world_w).clamp(0.0, 1.0) * r.w;
        let uy = if u.flying { r.y + 9.0 } else { r.bottom() - 9.0 };
        let col = if u.team == Team::Player { INK } else { C_RED };
        draw_circle(ux, uy, 2.2, col);
    }
    // Current camera viewport box
    let vw_box = (view_w / world_w) * r.w;
    let vx = r.x + (sess.cam_x / world_w) * r.w;
    draw_rectangle(vx, r.y + 1.0, vw_box, r.h - 2.0, Color::new(0.2, 0.45, 0.85, 0.14));
    draw_rectangle_lines(vx, r.y + 1.0, vw_box, r.h - 2.0, 2.2, C_BLUE);

    // Click or drag minimap to pan camera
    if ui.hover(r) && ui.down {
        let frac = ((ui.mx - r.x) / r.w).clamp(0.0, 1.0);
        actions.push(Action::ScrollTo(frac * world_w - view_w * 0.5));
    }

    // Left / right edge scroll arrows when scrollable. Tap = one screenful; hold = glide.
    let max_cam = (world_w - view_w).max(0.0);
    let step = view_w * 0.45;
    if sess.cam_x > 4.0 {
        let lr = Rect::new(14.0, 320.0, 36.0, 56.0);
        ink_box(lr, with_alpha(PAPER_CARD, if ui.hover(lr) { 0.92 } else { 0.55 }), INK, 2.0, 61);
        label_mid("<", lr.center().0, lr.center().1, 26.0, INK);
        if ui.click(lr) {
            actions.push(Action::ScrollTo(sess.cam_x - step));
        }
    }
    if sess.cam_x < max_cam - 4.0 {
        let rr = Rect::new(vw() - 50.0, 320.0, 36.0, 56.0);
        ink_box(rr, with_alpha(PAPER_CARD, if ui.hover(rr) { 0.92 } else { 0.55 }), INK, 2.0, 62);
        label_mid(">", rr.center().0, rr.center().1, 26.0, INK);
        if ui.click(rr) {
            actions.push(Action::ScrollTo(sess.cam_x + step));
        }
    }
    // First seconds: tell the player the lane can be swiped.
    if max_cam > 4.0 && b.time < 14.0 && sess.result.is_none() {
        let a = ((14.0 - b.time) / 3.0).clamp(0.0, 1.0);
        label("swipe the lane or tap the arrows to look around", vw() * 0.5, r.bottom() + 18.0, 17.0, with_alpha(INK_SOFT, a * 0.9), Align::Center, false);
    }
}

fn draw_hp_bar(r: Rect, hp: f32, max: f32, title: &str, enemy: bool) {
    let frac = (hp / max).clamp(0.0, 1.0);
    let col = if enemy {
        if frac > 0.5 { Color::new(0.80, 0.32, 0.30, 1.0) } else { C_RED_DARK }
    } else if frac > 0.5 {
        C_GREEN
    } else if frac > 0.25 {
        Color::new(0.85, 0.60, 0.15, 1.0)
    } else {
        C_RED
    };
    draw_rectangle(r.x, r.y, r.w, r.h, with_alpha(PAPER_CARD, 0.92));
    if enemy {
        draw_rectangle(r.x + r.w * (1.0 - frac), r.y, r.w * frac, r.h, col);
    } else {
        draw_rectangle(r.x, r.y, r.w * frac, r.h, col);
    }
    ink_rect(r, 2.8, INK, if enemy { 41 } else { 42 });
    label(title, r.x + 12.0, r.y + 23.0, 19.0, INK, Align::Left, true);
    label(&format!("{:.0}/{:.0}", hp.max(0.0), max), r.right() - 10.0, r.y + 23.0, 19.0, INK, Align::Right, true);
}

fn draw_mana_bar(sess: &BattleSession) {
    let b = &sess.battle;
    let r = mana_bar_rect();
    let cap = b.mana_cap();
    let frac = (b.mana / cap).clamp(0.0, 1.0);
    draw_rectangle(r.x, r.y, r.w, r.h, with_alpha(PAPER_CARD, 0.92));
    draw_rectangle(r.x, r.y, r.w * frac, r.h, Color::new(0.35, 0.55, 0.88, 1.0));
    // quarter ticks
    for k in 1..4 {
        let x = r.x + r.w * k as f32 / 4.0;
        draw_line(x, r.y + 3.0, x, r.bottom() - 3.0, 1.4, with_alpha(INK, 0.25));
    }
    ink_rect(r, 2.8, INK, 43);
    label(&format!("MANA  {:.0} / {:.0}", b.mana.floor(), cap.floor()), r.center().0, r.y + 24.0, 20.0, INK, Align::Center, true);
    // regen readout + statue bonus
    let mut s = format!("{:.1}/s", b.mana_regen());
    if b.statue_level > 0 {
        s.push_str(&format!("  |  statue +{:.0}%", (crate::data::upgrades::statue_regen_mult(b.statue_level) - 1.0) * 100.0));
    }
    label(&s, r.center().0, r.bottom() + 16.0, 18.0, INK_SOFT, Align::Center, true);
}

fn draw_statue_button(sess: &BattleSession, ui: &Ui, actions: &mut Vec<Action>) {
    let b = &sess.battle;
    let r = statue_rect();
    let cost = b.next_statue_cost();
    let maxed = cost.is_none();
    let affordable = cost.map_or(false, |c| b.mana >= c as f32);
    let hover = ui.hover(r);
    let fill = if maxed {
        PAPER_DIM
    } else if affordable {
        if hover { Color::new(0.85, 0.93, 0.99, 1.0) } else { Color::new(0.90, 0.95, 1.0, 1.0) }
    } else {
        PAPER_DIM
    };
    ink_box(r, fill, if affordable { INK } else { INK_FAINT }, 2.8, 77);
    label("MANA STATUE", r.x + 12.0, r.y + 22.0, 18.0, if maxed || affordable { INK } else { INK_SOFT }, Align::Left, false);
    // pips
    for k in 0..5u8 {
        let c = vec2(r.x + 18.0 + k as f32 * 15.0, r.y + 38.0);
        if k < b.statue_level {
            draw_circle(c.x, c.y, 4.6, C_BLUE);
            ink_circle(c, 4.6, 1.2, INK, 78 + k as u32);
        } else {
            ink_circle(c, 4.6, 1.4, INK_FAINT, 78 + k as u32);
        }
    }
    let txt = match cost {
        Some(c) => format!("{}", c),
        None => "MAX".to_string(),
    };
    if affordable {
        coin(vec2(r.right() - 46.0, r.y + 34.0), 9.0);
        label(&txt, r.right() - 33.0, r.y + 41.0, 22.0, INK, Align::Left, false);
    } else {
        label(&txt, r.right() - 12.0, r.y + 41.0, 22.0, if maxed { INK_SOFT } else { INK_FAINT }, Align::Right, false);
    }
    if KEY_HINTS {
        key_tab(r, "U", 79);
    }
    if affordable && ui.click(r) {
        actions.push(Action::Statue);
    }
}

/// Small paper tab on the top-right corner of a control showing its keyboard shortcut
/// (web build only).
fn key_tab(r: Rect, text: &str, seed: u32) {
    let tab = Rect::new(r.right() - 30.0, r.y - 12.0, 26.0, 19.0);
    ink_box(tab, Color::new(0.99, 0.96, 0.86, 1.0), INK, 1.8, seed);
    label_mid(text, tab.center().0, tab.center().1, 15.0, INK);
}

fn speed_button(sess: &BattleSession, ui: &Ui, actions: &mut Vec<Action>) {
    let r = speed_rect();
    let hover = ui.hover(r);
    ink_box(r, if hover { Color::new(0.99, 0.95, 0.82, 1.0) } else { PAPER_CARD }, INK, 2.6, 60);
    label_mid(if sess.speed_x2 { "2x" } else { "1x" }, r.center().0, r.center().1, 26.0, INK);
    if KEY_HINTS {
        key_tab(r, "F", 59);
    }
    if ui.click(r) {
        actions.push(Action::ToggleSpeed);
    }
}

fn pause_button(ui: &Ui, actions: &mut Vec<Action>) {
    let r = pause_rect();
    let hover = ui.hover(r);
    ink_box(r, if hover { Color::new(0.99, 0.95, 0.82, 1.0) } else { PAPER_CARD }, INK, 2.6, 61);
    let c = vec2(r.center().0, r.center().1);
    draw_rectangle(c.x - 9.0, c.y - 11.0, 6.0, 22.0, INK);
    draw_rectangle(c.x + 3.0, c.y - 11.0, 6.0, 22.0, INK);
    if KEY_HINTS {
        key_tab(r, "P", 61);
    }
    if ui.click(r) {
        actions.push(Action::TogglePause);
    }
}

fn draw_bow_panel(sess: &BattleSession, ui: &Ui, actions: &mut Vec<Action>, t: f32) {
    let b = &sess.battle;
    // toggle
    let tr = bow_toggle_rect();
    let hover = ui.hover(tr);
    let manual = b.bow.manual;
    ink_box(
        tr,
        if manual { Color::new(0.99, 0.90, 0.80, 1.0) } else if hover { Color::new(0.86, 0.94, 0.98, 1.0) } else { Color::new(0.90, 0.95, 0.98, 1.0) },
        INK,
        2.8,
        62,
    );
    // bow glyph
    let c = vec2(tr.center().0, tr.y + 40.0);
    ink_stroke(c + vec2(-12.0, -14.0), c + vec2(8.0, 0.0), 3.4, C_GOLD_DARK, 63);
    ink_stroke(c + vec2(8.0, 0.0), c + vec2(-12.0, 14.0), 3.4, C_GOLD_DARK, 64);
    draw_line(c.x - 12.0, c.y - 14.0, c.x - 12.0, c.y + 14.0, 1.2, with_alpha(INK, 0.6));
    draw_line(c.x - 8.0, c.y, c.x + 14.0, c.y, 2.4, INK);
    poly_fill(&[c + vec2(20.0, 0.0), c + vec2(11.0, -4.0), c + vec2(11.0, 4.0)], INK);
    label(if manual { "MANUAL" } else { "AUTO" }, tr.center().0, tr.bottom() - 16.0, 22.0, INK, Align::Center, false);
    if KEY_HINTS {
        key_tab(tr, "A", 67);
    }
    if ui.click(tr) {
        actions.push(Action::ToggleBowMode);
    }

    // slider
    let sr = bow_slider_rect();
    ink_box(sr, if manual { PAPER_CARD } else { PAPER_DIM }, if manual { INK } else { INK_FAINT }, 2.4, 65);
    let track = bow_slider_track();
    draw_rectangle(track.x, track.y + 3.0, track.w, 8.0, with_alpha(INK, 0.25));
    for k in 0..5 {
        let x = track.x + track.w * k as f32 / 4.0;
        draw_line(x, track.y - 2.0, x, track.y + 16.0, 1.4, with_alpha(INK, 0.45));
    }
    let angle = if manual { b.bow.angle_deg } else { b.bow.resolved_angle };
    let kx = track.x + track.w * angle_to_slider(angle);
    draw_circle(kx, track.y + 7.0, 10.0, if manual { C_GOLD } else { INK_FAINT });
    ink_circle(vec2(kx, track.y + 7.0), 10.0, 2.2, INK, 66);
    if manual {
        label(&format!("AIM  {:.0} deg", angle), sr.center().0, sr.y + 32.0, 22.0, INK, Align::Center, false);
    } else {
        label("AUTO-AIM", sr.center().0, sr.y + 32.0, 22.0, INK_SOFT, Align::Center, false);
    }
    let aim_hint = if manual {
        if KEY_HINTS { "drag or Left/Right" } else { "drag to aim" }
    } else if KEY_HINTS {
        "press A to switch"
    } else {
        "tap AUTO to aim yourself"
    };
    label(aim_hint, sr.center().0, sr.bottom() - 14.0, if KEY_HINTS { 14.0 } else { 15.0 }, INK_SOFT, Align::Center, false);
    if manual && sess.dragging_slider {
        let tt = ((ui.mx - track.x) / track.w).clamp(0.0, 1.0);
        let a = slider_to_angle(tt);
        actions.push(Action::AimAngle(a));
    }
    let _ = t;
}

// ---------------------------------------------------------------- overlays

pub fn draw_pause_menu(sess: &BattleSession, ui: &Ui, actions: &mut Vec<Action>) {
    draw_rectangle(0.0, 0.0, vw(), vh(), with_alpha(INK, 0.45));
    let panel = Rect::new((vw() - 500.0) * 0.5, (vh() - 400.0) * 0.5, 500.0, 400.0);
    draw_rectangle(panel.x + 6.0, panel.y + 8.0, panel.w, panel.h, with_alpha(INK, 0.35));
    ink_box(panel, PAPER_CARD, INK, 3.6, 1101);
    label("PAUSED", panel.center().0, panel.y + 68.0, 42.0, INK, Align::Center, false);
    label(&format!("Stage {} | {:.0}s", sess.stage, sess.battle.time), panel.center().0, panel.y + 104.0, 22.0, INK_SOFT, Align::Center, false);
    if button(ui, Rect::new(panel.x + 70.0, panel.y + 140.0, 360.0, 62.0), "RESUME", Color::new(0.80, 0.92, 0.82, 1.0), Color::new(0.88, 0.97, 0.88, 1.0), true, 1102) {
        actions.push(Action::Resume);
    }
    if button(ui, Rect::new(panel.x + 70.0, panel.y + 216.0, 360.0, 62.0), "RETREAT (DEFEAT)", Color::new(0.98, 0.88, 0.80, 1.0), Color::new(1.0, 0.93, 0.86, 1.0), true, 1103) {
        actions.push(Action::Retreat);
    }
    if button(ui, Rect::new(panel.x + 70.0, panel.y + 292.0, 360.0, 62.0), "STAGE SELECT", PAPER_DIM, PAPER_CARD, true, 1104) {
        actions.push(Action::GoStageSelect);
    }
    label("Retreating counts as a defeat but keeps the gold you looted.", panel.center().0, panel.bottom() - 22.0, 17.0, INK_SOFT, Align::Center, false);
}

pub fn draw_result(res: &BattleResultView, ui: &Ui, actions: &mut Vec<Action>, t: f32) {
    let fade = (t * 3.0).clamp(0.0, 1.0);
    draw_rectangle(0.0, 0.0, vw(), vh(), with_alpha(INK, 0.5 * fade));
    let panel = Rect::new((vw() - 600.0) * 0.5, (vh() - 536.0) * 0.5, 600.0, 536.0);
    draw_rectangle(panel.x + 7.0, panel.y + 9.0, panel.w, panel.h, with_alpha(INK, 0.35));
    ink_box(panel, PAPER_CARD, INK, 3.8, 1201 + res.stage);
    // stamp
    let stamp = if res.won { "VICTORY" } else { "DEFEAT" };
    let stamp_col = if res.won { C_GREEN_DARK } else { C_RED_DARK };
    let stamp_r = Rect::new(panel.x + 90.0, panel.y + 34.0, panel.w - 180.0, 96.0);
    ink_rect(stamp_r, 5.0, with_alpha(stamp_col, 0.85), 1210);
    ink_rect(stamp_r.inset(6.0), 2.0, with_alpha(stamp_col, 0.55), 1211);
    label_mid(stamp, stamp_r.center().0, stamp_r.center().1, 60.0, stamp_col);

    label(&format!("STAGE {}", res.stage), panel.center().0, panel.y + 162.0, 26.0, INK_SOFT, Align::Center, false);
    // rewards
    let gy = panel.y + 214.0;
    let gold_s = format!("+{}", res.rewards.gold);
    let gems_s = format!("+{}", res.rewards.gems);
    let gold_w = text_w(&gold_s, 40.0) + 34.0;
    let gems_w = if res.rewards.gems > 0 { text_w(&gems_s, 40.0) + 34.0 } else { 0.0 };
    let gap = if res.rewards.gems > 0 { 28.0 } else { 0.0 };
    let total = gold_w + gap + gems_w;
    let mut rx = panel.center().0 - total * 0.5;
    coin(vec2(rx + 16.0, gy), 19.0);
    label(&gold_s, rx + 38.0, gy + 10.0, 40.0, INK, Align::Left, false);
    rx += gold_w + gap;
    if res.rewards.gems > 0 {
        gem(vec2(rx + 16.0, gy), 19.0);
        label(&gems_s, rx + 38.0, gy + 10.0, 40.0, INK, Align::Left, false);
    }
    let bow_pct = if res.stats.bow_damage + res.stats.unit_damage > 0.0 {
        res.stats.bow_damage / (res.stats.bow_damage + res.stats.unit_damage) * 100.0
    } else {
        0.0
    };
    let lines = [
        format!("Time  {:.0}s    Kills  {}", res.seconds, res.kills),
        format!("Bow dealt {:.0}% of your damage", bow_pct),
        if res.first_clear { "First clear bonus paid  |  next stage unlocked".to_string() } else if res.won { "Replay: half clear bonus, no gems".to_string() } else { "Retry is free - buy upgrades with the gold you looted".to_string() },
    ];
    for (i, l) in lines.iter().enumerate() {
        label(l, panel.center().0, panel.y + 268.0 + i as f32 * 28.0, 20.0, if i == 2 { INK_SOFT } else { INK }, Align::Center, false);
    }

    // buttons
    let by = panel.y + 356.0;
    if res.won {
        if button(ui, Rect::new(panel.x + 40.0, by, 250.0, 62.0), &format!("NEXT  STAGE {}", res.next_stage), Color::new(0.80, 0.92, 0.82, 1.0), Color::new(0.88, 0.97, 0.88, 1.0), true, 1220) {
            actions.push(Action::NextStage);
        }
        if button(ui, Rect::new(panel.x + 310.0, by, 250.0, 62.0), "REPLAY", PAPER_DIM, PAPER_CARD, true, 1221) {
            actions.push(Action::Retry);
        }
    } else {
        if button(ui, Rect::new(panel.x + 40.0, by, 250.0, 62.0), "RETRY", Color::new(0.80, 0.92, 0.82, 1.0), Color::new(0.88, 0.97, 0.88, 1.0), true, 1222) {
            actions.push(Action::Retry);
        }
        if button(ui, Rect::new(panel.x + 310.0, by, 250.0, 62.0), "STAGE SELECT", PAPER_DIM, PAPER_CARD, true, 1223) {
            actions.push(Action::GoStageSelect);
        }
    }
    if button(ui, Rect::new(panel.x + 40.0, by + 78.0, 250.0, 62.0), "UPGRADES", Color::new(0.99, 0.95, 0.82, 1.0), Color::new(1.0, 0.97, 0.88, 1.0), true, 1224) {
        actions.push(Action::GoShop(ShopTab::Units));
    }
    if button(ui, Rect::new(panel.x + 310.0, by + 78.0, 250.0, 62.0), "STAGE SELECT", PAPER_DIM, PAPER_CARD, true, 1225) {
        actions.push(Action::GoStageSelect);
    }
}
