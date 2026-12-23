//! Visual theme: palette, typography and the fixed 1280x720 layout rectangles.

use macroquad::prelude::*;

use crate::data::units::{def, UnitId};
use crate::sim::{ENEMY_TOWER_X, GROUND_Y, PLAYER_TOWER_X};

use crate::app::ui::Rect;

pub const W: f32 = 1280.0;
pub const H: f32 = 720.0;

// ---------------------------------------------------------------- dynamic viewport
// The UI is authored for a 1280x720 canvas. Wide screens (phones 20:9, tablets in
// landscape) get extra logical width instead of black side bars, and the battle HUD
// stretches its layout to `vw()`. Narrower-than-16:9 screens get extra height.

use std::sync::atomic::{AtomicU32, Ordering};

static VIEW_W_BITS: AtomicU32 = AtomicU32::new(0);
static VIEW_H_BITS: AtomicU32 = AtomicU32::new(0);

/// Logical (design) viewport width for the current window.
pub fn vw() -> f32 {
    let b = VIEW_W_BITS.load(Ordering::Relaxed);
    if b == 0 { W } else { f32::from_bits(b) }
}

/// Logical (design) viewport height for the current window.
pub fn vh() -> f32 {
    let b = VIEW_H_BITS.load(Ordering::Relaxed);
    if b == 0 { H } else { f32::from_bits(b) }
}

/// Pick the logical viewport for a physical window of `sw` x `sh` pixels.
/// 16:9 or wider -> keep 720 high and widen; narrower -> keep 1280 wide and grow taller.
/// Both are capped so extreme aspect ratios fall back to paper margins, never dark bars.
pub fn viewport_for(sw: f32, sh: f32) -> (f32, f32) {
    let aspect = (sw / sh.max(1.0)).max(0.25);
    if aspect >= W / H {
        ((H * aspect).min(2560.0), H)
    } else {
        (W, (W / aspect).min(1180.0))
    }
}

/// Horizontal shift that keeps fixed-width 1280-based menu tables centred on wide screens.
pub fn menu_dx() -> f32 {
    ((vw() - W) * 0.5).max(0.0)
}

pub fn set_viewport(w: f32, h: f32) {
    VIEW_W_BITS.store(w.to_bits(), Ordering::Relaxed);
    VIEW_H_BITS.store(h.to_bits(), Ordering::Relaxed);
}

// ---------------------------------------------------------------- palette

pub const DESK: Color = Color::new(0.11, 0.11, 0.14, 1.0);
pub const PAPER: Color = Color::new(0.972, 0.949, 0.894, 1.0);
pub const PAPER_DIM: Color = Color::new(0.925, 0.898, 0.835, 1.0);
pub const PAPER_CARD: Color = Color::new(0.992, 0.976, 0.937, 1.0);
pub const GRID: Color = Color::new(0.78, 0.84, 0.90, 0.55);
pub const INK: Color = Color::new(0.098, 0.098, 0.125, 1.0);
pub const INK_SOFT: Color = Color::new(0.34, 0.33, 0.36, 1.0);
pub const INK_FAINT: Color = Color::new(0.62, 0.60, 0.57, 1.0);
pub const C_RED: Color = Color::new(0.82, 0.25, 0.20, 1.0);
pub const C_RED_DARK: Color = Color::new(0.55, 0.14, 0.12, 1.0);
pub const C_GOLD: Color = Color::new(0.93, 0.68, 0.12, 1.0);
pub const C_GOLD_DARK: Color = Color::new(0.62, 0.42, 0.05, 1.0);
pub const C_GEM: Color = Color::new(0.16, 0.68, 0.76, 1.0);
pub const C_GEM_DARK: Color = Color::new(0.08, 0.40, 0.50, 1.0);
pub const C_GREEN: Color = Color::new(0.22, 0.56, 0.28, 1.0);
pub const C_GREEN_DARK: Color = Color::new(0.12, 0.34, 0.16, 1.0);
pub const C_BLUE: Color = Color::new(0.18, 0.38, 0.72, 1.0);
pub const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.18);

pub fn crayon(id: UnitId) -> [f32; 3] {
    def(id).color
}

pub fn rgb(c: [f32; 3]) -> Color {
    Color::new(c[0], c[1], c[2], 1.0)
}

pub fn rgb_a(c: [f32; 3], a: f32) -> Color {
    Color::new(c[0], c[1], c[2], a)
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// Mix a colour toward white (handy for lighter face fills on crayon units).
pub fn tint(c: Color, a: f32) -> Color {
    Color::new(c.r + (1.0 - c.r) * a, c.g + (1.0 - c.g) * a, c.b + (1.0 - c.b) * a, c.a)
}

/// Paper fill for a doodle of the given team: the Black & White Tribe is drawn on
/// paper, the Color Tribe is filled with its crayon colour.
pub fn team_fill(team_enemy: bool, id: UnitId) -> Color {
    if team_enemy {
        rgb(crayon(id))
    } else {
        PAPER_CARD
    }
}

pub const GROUND: f32 = GROUND_Y;
pub const TOWER_PLAYER_X: f32 = PLAYER_TOWER_X;
pub const TOWER_ENEMY_X: f32 = ENEMY_TOWER_X;

// ---------------------------------------------------------------- layout

/// True in the WebAssembly build: show keyboard-shortcut hints on the HUD controls.
pub const KEY_HINTS: bool = cfg!(target_arch = "wasm32");

pub fn card_rect(i: usize) -> Rect {
    let w = 148.0;
    let h = 104.0;
    let gap = 8.0;
    let total = 6.0 * w + 5.0 * gap;
    let x0 = vw() - 18.0 - total;
    Rect::new(x0 + i as f32 * (w + gap), vh() - 14.0 - h, w, h)
}

pub fn bow_toggle_rect() -> Rect {
    Rect::new(16.0, vh() - 118.0, 122.0, 104.0)
}

pub fn bow_slider_rect() -> Rect {
    Rect::new(146.0, vh() - 118.0, 162.0, 104.0)
}

pub fn bow_slider_track() -> Rect {
    let r = bow_slider_rect();
    Rect::new(r.x + 12.0, r.y + 64.0, r.w - 24.0, 14.0)
}

pub fn statue_rect() -> Rect {
    Rect::new(16.0, 84.0, 196.0, 52.0)
}

pub fn speed_rect() -> Rect {
    Rect::new(vw() - 180.0, 84.0, 78.0, 52.0)
}

pub fn pause_rect() -> Rect {
    Rect::new(vw() - 94.0, 84.0, 78.0, 52.0)
}

pub fn player_hp_rect() -> Rect {
    Rect::new(20.0, 16.0, 360.0, 34.0)
}

pub fn enemy_hp_rect() -> Rect {
    Rect::new(vw() - 20.0 - 360.0, 16.0, 360.0, 34.0)
}

pub fn mana_bar_rect() -> Rect {
    Rect::new((vw() - 460.0) * 0.5, 16.0, 460.0, 34.0)
}

/// Slider position (0..1) -> aim angle in degrees.
pub fn slider_to_angle(t: f32) -> f32 {
    15.0 + 55.0 * t.clamp(0.0, 1.0)
}

pub fn angle_to_slider(deg: f32) -> f32 {
    ((deg - 15.0) / 55.0).clamp(0.0, 1.0)
}

/// Ground contact point of a lane on the grass strip.
pub fn lane_screen_y(lane: u8) -> f32 {
    GROUND + 18.0 + lane as f32 * crate::sim::LANE_SPREAD
}
