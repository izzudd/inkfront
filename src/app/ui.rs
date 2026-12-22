//! Tiny immediate-mode UI toolkit: logical rectangles, hit tests, button/slider shapes.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
    pub fn inset(&self, d: f32) -> Rect {
        Rect { x: self.x + d, y: self.y + d, w: (self.w - 2.0 * d).max(0.0), h: (self.h - 2.0 * d).max(0.0) }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

/// Input snapshot in logical (1280x720) coordinates.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ui {
    pub mx: f32,
    pub my: f32,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub time: f32,
}

impl Ui {
    pub fn hover(&self, r: Rect) -> bool {
        r.contains(self.mx, self.my)
    }
    /// True on the frame the pointer goes down inside `r`.
    pub fn click(&self, r: Rect) -> bool {
        self.pressed && self.hover(r)
    }
    pub fn holding(&self, r: Rect) -> bool {
        self.down && self.hover(r)
    }
}
