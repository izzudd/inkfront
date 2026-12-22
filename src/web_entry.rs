//! Web (wasm32) entry point. `js/mq_js_bundle.js` calls the exported `main()` after
//! instantiating the wasm module.

use macroquad::prelude::*;

#[no_mangle]
pub extern "C" fn main() {
    macroquad::Window::new("INKFRONT", crate::platform::run());
}
