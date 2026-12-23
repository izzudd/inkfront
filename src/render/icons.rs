//! Procedural doodle art for all eight unit classes (three tiers each), plus the
//! portraits used by the HUD cards, the shop and the stage-select loadout strip.

use macroquad::prelude::*;

use crate::data::units::{def, UnitId};

use super::sketch::*;
use super::theme::*;
use crate::app::ui::Rect;

/// Per-frame animation state passed into `unit_doodle`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DoodlePose {
    pub walk_dist: f32,
    pub is_moving: bool,
    pub hit_flash: f32,
    /// When true, flying units keep their wings/bob without rising out of UI cards.
    pub in_ui: bool,
}

/// One doodle unit. `feet` is the ground contact point; `s` is the overall scale
/// (1.0 = ~54 px tall). `t` is wall-clock time for idle/boil; `phase` decorrelates
/// units; `swing` is the 0..0.26 s 3-phase attack animation timer.
#[allow(clippy::too_many_arguments)]
pub fn unit_doodle(
    id: UnitId,
    tier: usize,
    enemy: bool,
    feet: Vec2,
    s: f32,
    t: f32,
    phase: f32,
    swing: f32,
    facing_left: bool,
    flying: bool,
    pose: DoodlePose,
) {
    let dir = if facing_left { -1.0 } else { 1.0 };
    let big = match id {
        UnitId::Golem => 1.42,
        UnitId::Cannon => 1.12,
        UnitId::Goblin => 1.16,
        UnitId::Angel => 1.05,
        _ => 1.0,
    } * s;
    let stride = if pose.is_moving { (pose.walk_dist * 0.14).sin() } else { 0.0 };
    let walk_bob = if pose.is_moving { (pose.walk_dist * 0.28).sin().abs() * -2.6 * big } else { (t * 4.2 + phase * 6.283).sin() * 0.9 * big };
    // 3-phase attack swing (0.26 -> 0.0): windup -> lunge strike -> recovery.
    let (lunge, squash_y, slash_prog) = if swing > 0.18 {
        // Windup
        let p = (swing - 0.18) / 0.08;
        (-3.2 * big * dir * p, 0.93, 0.0)
    } else if swing > 0.09 {
        // Strike
        let p = 1.0 - (swing - 0.09) / 0.09;
        (7.2 * big * dir * (0.4 + 0.6 * p), 1.06, p.max(0.25))
    } else if swing > 0.0 {
        // Recovery
        let p = swing / 0.09;
        (4.0 * big * dir * p, 1.0, 0.0)
    } else {
        (0.0, 1.0, 0.0)
    };
    let hit_recoil = if pose.hit_flash > 0.0 { -4.5 * big * dir * (pose.hit_flash / 0.12).clamp(0.0, 1.0) } else { 0.0 };
    let fly_alt = if flying && !pose.in_ui {
        let swoop = if swing > 0.09 && swing <= 0.18 { 10.0 * big } else { 0.0 };
        -crate::sim::FLY_ALTITUDE * s + swoop - (t * 3.4 + phase * 6.0).sin() * 3.2 * big
    } else if flying {
        -6.0 * s - (t * 3.0 + phase * 6.0).sin() * 1.5 * s
    } else {
        0.0
    };
    let lean = if pose.is_moving {
        match id {
            UnitId::Ninja => dir * 5.0 * big,
            UnitId::Goblin => dir * 3.5 * big,
            UnitId::Golem => dir * stride * 2.0 * big,
            _ => dir * 1.8 * big,
        }
    } else {
        0.0
    };
    let c = vec2(feet.x + lunge + hit_recoil, feet.y + walk_bob * squash_y + fly_alt);
    let fill = team_fill(enemy, id);
    let light = if enemy { tint(fill, 0.55) } else { PAPER_CARD };
    let ink = INK;
    let lw = (2.5 * big).max(2.0);
    let seed = boil_seed(t, id.index() as u32 * 97 + tier as u32 * 13 + phase.to_bits() % 1000);

    let leg_l = if pose.is_moving { vec2(-2.0 + stride * 7.5, -(stride.max(0.0)) * 3.2) } else { vec2(-6.5, 0.0) };
    let leg_r = if pose.is_moving { vec2(2.0 - stride * 7.5, -((-stride).max(0.0)) * 3.2) } else { vec2(6.5, 0.0) };

    let leg = |x0: f32, y0: f32, x1: f32, y1: f32| {
        limb(c + vec2(x0 * big, y0 * big), c + vec2(x1 * big, y1 * big), 2.8 * big, ink);
    };
    let head = |center: Vec2, r: f32, face: Color, seed_off: u32| {
        filled_circle(center, r, face, seed + seed_off);
        ink_circle(center, r, lw, ink, seed + seed_off);
        let ey = center.y - r * 0.1;
        let lx = center.x + dir * r * 0.05 - r * 0.3 * dir;
        let rx = center.x + dir * r * 0.05 + r * 0.34 * dir;
        if pose.hit_flash > 0.0 {
            // Wincing > < eyes + O mouth
            draw_line(lx - 2.0, ey - 2.0, lx + 2.0, ey, 1.5, ink);
            draw_line(lx + 2.0, ey, lx - 2.0, ey + 2.0, 1.5, ink);
            draw_line(rx + 2.0, ey - 2.0, rx - 2.0, ey, 1.5, ink);
            draw_line(rx - 2.0, ey, rx + 2.0, ey + 2.0, 1.5, ink);
            ink_circle(vec2(center.x, center.y + r * 0.38), r * 0.18, 1.2, ink, seed + 55);
        } else {
            draw_circle(lx, ey, r * 0.17, ink);
            draw_circle(rx, ey, r * 0.17, ink);
            if swing > 0.08 {
                // Determined slanted eyebrows while attacking
                draw_line(lx - 2.5, ey - 4.5, lx + 2.5, ey - 2.5, 1.5, ink);
                draw_line(rx + 2.5, ey - 4.5, rx - 2.5, ey - 2.5, 1.5, ink);
            }
            // little grin
            draw_line(center.x - r * 0.25, center.y + r * 0.35, center.x + r * 0.25, center.y + r * 0.35, r * 0.13, ink);
        }
    };

    if flying && id != UnitId::Angel {
        // asymmetric feathered wings for transformed fliers (Archwizard)
        let wc = c + vec2(-6.0 * dir, -30.0) * big;
        let raw_f = (t * 9.0 + phase * 6.0).sin();
        let fl = if raw_f < 0.0 { raw_f * 9.0 } else { raw_f * 5.0 };
        let w1 = [wc, wc + vec2(-22.0 * dir, -14.0 + fl) * big, wc + vec2(-11.0 * dir, 4.0) * big];
        let w2 = [wc, wc + vec2(-20.0 * dir, 2.0 - fl * 0.6) * big, wc + vec2(-9.0 * dir, 12.0) * big];
        ink_poly(&w1, lw * 0.85, ink, Some(light), seed + 71);
        ink_poly(&w2, lw * 0.85, ink, Some(light), seed + 72);
    }
    match id {
        UnitId::Warrior => {
            // legs + torso
            leg(-2.0, -16.0, leg_l.x, leg_l.y);
            leg(2.0, -16.0, leg_r.x, leg_r.y);
            limb(c + vec2(0.0, -16.0) * big, c + vec2(lean, -31.0 * big), 3.4 * big, ink);
            // tunic
            let tunic = [
                c + vec2(-7.0 * big + lean, -31.0 * big),
                c + vec2(7.0 * big + lean, -31.0 * big),
                c + vec2(8.5 * big, -15.0 * big),
                c + vec2(-8.5 * big, -15.0 * big),
            ];
            ink_poly(&tunic, lw, ink, Some(fill), seed + 3);
            head(c + vec2(lean, -42.0 * big), 9.5 * big, light, 11);
            if tier == 0 {
                // sword
                let hand = c + vec2(9.0 * big + lean, -27.0 * big);
                let weap_ang: f32 = if swing > 0.18 { -1.6 } else if swing > 0.09 { 0.45 } else { -0.9 };
                let tip = hand + vec2(weap_ang.cos() * 22.0 * dir, weap_ang.sin() * 22.0) * big;
                limb(c + vec2(2.0 * big + lean, -30.0 * big), hand, 2.4 * big, ink);
                limb(hand, tip, 3.0 * big, ink);
                limb(hand + vec2(-4.0, -1.0) * big, hand + vec2(4.0, 2.0) * big, 2.2 * big, ink);
                if slash_prog > 0.0 {
                    slash_arc(c + vec2(12.0 * dir, -26.0) * big, 24.0 * big, dir, slash_prog, with_alpha(PAPER_CARD, 0.85));
                }
            } else if tier == 1 {
                // spear
                let hand = c + vec2(8.0 * big + lean, -28.0 * big);
                limb(c + vec2(2.0 * big + lean, -30.0 * big), hand, 2.4 * big, ink);
                let thrust = if swing > 0.09 && swing <= 0.18 { 10.0 * dir } else { 0.0 };
                let tip = hand + vec2(24.0 * dir + thrust, -20.0) * big;
                limb(hand + vec2(-8.0, 6.0) * big * dir, tip, 2.4 * big, ink);
                let t1 = tip;
                let t2 = tip + vec2(-7.0, 1.0) * big * dir;
                let t3 = tip + vec2(0.0, 6.0) * big;
                poly_fill(&[t1 + vec2(5.0 * dir, -6.0) * big, t2, t3], ink);
            } else {
                // Shield Knight: chunky kite shield in front + broadsword + plumed helm
                let sh_x = c.x + 12.0 * dir * big;
                let sh_y = c.y - 24.0 * big;
                let shield = [
                    vec2(sh_x - 6.0 * dir * big, sh_y - 12.0 * big),
                    vec2(sh_x + 7.0 * dir * big, sh_y - 12.0 * big),
                    vec2(sh_x + 6.0 * dir * big, sh_y + 4.0 * big),
                    vec2(sh_x + 0.5 * dir * big, sh_y + 13.0 * big),
                    vec2(sh_x - 6.0 * dir * big, sh_y + 4.0 * big),
                ];
                ink_poly(&shield, lw, ink, Some(if enemy { tint(fill, 0.25) } else { C_BLUE }), seed + 8);
                draw_line(sh_x, sh_y - 9.0 * big, sh_x, sh_y + 8.0 * big, 2.0 * big, C_GOLD);
                draw_line(sh_x - 4.0 * big, sh_y - 2.0 * big, sh_x + 4.0 * big, sh_y - 2.0 * big, 2.0 * big, C_GOLD);
                // broadsword raised
                let hand = c + vec2(-8.0 * dir * big, -28.0 * big);
                let s_ang: f32 = if swing > 0.18 { -2.2 } else if swing > 0.09 { -0.1 } else { -1.3 };
                let tip = hand + vec2(s_ang.cos() * 26.0 * dir, s_ang.sin() * 26.0) * big;
                limb(hand, tip, 3.6 * big, ink);
                // plume
                let hc = c + vec2(lean, -42.0 * big);
                let plume = [hc + vec2(-2.0 * dir, -10.0) * big, hc + vec2(-12.0 * dir, -20.0) * big, hc + vec2(-1.0 * dir, -14.0) * big];
                ink_poly(&plume, 1.5 * big, ink, Some(C_RED), seed + 9);
                if slash_prog > 0.0 {
                    slash_arc(c + vec2(15.0 * dir, -28.0) * big, 30.0 * big, dir, slash_prog, with_alpha(C_GOLD, 0.85));
                }
            }
            if tier >= 1 {
                // helmet band
                draw_rectangle(c.x - 8.5 * big + lean, c.y - 48.5 * big, 17.0 * big, 3.2 * big, ink);
            }
        }
        UnitId::Ninja => {
            leg(-2.0, -14.0, leg_l.x * 1.15, leg_l.y);
            leg(2.0, -14.0, leg_r.x * 1.15, leg_r.y);
            limb(c + vec2(-1.0, -14.0) * big, c + vec2(dir * 3.0 * big + lean, -29.0 * big), 3.0 * big, ink);
            let tunic = [
                c + vec2(-7.0 * big + lean, -30.0 * big),
                c + vec2(6.0 * big + lean, -30.0 * big),
                c + vec2(7.5 * big, -13.0 * big),
                c + vec2(-7.5 * big, -13.0 * big),
            ];
            ink_poly(&tunic, lw, ink, Some(fill), seed + 4);
            // head with mask + headband
            let hc = c + vec2(dir * 3.0 * big + lean, -40.0 * big);
            head(hc, 8.8 * big, fill, 12);
            draw_rectangle(hc.x - 9.4 * big, hc.y - 4.2 * big, 18.8 * big, 3.6 * big, ink);
            // fluttering headband tails
            let flutter = (t * 14.0 + phase * 5.0).sin() * 3.5 * big;
            limb(hc + vec2(-9.0 * dir, -2.0) * big, hc + vec2(-20.0 * dir * big, 3.0 * big + flutter), 2.0 * big, C_RED);
            limb(hc + vec2(-9.0 * dir, -1.0) * big, hc + vec2(-18.0 * dir * big, -5.0 * big - flutter * 0.7), 2.0 * big, C_RED);
            // katana through all tiers (Storm Ninja gets twin flame blades)
            let hand = c + vec2(9.0 * big + lean, -26.0 * big);
            let k_ang: f32 = if swing > 0.18 { -2.0 } else if swing > 0.09 { 0.35 } else { -0.75 };
            let tip = hand + vec2(k_ang.cos() * 22.0 * dir, k_ang.sin() * 22.0) * big;
            limb(c + vec2(1.0 * big + lean, -28.0 * big), hand, 2.2 * big, ink);
            limb(hand, tip, 2.4 * big, ink);
            if tier >= 2 {
                // flame aura on Storm Ninja
                let fp = [c + vec2(-5.0, -52.0) * big, c + vec2(0.0, -66.0) * big, c + vec2(6.0, -52.0) * big];
                poly_fill(&fp, Color::new(0.98, 0.55, 0.15, 0.9));
                let fp2 = [c + vec2(-2.0, -52.0) * big, c + vec2(1.0, -60.0) * big, c + vec2(4.0, -52.0) * big];
                poly_fill(&fp2, Color::new(0.99, 0.85, 0.3, 0.95));
            }
            if slash_prog > 0.0 {
                let col = if tier >= 1 { Color::new(1.0, 0.55, 0.18, 0.9) } else { with_alpha(INK, 0.8) };
                slash_arc(c + vec2(12.0 * dir, -26.0) * big, 22.0 * big, dir, slash_prog, col);
            }
        }
        UnitId::Gunner => {
            leg(-2.0, -15.0, leg_l.x, leg_l.y);
            leg(2.0, -15.0, leg_r.x, leg_r.y);
            limb(c + vec2(0.0, -15.0) * big, c + vec2(lean, -30.0 * big), 3.2 * big, ink);
            let tunic = [
                c + vec2(-7.0 * big + lean, -30.0 * big),
                c + vec2(7.0 * big + lean, -30.0 * big),
                c + vec2(8.0 * big, -14.0 * big),
                c + vec2(-8.0 * big, -14.0 * big),
            ];
            ink_poly(&tunic, lw, ink, Some(fill), seed + 4);
            let hc = c + vec2(lean, -41.0 * big);
            head(hc, 9.0 * big, light, 14);
            // helmet dome
            let dome = [
                hc + vec2(-10.0, -2.0) * big,
                hc + vec2(-7.0, -10.5) * big,
                hc + vec2(7.0, -10.5) * big,
                hc + vec2(10.0, -2.0) * big,
            ];
            ink_poly(&dome, lw, ink, Some(if tier >= 2 { C_GOLD_DARK } else { fill }), seed + 15);
            // gun with kickback recoil
            let recoil = if swing > 0.12 { -3.8 * dir * big } else { 0.0 };
            let bx = c + vec2(2.0 * dir * big + lean + recoil, -27.0 * big);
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
            // rotating wheel
            let wc = c + vec2(0.0, -11.0) * big;
            filled_circle(wc, 10.5 * big, fill, seed + 8);
            ink_circle(wc, 10.5 * big, lw, ink, seed + 9);
            let wheel_ang = (pose.walk_dist / 10.5) * dir;
            for k in 0..4 {
                let a = wheel_ang + k as f32 * std::f32::consts::FRAC_PI_2;
                draw_line(
                    wc.x,
                    wc.y,
                    wc.x + a.cos() * 9.0 * big,
                    wc.y + a.sin() * 9.0 * big,
                    1.6 * big,
                    with_alpha(ink, 0.65),
                );
            }
            draw_circle(wc.x, wc.y, 2.6 * big, ink);
            // barrel recoil on firing
            let recoil = if swing > 0.10 { -5.0 * dir * big } else { 0.0 };
            if tier == 0 {
                let b0 = c + vec2(-8.0 * dir * big + recoil, -22.0 * big);
                let b1 = c + vec2(26.0 * dir * big + recoil, -30.0 * big);
                limb(b0, b1, 9.0 * big, ink);
                limb(b0 + vec2(2.0 * dir, -3.0) * big, b1 + vec2(-2.0 * dir, -3.0) * big, 3.0 * big, tint(fill, 0.4));
                draw_circle(b1.x, b1.y, 6.2 * big, ink);
            } else {
                // mortar: fat tube leaning up with bold outer outline
                let base = c + vec2(recoil * 0.4, -14.0 * big);
                let top = c + vec2((if tier >= 2 { 16.0 } else { 12.0 }) * dir * big + recoil, -46.0 * big);
                let tube_w = (if tier >= 2 { 15.0 } else { 13.0 }) * big;
                limb(base, top, tube_w + 4.0 * big, ink);
                limb(base, top, tube_w, if enemy { fill } else { Color::new(0.76, 0.76, 0.80, 1.0) });
                draw_circle(base.x, base.y, 8.0 * big, ink);
                draw_circle(top.x, top.y, (if tier >= 2 { 8.5 } else { 7.5 }) * big, ink);
                draw_circle(top.x, top.y, (if tier >= 2 { 5.2 } else { 4.5 }) * big, Color::new(0.22, 0.22, 0.26, 1.0));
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
            // asymmetric wing flap
            let wc = c + vec2(-4.0 * dir, -34.0) * big;
            let raw_f = (t * 9.5 + phase * 6.0).sin();
            let fl = if raw_f < 0.0 { raw_f * 10.0 } else { raw_f * 5.0 };
            let spread = if tier >= 2 { 26.0 } else if tier == 1 { 22.0 } else { 17.0 };
            let w1 = [wc, wc + vec2(-spread * dir, -16.0 + fl) * big, wc + vec2(-spread * 0.55 * dir, 2.0 + fl * 0.3) * big];
            let w2 = [wc, wc + vec2(-spread * dir, 4.0 - fl * 0.5) * big, wc + vec2(-spread * 0.5 * dir, 12.0) * big];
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
            // stomping legs
            limb(c + vec2(-8.0, -12.0) * big, c + vec2(-10.0 + stride * 6.0, -(stride.max(0.0)) * 2.5) * big, 7.0 * big, ink);
            limb(c + vec2(8.0, -12.0) * big, c + vec2(10.0 - stride * 6.0, -((-stride).max(0.0)) * 2.5) * big, 7.0 * big, ink);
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
            leg(-3.0, -10.0, leg_l.x * 1.1, leg_l.y);
            leg(3.0, -10.0, leg_r.x * 1.1, leg_r.y);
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
/// to fit cleanly inside the cell (accounting for class height/width and tier accessories).
pub fn unit_portrait(id: UnitId, level: u8, enemy: bool, cell: Rect, t: f32, dimmed: bool) {
    let tier = crate::data::units::tier_index(level.max(1));
    let fit = match (id, tier) {
        (UnitId::Golem, 2) => 1.72,
        (UnitId::Golem, _) => 1.56,
        (UnitId::Wizard, 2) => 1.32,
        (UnitId::Wizard, _) => 1.24,
        (UnitId::Angel, 2) => 1.28,
        (UnitId::Angel, _) => 1.20,
        (UnitId::Goblin, 2) => 1.28,
        (UnitId::Goblin, _) => 1.22,
        (UnitId::Cannon, _) => 1.16,
        (UnitId::Ninja, 2) => 1.16,
        _ => 1.06,
    };
    let scale = (cell.h / 74.0) / fit;
    let feet = vec2(cell.center().0, cell.bottom() - cell.h * 0.12);
    let flying = crate::data::units::flying_at(id, level.max(1));
    unit_doodle(id, tier, enemy, feet, scale, t, id.index() as f32, 0.0, false, flying, DoodlePose { in_ui: true, ..Default::default() });
    if dimmed {
        draw_rectangle(cell.x, cell.y, cell.w, cell.h, with_alpha(PAPER, 0.62));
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
