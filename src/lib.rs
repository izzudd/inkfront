//! INKFRONT: Endless Doodle War — shared game logic + presentation layer.
//!
//! `data` holds the balance tables and save profile, `sim` is the deterministic battle
//! simulation, `app`/`render` are the game's front end, `storage` persists the profile.

#[cfg(target_os = "android")]
pub mod android_entry;
#[cfg(target_arch = "wasm32")]
pub mod web_entry;

pub mod app;
pub mod audio;
pub mod data;
pub mod platform;
pub mod render;
pub mod sim;
pub mod storage;
