//! Procedural doodle art for all eight unit classes (three tiers each), plus the
//! portraits used by the HUD cards, the shop and the stage-select loadout strip.

use macroquad::prelude::*;

use crate::data::units::{def, UnitId};

use super::sketch::*;
use super::theme::*;
use crate::app::ui::Rect;

/// One doodle unit. `feet` is the ground contact point; `s` is the overall scale
/// (1.0 = ~54 px tall). `t` is wall-clock time for the walk bob; `phase` decorrelates
/// units; `swing` is the 0..0.22 s attack animation timer.
pub fn unit_doodle(id: UnitId, tier: usize, enemy: bool, feet: Vec2, s: f32, t: f32, phase: f32, swing: f32, facing_left: bool, flying: bool) {
    let dir = if facing_left { -1.0 } else { 1.0 };
    let big = match id {
        UnitId::Golem => 1.42,
        UnitId::Cannon => 1.12,
        UnitId::Goblin => 1.16,
        UnitId::Angel => 1.05,
        _ => 1.0,
    } * s;
    let bob = (t * 9.0 + phase * 6.283).sin() * 1.7 * big;
    let lunge = if swing > 0.0 { (swing / 0.22).clamp(0.0, 1.0).sin() * 4.5 * big * dir } else { 0.0 };
    let fly = if flying { -15.0 * big - (t * 3.0 + phase * 6.0).sin() * 2.5 * big } else { 0.0 };
    let c = vec2(feet.x + lunge, feet.y + bob + fly);
    let fill = team_fill(enemy, id);
    let light = if enemy { tint(fill, 0.55) } else { PAPER_CARD };
    let ink = INK;
    let lw = (2.3 * big).max(2.0);
    let seed = id.index() as u32 * 97 + tier as u32 * 13 + phase.to_bits() % 1000;

    let leg = |x0: f32, y0: f32, x1: f32, y1: f32| {
        limb(c + vec2(x0 * big, y0 * big), c + vec2(x1 * big, y1 * big), 2.6 * big, ink);
    };
    let head = |center: Vec2, r: f32, face: Color, seed_off: u32| {
        filled_circle(center, r, face, seed + seed_off);
        ink_circle(center, r, lw, ink, seed + seed_off);
        // eyes (looking in the marching direction)
        let ey = center.y - r * 0.1;
        draw_circle(center.x + dir * r * 0.05 - r * 0.3 * dir, ey, r * 0.17, ink);
        draw_circle(center.x + dir * r * 0.05 + r * 0.34 * dir, ey, r * 0.17, ink);
        // little grin
        draw_line(center.x - r * 0.25, center.y + r * 0.35, center.x + r * 0.25, center.y + r * 0.35, r * 0.13, ink);
    };

    if flying && id != UnitId::Angel {
        // feathered wings for transformed fliers (Archwizard)
        let wc = c + vec2(-6.0 * dir, -30.0) * big;
        let fl = (t * 8.0 + phase * 6.0).sin() * 3.0;
        let w1 = [wc, wc + vec2(-22.0 * dir, -14.0 + fl) * big, wc + vec2(-11.0 * dir, 4.0) * big];
        let w2 = [wc, wc + vec2(-20.0 * dir, 2.0 - fl * 0.6) * big, wc + vec2(-9.0 * dir, 12.0) * big];
        ink_poly(&w1, lw * 0.85, ink, Some(light), seed + 71);
        ink_poly(&w2, lw * 0.85, ink, Some(light), seed + 72);
    }
    match id {
        UnitId::Warrior => {
            // legs + torso
            leg(-2.0, -16.0, -7.0, 0.0);
            leg(2.0, -16.0, 7.0, 0.0);
            limb(c + vec2(0.0, -16.0) * big, c + vec2(0.0, -31.0) * big, 3.4 * big, ink);
            // tunic
            let tunic = [c + vec2(-7.0, -31.0) * big, c + vec2(7.0, -31.0) * big, c + vec2(8.5, -15.0) * big, c + vec2(-8.5, -15.0) * big];
            ink_poly(&tunic, lw, ink, Some(fill), seed + 3);
            head(c + vec2(0.0, -42.0) * big, 9.5 * big, light, 11);
            if tier == 0 {
                // sword
                let hand = c + vec2(9.0, -27.0) * big;
                limb(c + vec2(2.0, -30.0) * big, hand, 2.4 * big, ink);
                limb(hand, hand + vec2(6.0, -22.0) * big * dir, 3.0 * big, ink);
                limb(hand + vec2(-4.0, -1.0) * big, hand + vec2(4.0, 2.0) * big, 2.2 * big, ink);
            } else if tier == 1 {
                // spear
                let hand = c + vec2(8.0, -28.0) * big;
                limb(c + vec2(2.0, -30.0) * big, hand, 2.4 * big, ink);
                let tip = hand + vec2(22.0 * dir, -26.0) * big;
                limb(hand + vec2(-8.0, 6.0) * big * dir, tip, 2.4 * big, ink);
                let t1 = tip;
                let t2 = tip + vec2(-7.0, 1.0) * big * dir;
                let t3 = tip + vec2(0.0, 6.0) * big;
                poly_fill(&[t1 + vec2(5.0 * dir, -6.0) * big, t2, t3], ink);
            } else {
                // Robin Hood: bow + arrow
                let a = vec2(11.0 * dir, -20.0) * big;
                let b = vec2(11.0 * dir, -46.0) * big;
                let mid = vec2(23.0 * dir, -33.0) * big;
                limb(c + vec2(2.0, -30.0) * big, c + a, 2.2 * big, ink);
                ink_stroke(c + a, c + mid, lw, C_GOLD_DARK, seed + 5);
                ink_stroke(c + mid, c + b, lw, C_GOLD_DARK, seed + 6);
                // string
                draw_line(c.x + a.x, c.y + a.y, c.x + b.x, c.y + b.y, 1.0 * big, with_alpha(ink, 0.7));
                // arrow
                limb(c + vec2(4.0, -33.0) * big, c + vec2(26.0, -33.0) * big * vec2(dir, 1.0), 2.0 * big, ink);
                // quiver
                ink_box(Rect::new(c.x - 12.0 * big, c.y - 34.0 * big, 5.0 * big, 14.0 * big), C_GOLD_DARK, ink, 1.6 * big, seed + 9);
            }
            if tier >= 1 {
                // helmet band
                draw_rectangle(c.x - 8.5 * big, c.y - 48.5 * big, 17.0 * big, 3.2 * big, ink);
            }
        }
        UnitId::Ninja => {
            leg(-2.0, -14.0, -6.0, 0.0);
            leg(2.0, -14.0, 7.0, 0.0);
            limb(c + vec2(-1.0, -14.0) * big, c + vec2(dir * 3.0, -29.0) * big, 3.0 * big, ink);
            let tunic = [
                c + vec2(-7.0, -30.0) * big,
                c + vec2(6.0, -30.0) * big,
                c + vec2(7.5, -13.0) * big,
                c + vec2(-7.5, -13.0) * big,
            ];
            ink_poly(&tunic, lw, ink, Some(fill), seed + 4);
            // head with mask + headband
            let hc = c + vec2(dir * 3.0, -40.0) * big;
            head(hc, 8.8 * big, fill, 12);
            draw_rectangle(hc.x - 9.4 * big, hc.y - 4.2 * big, 18.8 * big, 3.6 * big, ink);
            // headband tails
            limb(hc + vec2(-9.0 * dir, -2.0) * big, hc + vec2(-18.0 * dir, 3.0) * big, 2.0 * big, C_RED);
            limb(hc + vec2(-9.0 * dir, -1.0) * big, hc + vec2(-16.0 * dir, -5.0) * big, 2.0 * big, C_RED);
            // katana / shuriken
            if tier == 0 {
                let hand = c + vec2(9.0, -26.0) * big;
                limb(c + vec2(1.0, -28.0) * big, hand, 2.2 * big, ink);
                limb(hand, hand + vec2(16.0 * dir, -14.0) * big, 2.4 * big, ink);
            } else {
                let hand = c + vec2(11.0, -30.0) * big;
                star(hand, 6.0 * big, ink, seed + 21);
                if tier >= 2 {
                    // flame aura
                    let fp = [c + vec2(-5.0, -52.0) * big, c + vec2(0.0, -66.0) * big, c + vec2(6.0, -52.0) * big];
                    poly_fill(&fp, Color::new(0.98, 0.55, 0.15, 0.9));
                    let fp2 = [c + vec2(-2.0, -52.0) * big, c + vec2(1.0, -60.0) * big, c + vec2(4.0, -52.0) * big];
                    poly_fill(&fp2, Color::new(0.99, 0.85, 0.3, 0.95));
                }
            }
        }
        UnitId::Gunner => {
            leg(-2.0, -15.0, -7.0, 0.0);
            leg(2.0, -15.0, 7.0, 0.0);
            limb(c + vec2(0.0, -15.0) * big, c + vec2(0.0, -30.0) * big, 3.2 * big, ink);
            let tunic = [c + vec2(-7.0, -30.0) * big, c + vec2(7.0, -30.0) * big, c + vec2(8.0, -14.0) * big, c + vec2(-8.0, -14.0) * big];
            ink_poly(&tunic, lw, ink, Some(fill), seed + 4);
            let hc = c + vec2(0.0, -41.0) * big;
            head(hc, 9.0 * big, light, 14);
            // helmet dome
            let dome = [
                hc + vec2(-10.0, -2.0) * big,
                hc + vec2(-7.0, -10.5) * big,
                hc + vec2(7.0, -10.5) * big,
                hc + vec2(10.0, -2.0) * big,
            ];
            ink_poly(&dome, lw, ink, Some(if tier >= 2 { C_GOLD_DARK } else { fill }), seed + 15);
            // gun
            let gy = -27.0;
            let bx = c + vec2(2.0 * dir, gy) * big;
            let len = if tier == 0 { 22.0 } else if tier == 1 { 30.0 } else { 34.0 };
            if tier >= 2 {
                // gatling: three barrels + drum
                for k in 0..3 {
                    let off = (k as f32 - 1.0) * 3.0 * big;
                    limb(bx + vec2(0.0, off), bx + vec2(len * dir, off), 2.4 * big, ink);
                }
                filled_circle(bx + vec2(4.0 * dir, 0.0) * big, 7.0 * big, C_GOLD_DARK, seed + 17);
                ink_circle(bx + vec2(4.0 * dir, 0.0) * big, 7.0 * big, lw, ink, seed + 18);
            } else {
                limb(bx, bx + vec2(len * dir, 0.0) * big, 4.4 * big, ink);
                limb(bx + vec2(-4.0 * dir, 4.0) * big, bx + vec2(2.0 * dir, 4.0) * big, 2.6 * big, ink);
                if tier == 1 {
                    ink_circle(bx + vec2(10.0 * dir, -5.0) * big, 3.0 * big, 1.6 * big, ink, seed + 19);
                }
            }
        }
        UnitId::Cannon => {
            // wheel
            let wc = c + vec2(0.0, -11.0) * big;
            filled_circle(wc, 10.5 * big, fill, seed + 8);
            ink_circle(wc, 10.5 * big, lw, ink, seed + 9);
            draw_circle(wc.x, wc.y, 2.6 * big, ink);
            // barrel
            if tier == 0 {
                let b0 = c + vec2(-8.0 * dir, -22.0) * big;
                let b1 = c + vec2(26.0 * dir, -30.0) * big;
                limb(b0, b1, 9.0 * big, ink);
                limb(b0 + vec2(2.0 * dir, -3.0) * big, b1 + vec2(-2.0 * dir, -3.0) * big, 3.0 * big, tint(fill, 0.4));
                draw_circle(b1.x, b1.y, 6.2 * big, ink);
            } else {
                // mortar: fat tube leaning up
                let base = c + vec2(0.0, -14.0) * big;
                let top = c + vec2((if tier >= 2 { 16.0 } else { 12.0 }) * dir, -46.0) * big;
                limb(base, top, (if tier >= 2 { 13.0 } else { 11.0 }) * big, fill);
                limb(base, top, 2.0 * big, ink);
                draw_circle(base.x, base.y, 8.0 * big, ink);
                draw_circle(top.x, top.y, (if tier >= 2 { 8.5 } else { 7.5 }) * big, ink);
                draw_circle(top.x, top.y, (if tier >= 2 { 5.5 } else { 4.8 }) * big, fill);
            }
            // crew head peeking
            let hc = c + vec2(-14.0 * dir, -26.0) * big;
            head(hc, 7.0 * big, light, 22);
        }
        UnitId::Wizard => {
            // robe
            let robe = [
                c + vec2(-7.0, -30.0) * big,
                c + vec2(7.0, -30.0) * big,
                c + vec2(11.0, 0.0) * big,
                c + vec2(-11.0, 0.0) * big,
            ];
            ink_poly(&robe, lw, ink, Some(fill), seed + 5);
            let hc = c + vec2(0.0, -40.0) * big;
            head(hc, 8.6 * big, light, 23);
            // hat
            let hat = [
                hc + vec2(-12.0, -4.0) * big,
                hc + vec2(12.0, -4.0) * big,
                hc + vec2(dir * 3.0, -26.0) * big,
            ];
            ink_poly(&hat, lw, ink, Some(if tier >= 2 { C_GOLD_DARK } else { ink }), seed + 24);
            // staff + orb
            let sx = 15.0 * dir;
            limb(c + vec2(sx, 0.0) * big, c + vec2(sx, -46.0) * big, 2.6 * big, ink);
            let orb = c + vec2(sx, -50.0) * big;
            let orb_c = if tier >= 2 { Color::new(0.95, 0.85, 0.3, 1.0) } else if tier == 1 { Color::new(0.95, 0.95, 0.98, 1.0) } else { Color::new(0.55, 0.3, 0.75, 1.0) };
            filled_circle(orb, 5.6 * big, orb_c, seed + 25);
            ink_circle(orb, 5.6 * big, 1.8 * big, ink, seed + 26);
        }
        UnitId::Angel => {
            // wings behind
            let wc = c + vec2(-4.0 * dir, -34.0) * big;
            let spread = if tier >= 2 { 26.0 } else if tier == 1 { 22.0 } else { 17.0 };
            let w1 = [wc, wc + vec2(-spread * dir, -16.0) * big, wc + vec2(-spread * 0.55 * dir, 2.0) * big];
            let w2 = [wc, wc + vec2(-spread * dir, 4.0) * big, wc + vec2(-spread * 0.5 * dir, 12.0) * big];
            ink_poly(&w1, lw * 0.85, ink, Some(light), seed + 27);
            ink_poly(&w2, lw * 0.85, ink, Some(light), seed + 28);
            // robe
            let robe = [c + vec2(-6.0, -30.0) * big, c + vec2(6.0, -30.0) * big, c + vec2(9.0, 0.0) * big, c + vec2(-9.0, 0.0) * big];
            ink_poly(&robe, lw, ink, Some(fill), seed + 29);
            let hc = c + vec2(0.0, -40.0) * big;
            head(hc, 8.2 * big, light, 30);
            // halo
            ink_circle(hc + vec2(0.0, -15.0) * big, 6.5 * big, 2.2 * big, C_GOLD, seed + 31);
            // orb
            let orb = c + vec2(13.0 * dir, -32.0) * big;
            filled_circle(orb, 4.6 * big, Color::new(0.95, 0.85, 0.98, 1.0), seed + 32);
            ink_circle(orb, 4.6 * big, 1.8 * big, ink, seed + 33);
        }
        UnitId::Golem => {
            // legs
            limb(c + vec2(-8.0, -12.0) * big, c + vec2(-11.0, 0.0) * big, 7.0 * big, ink);
            limb(c + vec2(8.0, -12.0) * big, c + vec2(11.0, 0.0) * big, 7.0 * big, ink);
            // body block
            let body = [
                c + vec2(-17.0, -46.0) * big,
                c + vec2(15.0, -48.0) * big,
                c + vec2(19.0, -14.0) * big,
                c + vec2(-18.0, -12.0) * big,
            ];
            ink_poly(&body, lw, ink, Some(fill), seed + 34);
            // cracks
            draw_line(c.x - 6.0 * big, c.y - 40.0 * big, c.x - 2.0 * big, c.y - 30.0 * big, 1.6 * big, with_alpha(ink, 0.6));
            draw_line(c.x - 2.0 * big, c.y - 30.0 * big, c.x + 4.0 * big, c.y - 34.0 * big, 1.6 * big, with_alpha(ink, 0.6));
            // arms + fists
            limb(c + vec2(-14.0, -38.0) * big, c + vec2(-24.0, -22.0) * big, 7.0 * big, ink);
            limb(c + vec2(14.0, -38.0) * big, c + vec2(26.0, -24.0) * big, 7.0 * big, ink);
            ink_circle(c + vec2(-25.0, -20.0) * big, 6.0 * big, lw, ink, seed + 35);
            ink_circle(c + vec2(27.0, -22.0) * big, 6.5 * big, lw, ink, seed + 36);
            // head
            let hc = c + vec2(0.0, -52.0) * big;
            filled_circle(hc, 8.0 * big, if enemy { tint(fill, 0.3) } else { PAPER_CARD }, seed + 37);
            ink_circle(hc, 8.0 * big, lw, ink, seed + 38);
            draw_circle(hc.x - 2.6 * big * dir, hc.y - 1.0 * big, 1.7 * big, if tier >= 2 { Color::new(0.95, 0.75, 0.2, 1.0) } else { ink });
            draw_circle(hc.x + 2.8 * big * dir, hc.y - 1.0 * big, 1.7 * big, if tier >= 2 { Color::new(0.95, 0.75, 0.2, 1.0) } else { ink });
            draw_line(hc.x - 3.0 * big, hc.y + 3.6 * big, hc.x + 3.2 * big, hc.y + 3.6 * big, 1.4 * big, ink);
            if tier >= 1 {
                // shoulder rocks
                ink_circle(c + vec2(-15.0, -46.0) * big, 6.0 * big, lw, ink, seed + 39);
                ink_circle(c + vec2(15.0, -48.0) * big, 6.3 * big, lw, ink, seed + 40);
            }
            if tier >= 2 {
                // spikes
                for k in 0..3 {
                    let bx = c.x + (k as f32 - 1.0) * 9.0 * big;
                    let by = c.y - 54.0 * big;
                    let sp = [vec2(bx - 4.0 * big, by), vec2(bx, by - 11.0 * big), vec2(bx + 4.0 * big, by)];
                    ink_poly(&sp, 1.8 * big, ink, Some(tint(fill, 0.2)), seed + 41 + k);
                }
            }
        }
        UnitId::Goblin => {
            leg(-3.0, -10.0, -8.0, 0.0);
            leg(3.0, -10.0, 8.0, 0.0);
            // hunched body
            let body = [
                c + vec2(-13.0, -30.0) * big,
                c + vec2(12.0, -32.0) * big,
                c + vec2(15.0, -10.0) * big,
                c + vec2(-13.0, -8.0) * big,
            ];
            ink_poly(&body, lw, ink, Some(fill), seed + 45);
            // head
            let hc = c + vec2(dir * 4.0, -40.0) * big;
            filled_circle(hc, 9.5 * big, light, seed + 46);
            ink_circle(hc, 9.5 * big, lw, ink, seed + 47);
            // ears
            let ear_len = if tier >= 2 { 18.0 } else if tier == 1 { 14.0 } else { 11.0 };
            let e1 = [hc + vec2(-8.0, -4.0) * big, hc + vec2(-8.0 - ear_len * 0.5, -10.0) * big, hc + vec2(-8.0, 2.0) * big];
            let e2 = [hc + vec2(8.0, -4.0) * big, hc + vec2(8.0 + ear_len * 0.5, -10.0) * big, hc + vec2(8.0, 2.0) * big];
            ink_poly(&e1, lw * 0.8, ink, Some(tint(fill, 0.2)), seed + 48);
            ink_poly(&e2, lw * 0.8, ink, Some(tint(fill, 0.2)), seed + 49);
            // eyes
            draw_circle(hc.x - 3.2 * big + dir * 1.2, hc.y - 1.4 * big, 2.0 * big, ink);
            draw_circle(hc.x + 3.4 * big + dir * 1.2, hc.y - 1.4 * big, 2.0 * big, ink);
            // toothy grin
            draw_line(hc.x - 3.4 * big, hc.y + 3.6 * big, hc.x + 3.6 * big, hc.y + 3.6 * big, 1.6 * big, ink);
            // club
            let hand = c + vec2(16.0 * dir, -24.0) * big;
            limb(c + vec2(6.0, -24.0) * big, hand, 2.6 * big, ink);
            limb(hand, hand + vec2(12.0 * dir, -16.0) * big, 5.2 * big, ink);
            if tier >= 2 {
                // crown
                let cy = hc.y - 10.5 * big;
                let cw = 11.0 * big;
                for k in 0..3 {
                    let bx = hc.x - cw * 0.5 + k as f32 * cw * 0.34;
                    let t = [vec2(bx, cy), vec2(bx + cw * 0.17, cy - 7.0 * big), vec2(bx + cw * 0.34, cy)];
                    ink_poly(&t, 1.6 * big, ink, Some(C_GOLD), seed + 50 + k);
                }
            }
        }
    }

    // hit flash: a quick white wash over the body
    if swing > 0.0 && swing < 0.08 {
        draw_circle(c.x, c.y - 26.0 * big, 3.0, Color::new(1.0, 1.0, 1.0, 0.0));
    }
}

fn star(center: Vec2, r: f32, col: Color, seed: u32) {
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
        let tip = center + vec2(a.cos(), a.sin()) * r;
        let l = center + vec2((a + 0.6).cos(), (a + 0.6).sin()) * r * 0.32;
        let rr = center + vec2((a - 0.6).cos(), (a - 0.6).sin()) * r * 0.32;
        let tri = [center, l, tip, rr];
        ink_poly(&tri, 1.2, col, Some(col), seed + k);
    }
}

/// Draw a unit inside a UI cell (card, shop row, loadout chip). The doodle is scaled
/// to fit the cell and sits on a faint paper tile.
pub fn unit_portrait(id: UnitId, level: u8, enemy: bool, cell: Rect, t: f32, dimmed: bool) {
    let tier = crate::data::units::tier_index(level.max(1));
    let scale = cell.h / 74.0;
    let feet = vec2(cell.center().0, cell.bottom() - cell.h * 0.14);
    if dimmed {
        // desaturated look: draw grey silhouette
        let flying = crate::data::units::flying_at(id, level.max(1));
        unit_doodle(id, tier, enemy, feet, scale, t, id.index() as f32, 0.0, false, flying);
        draw_rectangle(cell.x, cell.y, cell.w, cell.h, with_alpha(PAPER, 0.62));
    } else {
        let flying = crate::data::units::flying_at(id, level.max(1));
        unit_doodle(id, tier, enemy, feet, scale, t, id.index() as f32, 0.0, false, flying);
    }
}

/// Tiny weapon/class glyph used inside the tier-upgrade pips.
pub fn class_icon(id: UnitId, c: Vec2, r: f32, col: Color) {
    match id {
        UnitId::Warrior => {
            limb(c + vec2(-r * 0.6, r * 0.6), c + vec2(r * 0.6, -r * 0.6), r * 0.28, col);
            limb(c + vec2(-r * 0.2, r * 0.3), c + vec2(r * 0.3, r * 0.75), r * 0.22, col);
        }
        UnitId::Ninja => star(c, r * 0.85, col, 3),
        UnitId::Gunner => {
            limb(c + vec2(-r * 0.8, 0.0), c + vec2(r * 0.8, 0.0), r * 0.32, col);
            limb(c + vec2(-r * 0.3, r * 0.25), c + vec2(-r * 0.3, r * 0.7), r * 0.28, col);
        }
        UnitId::Cannon => {
            draw_circle(c.x + r * 0.35, c.y + r * 0.3, r * 0.42, col);
            limb(c + vec2(-r * 0.7, r * 0.1), c + vec2(r * 0.2, -r * 0.55), r * 0.4, col);
        }
        UnitId::Wizard => {
            let hat = [c + vec2(-r * 0.7, r * 0.4), c + vec2(r * 0.7, r * 0.4), c + vec2(0.0, -r * 0.9)];
            poly_fill(&hat, col);
        }
        UnitId::Angel => {
            ink_circle(c + vec2(0.0, -r * 0.2), r * 0.45, r * 0.2, col, 4);
            limb(c + vec2(-r * 0.7, r * 0.2), c + vec2(r * 0.7, r * 0.2), r * 0.24, col);
        }
        UnitId::Golem => {
            draw_rectangle(c.x - r * 0.6, c.y - r * 0.5, r * 1.2, r * 1.1, col);
        }
        UnitId::Goblin => {
            let ear = [c + vec2(-r * 0.7, -r * 0.2), c + vec2(0.0, -r * 0.8), c + vec2(r * 0.7, -r * 0.2), c + vec2(0.0, r * 0.6)];
            poly_fill(&ear, col);
        }
    }
    let _ = def(id);
}
