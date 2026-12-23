//! Upgrades screen: unit unlock/level/ascension rows and the eight fortress lines.

use macroquad::prelude::*;

use crate::data::units::{def, display_name, tier_index, ALL_UNITS, MAX_LEVEL};
use crate::data::upgrades::{meta_value_text, MetaId, ALL_META, META_MAX_LEVEL};
use crate::data::profile::UnitUpgrade;

use super::icons::unit_portrait;
use super::screens::{currency_bar, toast_view};
use super::sketch::*;
use super::theme::*;
use crate::app::ui::{Rect, Ui};
use crate::app::{Action, App, ShopTab};

pub fn draw_shop(app: &App, ui: &Ui, actions: &mut Vec<Action>) {
    paper_page();
    label("UPGRADES", 64.0 + menu_dx(), 66.0, 46.0, INK, Align::Left, false);
    ink_stroke(vec2(62.0, 78.0), vec2(62.0 + text_w("UPGRADES", 46.0) + 12.0, 78.0), 3.4, INK, 1501);
    currency_bar(ui, app, 700.0, 44.0);
    if button(ui, Rect::new(1096.0 + menu_dx(), 22.0, 152.0, 50.0), "< BACK", PAPER_DIM, PAPER_CARD, true, 1502) {
        actions.push(Action::GoTitle);
    }

    // tabs
    let tabs = [(ShopTab::Units, "UNITS"), (ShopTab::Fortress, "FORTRESS")];
    for (i, (tab, name)) in tabs.iter().enumerate() {
        let r = Rect::new(64.0 + menu_dx() + i as f32 * 212.0, 92.0, 200.0, 50.0);
        let active = app.shop_tab == *tab;
        let hover = ui.hover(r);
        ink_box(
            r,
            if active { Color::new(0.99, 0.94, 0.78, 1.0) } else if hover { PAPER_CARD } else { PAPER_DIM },
            if active { INK } else { INK_SOFT },
            if active { 3.2 } else { 2.2 },
            1510 + i as u32,
        );
        label_mid(name, r.center().0, r.center().1, 24.0, if active { INK } else { INK_SOFT });
        if ui.click(r) {
            actions.push(Action::ShopTab(*tab));
        }
    }

    match app.shop_tab {
        ShopTab::Units => draw_units_tab(app, ui, actions),
        ShopTab::Fortress => draw_fortress_tab(app, ui, actions),
    }
    toast_view(app);
}

/// Cost button that draws a coin or gem icon before its label.
fn cost_button(ui: &Ui, r: Rect, label_s: &str, cost: Option<(u32, bool)>, enabled: bool, seed: u32) -> bool {
    let hover = enabled && ui.hover(r);
    let press = hover && ui.down;
    let rr = if press { r.inset(2.0) } else { r };
    let fill = if !enabled {
        PAPER_DIM
    } else if hover {
        Color::new(0.86, 0.96, 0.84, 1.0)
    } else {
        Color::new(0.91, 0.97, 0.88, 1.0)
    };
    if enabled {
        draw_rectangle(rr.x + 3.0, rr.y + 4.0, rr.w, rr.h, with_alpha(INK, 0.2));
    }
    ink_box(rr, fill, if enabled { INK } else { INK_FAINT }, 2.4, seed);
    let txt_col = if enabled { INK } else { INK_FAINT };
    let tw = text_w(label_s, 21.0);
    let icon_w = if cost.is_some() { 26.0 } else { 0.0 };
    let total = tw + icon_w;
    let start_x = rr.center().0 - total * 0.5;
    label(label_s, start_x, rr.center().1 + 8.0, 21.0, txt_col, Align::Left, false);
    if let Some((_, is_gem)) = cost {
        let c = vec2(start_x + tw + 16.0, rr.center().1);
        if is_gem {
            gem(c, 10.0);
        } else {
            coin(c, 10.0);
        }
    }
    enabled && ui.click(r)
}

fn pips(x: f32, y: f32, count: u8, filled: u8, per_row: u8, spacing: f32, r: f32, col: Color, breaks: bool) {
    for k in 0..count {
        let row = k / per_row;
        let col_i = k % per_row;
        let c = vec2(x + col_i as f32 * spacing, y + row as f32 * (spacing * 0.8));
        let big = breaks && ((k + 1) % 5 == 0);
        let rr = if big { r * 1.18 } else { r };
        if k < filled {
            draw_circle(c.x, c.y, rr, col);
            ink_circle(c, rr, 1.0, INK, 1600 + k as u32);
        } else {
            ink_circle(c, rr, 1.3, INK_FAINT, 1600 + k as u32);
        }
    }
}

fn draw_units_tab(app: &App, ui: &Ui, actions: &mut Vec<Action>) {
    let p = &app.profile;
    for (i, id) in ALL_UNITS.iter().enumerate() {
        let y = 150.0 + i as f32 * 65.0;
        let r = Rect::new(56.0 + menu_dx(), y, 1168.0, 60.0);
        let unlocked = p.unlocked(*id);
        let hover = ui.hover(Rect::new(r.x, r.y, 900.0, r.h));
        ink_box(r, if hover && unlocked { Color::new(0.995, 0.975, 0.915, 1.0) } else { PAPER_CARD }, if unlocked { with_alpha(INK, 0.9) } else { INK_FAINT }, 2.2, 1520 + i as u32);
        // portrait
        let cell = Rect::new(r.x + 4.0, r.y + 2.0, 62.0, 56.0);
        if unlocked {
            unit_portrait(*id, p.level(*id), false, cell, app.time, false);
        } else {
            lock_icon(vec2(cell.center().0, cell.center().1), 20.0, INK_FAINT);
        }
        // names
        if unlocked {
            label(p.unit_title(*id), r.x + 82.0, r.y + 27.0, 24.0, INK, Align::Left, false);
            label(&format!("{}  |  {}", def(*id).base_name, def(*id).blurb), r.x + 82.0, r.y + 50.0, 17.0, INK_SOFT, Align::Left, false);
        } else {
            label(def(*id).base_name, r.x + 82.0, r.y + 27.0, 24.0, INK_SOFT, Align::Left, false);
            label(&format!("LOCKED  |  {}", def(*id).blurb), r.x + 82.0, r.y + 50.0, 17.0, INK_SOFT, Align::Left, false);
        }
        // level pips
        let lvl = p.level(*id);
        pips(r.x + 664.0, r.y + 20.0, MAX_LEVEL, lvl, 5, 15.0, 4.6, if unlocked { INK } else { INK_FAINT }, true);
        // next tier hint
        let hint = if !unlocked {
            format!("{} mana  |  cd {:.1}s", def(*id).mana_cost, def(*id).cooldown)
        } else if let Some(up) = p.next_unit_upgrade(*id) {
            if tier_index(up.to_level) != tier_index(up.from_level) {
                format!("becomes {}", display_name(*id, up.to_level))
            } else {
                format!("next: L{}", up.to_level)
            }
        } else {
            "fully upgraded".to_string()
        };
        label(&hint, r.x + 752.0, r.y + 38.0, 18.0, INK_SOFT, Align::Left, false);

        // action button
        let br = Rect::new(r.x + 972.0, r.y + 8.0, 184.0, 46.0);
        if !unlocked {
            let cost = def(*id).unlock_gems;
            let can = p.gems >= cost;
            if cost_button(ui, br, "UNLOCK", Some((cost, true)), can, 1550 + i as u32) {
                actions.push(Action::UnlockUnit(*id));
            }
        } else if let Some(up) = p.next_unit_upgrade(*id) {
            let up: UnitUpgrade = up;
            let can = p.gold >= up.gold && p.gems >= up.gems;
            let txt = if up.is_ascend { format!("ASCEND {}", up.gold) } else { format!("{}", up.gold) };
            // show the gem part too when ascending
            if up.is_ascend {
                let gr = Rect::new(br.x - 52.0, br.y, 46.0, 46.0);
                ink_box(gr, PAPER_CARD, if p.gems >= up.gems { INK } else { INK_FAINT }, 2.0, 1570 + i as u32);
                gem(vec2(gr.center().0, gr.center().1 - 6.0), 9.0);
                label(&format!("{}", up.gems), gr.center().0, gr.center().1 + 20.0, 16.0, if p.gems >= up.gems { INK } else { C_RED_DARK }, Align::Center, false);
            }
            if cost_button(ui, br, &txt, Some((up.gold, false)), can, 1580 + i as u32) {
                actions.push(Action::UpgradeUnit(*id));
            }
        } else {
            let _ = button(ui, br, "MAX", PAPER_DIM, PAPER_DIM, false, 1590 + i as u32);
        }
    }
    label("Levels 1-4: Tier 1  |  Level 5: Tier 2 form  |  Level 10: ASCEND with gems (Tier 3)", vw() * 0.5, vh() - 18.0, 18.0, INK_SOFT, Align::Center, false);
}

fn draw_fortress_tab(app: &App, ui: &Ui, actions: &mut Vec<Action>) {
    let p = &app.profile;
    for (i, m) in ALL_META.iter().enumerate() {
        let y = 150.0 + i as f32 * 65.0;
        let r = Rect::new(56.0 + menu_dx(), y, 1168.0, 60.0);
        let lvl = p.meta_level(*m);
        let hover = ui.hover(Rect::new(r.x, r.y, 900.0, r.h));
        ink_box(r, if hover { Color::new(0.995, 0.975, 0.915, 1.0) } else { PAPER_CARD }, with_alpha(INK, 0.9), 2.2, 1610 + i as u32);
        let md = crate::data::upgrades::meta_def(*m);
        label(md.name, r.x + 24.0, r.y + 27.0, 24.0, INK, Align::Left, false);
        label(md.effect, r.x + 24.0, r.y + 50.0, 17.0, INK_SOFT, Align::Left, false);
        label(&meta_value_text(*m, lvl), r.x + 300.0, r.y + 38.0, 21.0, INK, Align::Left, false);
        pips(r.x + 620.0, r.y + 18.0, META_MAX_LEVEL, lvl, 10, 14.0, 4.4, C_BLUE, true);
        let br = Rect::new(r.x + 972.0, r.y + 7.0, 184.0, 46.0);
        match p.next_meta_cost(*m) {
            Some(cost) => {
                let can = p.gold >= cost;
                if cost_button(ui, br, &format!("{}", cost), Some((cost, false)), can, 1620 + i as u32) {
                    actions.push(Action::UpgradeMeta(*m));
                }
            }
            None => {
                let _ = button(ui, br, "MAX", PAPER_DIM, PAPER_DIM, false, 1630 + i as u32);
            }
        }
    }
    label("Every line goes to level 20. Costs rise as you go - spend gold where your army is weakest.", vw() * 0.5, vh() - 18.0, 18.0, INK_SOFT, Align::Center, false);
}

fn def_name(m: MetaId) -> &'static str {
    crate::data::upgrades::meta_def(m).name
}
