//! Battlefield rendering: page, ground, the two doodle castles, units, projectiles,
//! the tower bow, particles and floating numbers.

use macroquad::prelude::*;

use crate::data::units::{def, tier, UnitId};
use crate::sim::{
    Team, BOW_ARROW_SPEED, BOW_GRAVITY, BOW_H, BOW_X, ENEMY_TOWER_X, GROUND_Y, PLAYER_TOWER_X,
    TOWER_HALF_W,
};

use super::icons::unit_doodle;
use super::sketch::*;
use super::theme::*;
use crate::app::battle::{BattleSession, Particle};
use crate::app::ui::{Rect, Ui};

pub fn draw_battlefield(sess: &BattleSession, ui: &Ui, shake_enabled: bool) {
    let _ = ui;
    let b = &sess.battle;
    let t = b.time;
    let shake = if shake_enabled { sess.fx.shake } else { 0.0 };
    let off = vec2((t * 91.0).sin() * shake, (t * 73.0).cos() * shake * 0.8);

    paper_page();

    // ---- ground
    draw_rectangle(40.0, GROUND_Y + 16.0, W - 80.0, 64.0, Color::new(0.80, 0.86, 0.68, 0.55));
    draw_line(40.0, GROUND_Y + 16.0, W - 40.0, GROUND_Y + 16.0, 3.2, INK);
    for i in 0..40 {
        let x = 52.0 + i as f32 * 30.0 + jit(i * 7 + 3, 6.0);
        let l = 6.0 + hash01(i * 13 + 5) * 7.0;
        draw_line(x, GROUND_Y + 40.0 + jit(i * 3, 5.0), x + l, GROUND_Y + 32.0, 2.0, Color::new(0.36, 0.50, 0.28, 0.8));
    }
    // little doodle hills far behind
    for i in 0..7 {
        let hx = 120.0 + i as f32 * 175.0 + jit(i * 5 + 1, 20.0);
        ink_stroke(vec2(hx - 50.0, 96.0), vec2(hx, 70.0 + jit(i * 3, 10.0)), 1.6, with_alpha(INK_FAINT, 0.35), 300 + i as u32);
        ink_stroke(vec2(hx, 70.0 + jit(i * 3, 10.0)), vec2(hx + 50.0, 96.0), 1.6, with_alpha(INK_FAINT, 0.35), 320 + i as u32);
    }

    // ---- castles
    draw_castle(PLAYER_TOWER_X + off.x, false, b.tower_hp(Team::Player) / b.tower_max_hp(Team::Player), t);
    draw_castle(ENEMY_TOWER_X + off.x, true, b.tower_hp(Team::Enemy) / b.tower_max_hp(Team::Enemy), t);

    // ---- aim guide (behind units)
    draw_aim_guide(sess);

    // ---- units, back rows first
    let mut order: Vec<usize> = (0..b.units.len()).collect();
    order.sort_by(|&i, &j| {
        let a = &b.units[i];
        let c = &b.units[j];
        (a.flying, a.lane, a.x).partial_cmp(&(c.flying, c.lane, c.x)).unwrap_or(std::cmp::Ordering::Equal)
    });
    for i in order {
        let u = &b.units[i];
        let feet = vec2(u.x + off.x, lane_screen_y(u.lane) + off.y);
        let s = 1.0;
        // Flying units hover over a ground shadow with wind wisps, so they read as airborne.
        if u.flying {
            draw_ellipse(feet.x, feet.y + 5.0, 14.0, 4.5, 0.0, with_alpha(INK, 0.22));
            for k in 0..2 {
                let wob = (t * 3.0 + k as f32 * 1.7 + u.id as f32).sin() * 6.0;
                draw_line(
                    feet.x - 12.0 + wob,
                    feet.y + 11.0 + k as f32 * 4.0,
                    feet.x + 10.0 + wob,
                    feet.y + 11.0 + k as f32 * 4.0,
                    1.6,
                    with_alpha(INK_FAINT, 0.4),
                );
            }
        }
        let lift = if u.flying { 18.0 } else { 0.0 };
        if u.hit_flash > 0.0 {
            // brief white flash behind the unit
            draw_circle(feet.x, feet.y - 26.0 - lift, 20.0, Color::new(1.0, 1.0, 1.0, 0.35));
        }
        unit_doodle(u.kind, u.tier as usize, u.team == Team::Enemy, feet, s, t, (u.id as f32) * 0.37, u.swing, u.team == Team::Enemy, u.flying);
        // hp bar when hurt
        let bw = 26.0;
        let bx = feet.x - bw * 0.5;
        let by = feet.y - 64.0 - lift;
        if u.hp < u.max_hp - 0.5 {
            let frac = (u.hp / u.max_hp).clamp(0.0, 1.0);
            draw_rectangle(bx - 1.0, by - 1.0, bw + 2.0, 6.0, with_alpha(PAPER, 0.9));
            draw_rectangle(bx, by, bw * frac, 4.0, if u.team == Team::Player { C_GREEN } else { C_RED });
        }
        // status markers above the head: flames while burning, ice flakes while chilled
        if u.burn_t > 0.0 {
            for k in 0..3 {
                let ph = t * 9.0 + k as f32 * 1.3 + u.id as f32;
                let fx = bx + 6.0 + k as f32 * 7.0 + (ph * 0.7).cos() * 1.5;
                let fy = by - 8.0 - ((ph.sin() + 1.0) * 2.0) - k as f32 * 1.5;
                draw_circle(fx, fy, 3.2 - k as f32 * 0.5, if k == 0 { Color::new(1.0, 0.55, 0.15, 0.95) } else { Color::new(1.0, 0.82, 0.3, 0.9) });
            }
        }
        if u.chill_t > 0.0 {
            let center = vec2(bx + bw + 8.0, by - 2.0);
            draw_circle(center.x, center.y, 7.0, Color::new(0.55, 0.85, 1.0, 0.35));
            for k in 0..3 {
                let a = k as f32 * std::f32::consts::PI / 3.0 + 0.4;
                draw_line(
                    center.x - a.cos() * 6.0,
                    center.y - a.sin() * 6.0,
                    center.x + a.cos() * 6.0,
                    center.y + a.sin() * 6.0,
                    1.8,
                    Color::new(0.25, 0.55, 0.95, 0.95),
                );
            }
        }
    }

    // ---- shots
    for s in b.shots.iter() {
        let p = vec2(s.x + off.x, GROUND_Y - s.h + off.y);
        let col = if s.team == Team::Player { INK } else { Color::new(0.75, 0.2, 0.25, 1.0) };
        match s.kind {
            crate::sim::ShotKind::Bullet => {
                if s.effect.is_some() {
                    // potion flask (burning acid)
                    draw_circle(p.x, p.y, 6.5, Color::new(0.42, 0.78, 0.3, 1.0));
                    ink_circle(p, 6.5, 1.8, INK, 940);
                    draw_rectangle(p.x - 2.2, p.y - 11.0, 4.4, 4.5, Color::new(0.78, 0.58, 0.32, 1.0));
                    draw_circle(p.x - 2.0, p.y - 2.0, 1.9, Color::new(1.0, 1.0, 1.0, 0.7));
                } else {
                    draw_line(p.x - 10.0, p.y, p.x, p.y, 3.0, col);
                }
            }
            crate::sim::ShotKind::Orb => {
                use crate::data::units::Effect;
                let (core, glow) = match s.effect {
                    Effect::Chill { .. } => (Color::new(0.62, 0.88, 1.0, 1.0), Color::new(0.7, 0.92, 1.0, 0.4)),
                    Effect::Knock { .. } => (Color::new(0.97, 0.98, 1.0, 1.0), Color::new(0.88, 0.93, 1.0, 0.45)),
                    _ => (col, with_alpha(col, 0.25)),
                };
                draw_circle(p.x, p.y, 12.0, glow);
                draw_circle(p.x, p.y, 6.5, core);
                ink_circle(p, 6.5, 1.6, INK, 941);
                match s.effect {
                    Effect::Chill { .. } => {
                        // ice shards around the core
                        for k in 0..4 {
                            let a = k as f32 * 1.571 + 0.35;
                            draw_line(p.x + a.cos() * 7.0, p.y + a.sin() * 7.0, p.x + a.cos() * 12.0, p.y + a.sin() * 12.0, 1.8, Color::new(0.8, 0.95, 1.0, 0.95));
                        }
                    }
                    Effect::Knock { .. } => {
                        // wind swirl
                        let a = t * 12.0;
                        for k in 0..2 {
                            let r = 11.0 + k as f32 * 4.0;
                            let a0 = a + k as f32 * 1.6;
                            for seg in 0..4 {
                                let a1 = a0 + seg as f32 * 0.45;
                                let a2 = a1 + 0.45;
                                draw_line(p.x + a1.cos() * r, p.y + a1.sin() * r, p.x + a2.cos() * r, p.y + a2.sin() * r, 1.8, with_alpha(Color::new(0.9, 0.94, 1.0, 1.0), 0.75));
                            }
                        }
                    }
                    _ => {}
                }
            }
            crate::sim::ShotKind::Shell => {
                draw_circle(p.x, p.y, 7.0, col);
                draw_circle(p.x - 2.0, p.y - 2.0, 2.2, with_alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.6));
                // fuse spark
                draw_circle(p.x + 5.0, p.y - 6.0, 2.0 + (t * 20.0).sin().abs() * 1.5, C_GOLD);
            }
            crate::sim::ShotKind::Bomb => {
                // lobbed bomb: fat black ball with a lit fuse
                draw_circle(p.x, p.y, 10.5, Color::new(0.17, 0.17, 0.21, 1.0));
                ink_circle(p, 10.5, 2.0, INK, 942);
                draw_circle(p.x - 3.4, p.y - 3.4, 2.8, Color::new(1.0, 1.0, 1.0, 0.45));
                let swing = (s.t * 9.0 + s.id as f32).sin() * 5.0;
                draw_line(p.x + 3.0, p.y - 8.0, p.x + 8.0 + swing, p.y - 17.0, 2.0, Color::new(0.6, 0.45, 0.28, 1.0));
                draw_circle(p.x + 8.0 + swing, p.y - 17.0, 2.4 + (t * 24.0).sin().abs() * 1.8, C_GOLD);
            }
            crate::sim::ShotKind::Meteor => {
                // fireball dropping from the sky with a blazing tail
                let m = vec2(s.dir * 120.0, 430.0).normalize();
                for k in 0..3 {
                    let q = p - m * (18.0 + k as f32 * 14.0);
                    let rad = 13.0 - k as f32 * 3.0;
                    draw_circle(q.x, q.y, rad, Color::new(1.0, 0.42 - k as f32 * 0.08, 0.12, 0.55 - k as f32 * 0.12));
                }
                draw_circle(p.x, p.y, 15.0, Color::new(1.0, 0.5, 0.16, 0.95));
                draw_circle(p.x, p.y, 9.0, Color::new(1.0, 0.86, 0.42, 1.0));
                ink_circle(p, 15.0, 2.2, Color::new(0.48, 0.14, 0.06, 1.0), 943);
            }
            crate::sim::ShotKind::Scythe => {
                // spinning crescent blade with a motion streak
                let ang = s.t * 17.0;
                let r = 14.0;
                for k in 0..2 {
                    let a0 = ang + k as f32 * std::f32::consts::PI;
                    let hub = p + vec2(a0.cos(), a0.sin()) * (r * 0.55);
                    let tip = p + vec2((a0 + 0.5).cos(), (a0 + 0.5).sin()) * r;
                    draw_line(hub.x, hub.y, tip.x, tip.y, 4.0, Color::new(0.86, 0.88, 0.94, 1.0));
                    ink_stroke(hub, tip, 1.4, INK, 944 + k);
                }
                draw_circle(p.x, p.y, 3.2, INK);
                for k in 0..3 {
                    let ox = p.x - s.dir * (10.0 + k as f32 * 7.0);
                    draw_line(ox, p.y - 5.0 + k as f32 * 5.0, ox - s.dir * 6.0, p.y - 5.0 + k as f32 * 5.0, 1.4, with_alpha(INK_FAINT, 0.5));
                }
            }
        }
    }

    // ---- arrows
    for a in b.arrows.iter() {
        let p = vec2(a.x + off.x, GROUND_Y - a.h + off.y);
        let ang = (-a.vh).atan2(a.vx);
        let dir = vec2(ang.cos(), ang.sin());
        let tail = p - dir * 18.0;
        draw_line(tail.x, tail.y, p.x, p.y, 2.6, INK);
        // head
        let n = vec2(-dir.y, dir.x);
        let head = p + dir * 6.0;
        poly_fill(&[head, p + n * 5.0 - dir * 2.0, p - n * 5.0 - dir * 2.0], INK);
        // fletching
        draw_line(tail.x, tail.y, tail.x - n.x * 4.0 + dir.x * 2.0, tail.y - n.y * 4.0 + dir.y * 2.0, 2.0, C_RED);
        draw_line(tail.x, tail.y, tail.x + n.x * 4.0 + dir.x * 2.0, tail.y + n.y * 4.0 + dir.y * 2.0, 2.0, C_RED);
    }

    // ---- bow on the player's tower
    draw_bow(sess, off, t);

    // ---- particles
    for p in sess.fx.particles.iter() {
        let a = (p.life / p.max_life).clamp(0.0, 1.0);
        match p.kind {
            2 => {
                draw_circle(p.x, p.y, p.size * (1.4 - a * 0.8), Color::new(p.color[0], p.color[1], p.color[2], 0.25 * a));
            }
            _ => {
                draw_circle(p.x, p.y, p.size * (0.5 + a * 0.7), Color::new(p.color[0], p.color[1], p.color[2], a));
            }
        }
    }

    // ---- floating text
    for f in sess.fx.floats.iter() {
        let a = (f.life / f.max_life).clamp(0.0, 1.0);
        let w = text_w(&f.text, f.size);
        let x = f.x - w * 0.5;
        for (ox, oy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
            draw_text(&f.text, x + ox, f.y + oy, f.size, Color::new(1.0, 0.98, 0.92, 0.8 * a));
        }
        draw_text(&f.text, x, f.y, f.size, Color::new(f.color[0], f.color[1], f.color[2], a));
    }

    // ---- banner (statue upgraded / frenzy)
    if let Some((msg, tt)) = &sess.fx.banner {
        let a = (tt / 0.35).clamp(0.0, 1.0).min(1.0);
        let bw = text_w(msg, 34.0) + 64.0;
        let r = Rect::new((W - bw) * 0.5, 150.0, bw, 56.0);
        draw_rectangle(r.x + 4.0, r.y + 5.0, r.w, r.h, with_alpha(INK, 0.25));
        ink_box(r, with_alpha(PAPER_CARD, a), with_alpha(INK, a), 3.0, 1337);
        label_mid(msg, W * 0.5, 178.0, 30.0, with_alpha(C_RED_DARK, a));
    }

    // ---- screen flash
    if sess.fx.flash > 0.0 {
        let c = sess.fx.flash_color;
        draw_rectangle(0.0, 0.0, W, H, Color::new(c[0], c[1], c[2], sess.fx.flash * 0.35));
    }
}

fn draw_castle(cx: f32, enemy: bool, hp_frac: f32, t: f32) {
    let gy = GROUND_Y + 18.0;
    let w = TOWER_HALF_W * 2.0 + 8.0;
    let top = gy - 210.0;
    let x0 = cx - w * 0.5;
    let ink = INK;
    let body = if enemy { Color::new(0.72, 0.47, 0.80, 1.0) } else { PAPER_CARD };
    let band = if enemy { Color::new(0.93, 0.52, 0.25, 1.0) } else { PAPER_DIM };
    let roof = if enemy { Color::new(0.85, 0.28, 0.32, 1.0) } else { Color::new(0.80, 0.82, 0.86, 1.0) };

    // shadow
    draw_rectangle(x0 + 6.0, gy - 6.0, w, 14.0, with_alpha(INK, 0.16));
    // keep
    draw_rectangle(x0, top, w, gy - top, body);
    ink_rect(Rect::new(x0, top, w, gy - top), 3.4, ink, if enemy { 501 } else { 502 });
    // stone courses
    for k in 0..4 {
        let y = top + 34.0 + k as f32 * 40.0;
        draw_line(x0 + 6.0, y, x0 + w - 6.0, y, 1.4, with_alpha(ink, 0.18));
        for j in 0..2 {
            let x = x0 + 20.0 + j as f32 * 26.0 + (k % 2) as f32 * 12.0;
            draw_line(x, y, x, y + 24.0, 1.4, with_alpha(ink, 0.14));
        }
    }
    // crenellations
    let merlons = 5;
    let mw = w / (merlons as f32 * 2.0 - 1.0);
    for k in 0..merlons {
        let mx = x0 + k as f32 * mw * 2.0;
        draw_rectangle(mx, top - 16.0, mw, 16.0, body);
        ink_rect(Rect::new(mx, top - 16.0, mw, 16.0), 2.6, ink, 520 + k as u32 + if enemy { 10 } else { 0 });
    }
    // band
    draw_rectangle(x0 + 2.0, top + 52.0, w - 4.0, 14.0, band);
    // door
    let door_w = 30.0;
    let door = Rect::new(cx - door_w * 0.5, gy - 58.0, door_w, 58.0);
    draw_rectangle(door.x, door.y + 10.0, door.w, door.h - 10.0, if enemy { Color::new(0.3, 0.16, 0.34, 1.0) } else { Color::new(0.22, 0.2, 0.2, 1.0) });
    draw_circle(cx, door.y + 12.0, door_w * 0.5, if enemy { Color::new(0.3, 0.16, 0.34, 1.0) } else { Color::new(0.22, 0.2, 0.2, 1.0) });
    ink_stroke(vec2(door.x, gy), vec2(door.x, door.y + 12.0), 2.6, ink, 540);
    ink_stroke(vec2(door.x + door.w, gy), vec2(door.x + door.w, door.y + 12.0), 2.6, ink, 541);
    // windows
    for k in 0..2 {
        let wx = x0 + 16.0 + k as f32 * 36.0;
        let wy = top + 78.0;
        draw_rectangle(wx, wy, 12.0, 20.0, if enemy { C_GOLD } else { Color::new(0.25, 0.25, 0.3, 1.0) });
        ink_rect(Rect::new(wx, wy, 12.0, 20.0), 1.8, ink, 550 + k as u32);
    }
    // roof / crown block on top (archer nest)
    let nest = Rect::new(cx - 28.0, top - 60.0, 56.0, 30.0);
    draw_rectangle(nest.x, nest.y, nest.w, nest.h, roof);
    ink_rect(nest, 2.8, ink, 560);
    draw_rectangle(nest.x - 4.0, nest.y - 10.0, nest.w + 8.0, 12.0, roof);
    ink_rect(Rect::new(nest.x - 4.0, nest.y - 10.0, nest.w + 8.0, 12.0), 2.8, ink, 561);
    // flag
    let pole_top = nest.y - 44.0;
    draw_line(cx - 14.0, nest.y - 10.0, cx - 14.0, pole_top, 2.6, ink);
    let wave = (t * 4.0).sin() * 3.0;
    let flag = if enemy {
        [vec2(cx - 14.0, pole_top), vec2(cx + 14.0, pole_top + 6.0 + wave), vec2(cx - 14.0, pole_top + 22.0)]
    } else {
        [vec2(cx - 14.0, pole_top), vec2(cx + 16.0, pole_top + 8.0 - wave), vec2(cx - 14.0, pole_top + 22.0)]
    };
    ink_poly(&flag, 2.2, ink, Some(if enemy { Color::new(0.95, 0.8, 0.2, 1.0) } else { Color::new(0.16, 0.16, 0.2, 1.0) }), 570);

    // cracks as the tower gets hurt
    if hp_frac < 0.75 {
        let n = if hp_frac < 0.35 { 5 } else if hp_frac < 0.55 { 3 } else { 2 };
        for k in 0..n {
            let seed = 600 + k as u32 * 7 + if enemy { 50 } else { 0 };
            let sx = x0 + 10.0 + hash01(seed) * (w - 20.0);
            let sy = top + 30.0 + hash01(seed + 1) * 100.0;
            let mid = vec2(sx + jit(seed + 2, 10.0), sy + 16.0 + hash01(seed + 3) * 10.0);
            let end = vec2(mid.x + jit(seed + 4, 12.0), mid.y + 14.0);
            draw_line(sx, sy, mid.x, mid.y, 2.2, with_alpha(ink, 0.75));
            draw_line(mid.x, mid.y, end.x, end.y, 2.2, with_alpha(ink, 0.75));
        }
    }

    // rubble when nearly destroyed
    if hp_frac < 0.3 {
        for k in 0..6 {
            let rx = cx + jit(k * 11 + 3, 46.0);
            let ry = gy - 4.0 - hash01(k as u32 * 5 + 9) * 10.0;
            draw_circle(rx, ry, 4.0 + hash01(k as u32) * 4.0, with_alpha(if enemy { roof } else { INK_SOFT }, 0.75));
        }
    }
}

fn draw_bow(sess: &BattleSession, off: Vec2, t: f32) {
    let b = &sess.battle;
    let pivot = vec2(BOW_X + off.x, GROUND_Y - BOW_H + off.y);
    let angle = if b.bow.manual { b.bow.angle_deg } else { b.bow.resolved_angle };
    let a = angle.to_radians();
    let dir = vec2(a.cos(), -a.sin());
    let n = vec2(-dir.y, dir.x);
    // bow limbs
    let limb_len = 22.0;
    let tip1 = pivot + dir * 4.0 + n * limb_len;
    let tip2 = pivot + dir * 4.0 - n * limb_len;
    let belly = pivot - dir * 12.0;
    ink_stroke(belly, tip1, 4.0, C_GOLD_DARK, 701);
    ink_stroke(belly, tip2, 4.0, C_GOLD_DARK, 702);
    // string
    draw_line(tip1.x, tip1.y, tip2.x, tip2.y, 1.2, with_alpha(INK, 0.7));
    // arrow on the string when loaded
    let loaded = b.bow.cd < b.bow.interval * 0.35;
    if loaded {
        let p1 = belly - dir * 2.0;
        let p2 = p1 + dir * 26.0;
        draw_line(p1.x, p1.y, p2.x, p2.y, 2.4, INK);
        poly_fill(&[p2 + dir * 6.0, p2 + n * 4.0, p2 - n * 4.0], INK);
    }
    // hub
    ink_circle(pivot, 5.0, 2.0, INK, 703);
    // auto-aim reticle
    if !b.bow.manual {
        if let Some(aim) = b.bow.aim_target {
            let p = vec2(aim.x + off.x, GROUND_Y - aim.h + off.y);
            let r = 15.0 + (t * 6.0).sin() * 1.5;
            ink_circle(p, r, 1.8, with_alpha(C_RED, 0.75), 710);
        }
    }
}

fn draw_aim_guide(sess: &BattleSession) {
    let b = &sess.battle;
    if !b.bow.manual || b.outcome().is_some() {
        return;
    }
    let a = b.bow.angle_deg.to_radians();
    let vx = BOW_ARROW_SPEED * a.cos();
    let vh = BOW_ARROW_SPEED * a.sin();
    let p0 = vec2(BOW_X, GROUND_Y - BOW_H);
    for i in 1..14 {
        let tt = i as f32 * 0.09;
        let x = p0.x + vx * tt;
        let h = (GROUND_Y - BOW_H) + vh * tt + 0.5 * BOW_GRAVITY * tt * tt;
        let y = GROUND_Y - (GROUND_Y - BOW_H + vh * tt - 0.5 * BOW_GRAVITY * tt * tt);
        let _ = h;
        if y > GROUND_Y + 10.0 || x > W - 60.0 {
            break;
        }
        draw_circle(x, y, 2.4 - i as f32 * 0.08, with_alpha(INK, 0.45 - i as f32 * 0.02));
    }
}

/// Mini preview of a tower for menus (stage select shows the enemy castle).
pub fn tower_preview(cx: f32, gy: f32, scale: f32, enemy: bool) {
    let w = (TOWER_HALF_W * 2.0 + 8.0) * scale;
    let h = 210.0 * scale;
    let x0 = cx - w * 0.5;
    let top = gy - h;
    let body = if enemy { Color::new(0.72, 0.47, 0.80, 1.0) } else { PAPER_CARD };
    draw_rectangle(x0, top, w, h, body);
    ink_rect(Rect::new(x0, top, w, h), 2.8, INK, 801);
    let mw = w / 9.0;
    for k in 0..5 {
        draw_rectangle(x0 + k as f32 * mw * 2.0, top - 14.0 * scale, mw, 14.0 * scale, body);
    }
    draw_rectangle(x0 + 3.0, top + 40.0 * scale, w - 6.0, 10.0 * scale, if enemy { Color::new(0.93, 0.52, 0.25, 1.0) } else { PAPER_DIM });
    draw_rectangle(cx - 14.0 * scale, gy - 44.0 * scale, 28.0 * scale, 44.0 * scale, INK);
    let _ = def(UnitId::Warrior);
    let _ = tier(UnitId::Warrior, 1);
}
