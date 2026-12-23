//! Hand-drawn primitives: jittered ink strokes, paper background, outlined text.

use macroquad::prelude::*;

use super::theme::*;
use crate::app::ui::Rect;

#[inline]
pub fn hash01(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(2654435761).wrapping_add(0x9E3779B9);
    x ^= x >> 15;
    x = x.wrapping_mul(2246822519);
    x ^= x >> 13;
    x = x.wrapping_mul(3266489917);
    x ^= x >> 16;
    (x & 0xFFFFFF) as f32 / 16777216.0
}

pub fn jit(seed: u32, amp: f32) -> f32 {
    (hash01(seed) - 0.5) * 2.0 * amp
}

/// Quantized 7 FPS seed offset for subtle hand-drawn "line boil".
#[inline]
pub fn boil_seed(t: f32, base: u32) -> u32 {
    base.wrapping_add(((t.max(0.0) * 7.0) as u32).wrapping_mul(193))
}

/// Tapered curved crescent smear for melee attack strikes.
pub fn slash_arc(center: Vec2, radius: f32, dir: f32, progress: f32, col: Color) {
    let segs = 7;
    let start = if dir >= 0.0 { -1.25 } else { std::f32::consts::PI - 1.25 };
    let sweep = 2.1 * progress.clamp(0.0, 1.0);
    for i in 0..segs {
        let f0 = i as f32 / segs as f32;
        let f1 = (i + 1) as f32 / segs as f32;
        let a0 = start + sweep * f0 * dir;
        let a1 = start + sweep * f1 * dir;
        let p0 = center + vec2(a0.cos(), a0.sin()) * radius;
        let p1 = center + vec2(a1.cos(), a1.sin()) * radius;
        let w = (1.0 - (f0 - 0.55).abs() * 1.6).max(0.15) * 7.0;
        draw_line(p0.x, p0.y, p1.x, p1.y, w, col);
    }
}

/// Comic starburst polygon for heavy impacts and muzzle flashes.
pub fn starburst(center: Vec2, r_inner: f32, r_outer: f32, spikes: usize, fill: Color, outline: Color, seed: u32) {
    if spikes < 3 {
        return;
    }
    let mut pts = Vec::with_capacity(spikes * 2);
    for i in 0..(spikes * 2) {
        let a = i as f32 / (spikes * 2) as f32 * std::f32::consts::TAU;
        let r = if i % 2 == 0 {
            r_outer + jit(seed.wrapping_add(i as u32 * 17), r_outer * 0.12)
        } else {
            r_inner + jit(seed.wrapping_add(i as u32 * 23), r_inner * 0.08)
        };
        pts.push(center + vec2(a.cos(), a.sin()) * r);
    }
    ink_poly(&pts, 1.6, outline, Some(fill), seed);
}

/// Subtle diagonal crayon hatching strokes inside a rectangle.
pub fn crayon_hatch(r: Rect, col: Color, seed: u32) {
    let step = 8.0;
    let mut x = r.x;
    let mut k = 0u32;
    while x < r.right() + r.h {
        let x0 = x.clamp(r.x, r.right());
        let y0 = (r.y + (x - x0)).clamp(r.y, r.bottom());
        let x1 = (x - r.h).clamp(r.x, r.right());
        let y1 = (r.y + (x - x1)).clamp(r.y, r.bottom());
        if (x1 - x0).hypot(y1 - y0) > 4.0 {
            draw_line(x0, y0, x1, y1, 1.2, with_alpha(col, 0.16 + hash01(seed.wrapping_add(k)) * 0.08));
        }
        x += step;
        k += 1;
    }
}

pub fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
}

/// A line with round caps.
pub fn limb(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
    draw_circle(a.x, a.y, w * 0.5, c);
    draw_circle(b.x, b.y, w * 0.5, c);
}

/// Slightly wobbly ink stroke between two points. `seed` keeps the wobble stable
/// across frames so the drawing does not shimmer.
pub fn ink_stroke(a: Vec2, b: Vec2, w: f32, c: Color, seed: u32) {
    let d = b - a;
    let len = d.length().max(1.0);
    let n = d / len;
    let perp = vec2(-n.y, n.x);
    let wob = (jit(seed, 1.0) * 1.3).min(len * 0.05);
    let mid = a + d * 0.5 + perp * wob;
    draw_line(a.x, a.y, mid.x, mid.y, w, c);
    draw_line(mid.x, mid.y, b.x, b.y, w, c);
    draw_circle(a.x, a.y, w * 0.5, c);
    draw_circle(b.x, b.y, w * 0.5, c);
}

/// Wobbly rectangle outline (no fill).
pub fn ink_rect(r: Rect, w: f32, c: Color, seed: u32) {
    let p0 = vec2(r.x, r.y);
    let p1 = vec2(r.right(), r.y);
    let p2 = vec2(r.right(), r.bottom());
    let p3 = vec2(r.x, r.bottom());
    ink_stroke(p0, p1, w, c, seed);
    ink_stroke(p1, p2, w, c, seed.wrapping_add(17));
    ink_stroke(p2, p3, w, c, seed.wrapping_add(31));
    ink_stroke(p3, p0, w, c, seed.wrapping_add(47));
}

/// Filled box with a wobbly ink border — the workhorse for buttons and cards.
pub fn ink_box(r: Rect, fill: Color, outline: Color, w: f32, seed: u32) {
    draw_rectangle(r.x, r.y, r.w, r.h, fill);
    ink_rect(r, w, outline, seed);
}

/// Wobbly circle outline built from a polygon.
pub fn ink_circle(c: Vec2, radius: f32, w: f32, col: Color, seed: u32) {
    let n = 14;
    let mut prev = Vec2::ZERO;
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let rr = radius + jit(seed.wrapping_add(i as u32 * 13), radius * 0.045);
        let p = c + vec2(a.cos(), a.sin()) * rr;
        if i > 0 {
            draw_line(prev.x, prev.y, p.x, p.y, w, col);
        }
        prev = p;
    }
}

pub fn filled_circle(c: Vec2, radius: f32, col: Color, seed: u32) {
    draw_circle(c.x, c.y, radius, col);
    // A couple of stray ink flecks around the rim sell the pen-drawn look.
    for i in 0..5 {
        let a = hash01(seed.wrapping_add(i * 7)) * std::f32::consts::TAU;
        let rr = radius * (0.98 + hash01(seed.wrapping_add(i * 11 + 3)) * 0.06);
        draw_circle(c.x + a.cos() * rr, c.y + a.sin() * rr, 1.1, col);
    }
}

/// Filled polygon (fan triangulation with winding correction so it never vanishes).
pub fn poly_fill(points: &[Vec2], col: Color) {
    if points.len() < 3 {
        return;
    }
    let mut area = 0.0;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        area += a.x * b.y - b.x * a.y;
    }
    let ccw = area < 0.0; // screen space has y down: negative area = counter-clockwise
    for i in 1..points.len() - 1 {
        let (p1, p2) = if ccw { (points[i], points[i + 1]) } else { (points[i + 1], points[i]) };
        draw_triangle(points[0], p1, p2, col);
    }
}

pub fn ink_poly(points: &[Vec2], w: f32, col: Color, fill: Option<Color>, seed: u32) {
    if let Some(f) = fill {
        poly_fill(points, f);
    }
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        ink_stroke(a, b, w, col, seed.wrapping_add(i as u32 * 29));
    }
}

// ---------------------------------------------------------------- text

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub fn text_w(s: &str, size: f32) -> f32 {
    measure_text(s, None, size as u16, 1.0).width
}

pub fn text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_text(s, x, y, size, col);
}

/// Text anchored at (x, y) with an alignment and an optional soft paper halo for
/// readability over busy drawings.
pub fn label(s: &str, x: f32, y: f32, size: f32, col: Color, align: Align, halo: bool) {
    let w = text_w(s, size);
    let dx = match align {
        Align::Left => x,
        Align::Center => x - w * 0.5,
        Align::Right => x - w,
    };
    if halo {
        for (ox, oy) in [(-1.6, 0.0), (1.6, 0.0), (0.0, -1.6), (0.0, 1.6)] {
            draw_text(s, dx + ox, y + oy, size, with_alpha(PAPER, 0.85));
        }
    }
    draw_text(s, dx, y, size, col);
}

pub fn label_mid(s: &str, cx: f32, cy: f32, size: f32, col: Color) {
    // Vertically center using the measured text height.
    let m = measure_text(s, None, size as u16, 1.0);
    draw_text(s, cx - m.width * 0.5, cy + m.height * 0.36, size, col);
}

pub fn wrap_label(s: &str, x: f32, y: f32, size: f32, col: Color, max_w: f32, line_h: f32) -> f32 {
    let mut cy = y;
    for raw in s.split('\n') {
        let mut line_s = String::new();
        for word in raw.split_whitespace() {
            let candidate = if line_s.is_empty() { word.to_string() } else { format!("{} {}", line_s, word) };
            if text_w(&candidate, size) > max_w && !line_s.is_empty() {
                draw_text(&line_s, x, cy, size, col);
                cy += line_h;
                line_s = word.to_string();
            } else {
                line_s = candidate;
            }
        }
        if !line_s.is_empty() {
            draw_text(&line_s, x, cy, size, col);
            cy += line_h;
        }
    }
    cy
}

// ---------------------------------------------------------------- paper

/// Notebook page: warm paper, blue grid, deckle edge and a soft drop shadow.
pub fn paper_page() {
    let (w, h) = (super::theme::vw(), super::theme::vh());
    draw_rectangle(0.0, h, w, 26.0, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(0.0, 0.0, w, h, PAPER);
    // grid
    let mut x = 32.0;
    while x < w {
        draw_line(x, 0.0, x, h, 1.0, GRID);
        x += 32.0;
    }
    let mut y = 40.0;
    while y < h {
        draw_line(0.0, y, w, y, 1.0, GRID);
        y += 32.0;
    }
    // red margin line
    draw_line(58.0, 0.0, 58.0, h, 1.6, with_alpha(C_RED, 0.35));
    // border
    ink_rect(Rect::new(6.0, 6.0, w - 12.0, h - 12.0), 3.0, with_alpha(INK, 0.55), 991);
    // corner doodles
    draw_circle(24.0, 24.0, 4.0, with_alpha(INK, 0.35));
    draw_circle(w - 24.0, 24.0, 4.0, with_alpha(INK, 0.35));
    draw_circle(24.0, h - 24.0, 4.0, with_alpha(INK, 0.35));
    draw_circle(w - 24.0, h - 24.0, 4.0, with_alpha(INK, 0.35));
}

/// Simple gold coin icon.
pub fn coin(c: Vec2, r: f32) {
    draw_circle(c.x, c.y, r, C_GOLD_DARK);
    draw_circle(c.x, c.y, r * 0.86, C_GOLD);
    draw_circle(c.x - r * 0.25, c.y - r * 0.28, r * 0.28, with_alpha(Color::new(1.0, 0.95, 0.6, 1.0), 0.85));
    ink_circle(c, r, r * 0.16, C_GOLD_DARK, 7);
}

/// Simple gem icon.
pub fn gem(c: Vec2, r: f32) {
    let p = [
        vec2(c.x, c.y - r),
        vec2(c.x + r * 0.86, c.y - r * 0.15),
        vec2(c.x + r * 0.5, c.y + r),
        vec2(c.x - r * 0.5, c.y + r),
        vec2(c.x - r * 0.86, c.y - r * 0.15),
    ];
    ink_poly(&p, r * 0.14, C_GEM_DARK, Some(C_GEM), 11);
    draw_triangle(
        vec2(c.x, c.y - r * 0.9),
        vec2(c.x + r * 0.5, c.y - r * 0.15),
        vec2(c.x, c.y + r * 0.25),
        with_alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.35),
    );
}

pub fn lock_icon(c: Vec2, r: f32, col: Color) {
    draw_rectangle(c.x - r * 0.7, c.y - r * 0.1, r * 1.4, r * 1.1, col);
    ink_circle(vec2(c.x, c.y - r * 0.2), r * 0.45, r * 0.26, col, 5);
    draw_circle(c.x, c.y + r * 0.35, r * 0.18, PAPER_CARD);
}

/// A chunky outlined button. Returns true when clicked. `enabled=false` greys it out.
pub fn button(ui: &crate::app::ui::Ui, r: Rect, text_s: &str, fill: Color, hover_fill: Color, enabled: bool, seed: u32) -> bool {
    let hover = enabled && ui.hover(r);
    let press = hover && ui.down;
    let rr = if press { r.inset(2.0) } else { r };
    if !enabled {
        ink_box(rr, PAPER_DIM, INK_FAINT, 2.4, seed);
        label_mid(text_s, rr.center().0, rr.center().1, 24.0, INK_FAINT);
    } else {
        // drop shadow
        draw_rectangle(rr.x + 4.0, rr.y + 5.0, rr.w, rr.h, with_alpha(INK, 0.22));
        ink_box(rr, if hover { hover_fill } else { fill }, INK, 3.2, seed);
        label_mid(text_s, rr.center().0, rr.center().1, 24.0, INK);
    }
    enabled && ui.click(r)
}
