//! Save-file plumbing: one JSON profile in the platform's app-data directory,
//! written atomically, recovered from corruption, never panicking.
//!
//! On the web the profile lives in `localStorage` instead: the page registers two tiny
//! JS imports (`ink_storage_load` / `ink_storage_save`, see `web/index.html`) and the
//! wasm side just reads and writes bytes through them.

use crate::data::profile::Profile;

#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

#[cfg(not(target_arch = "wasm32"))]
static ANDROID_FILES_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Called from the Java bridge with `Context.getFilesDir()`.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_android_files_dir(path: String) {
    let _ = ANDROID_FILES_DIR.set(PathBuf::from(path));
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_dir() -> PathBuf {
    if let Ok(p) = std::env::var("INKFRONT_SAVE_DIR") {
        return PathBuf::from(p);
    }
    #[cfg(target_os = "android")]
    {
        if let Some(p) = ANDROID_FILES_DIR.get() {
            return p.clone();
        }
        return std::env::temp_dir();
    }
    #[cfg(not(target_os = "android"))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("inkfront");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.is_empty() {
                return PathBuf::from(home).join(".local/share/inkfront");
            }
        }
        PathBuf::from(".")
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_path() -> PathBuf {
    save_dir().join("profile.json")
}

/// Load the profile, or start a new game. A corrupt file is moved aside to
/// `profile.corrupt.json` so the player never loses a save silently.
#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Profile {
    let path = save_path();
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<Profile>(&text) {
            Ok(mut p) => {
                p.sanitize();
                p
            }
            Err(e) => {
                eprintln!("inkfront: save file unreadable ({e}); backing it up and starting fresh");
                let _ = backup_corrupt(&path);
                Profile::new_game()
            }
        },
        Err(_) => Profile::new_game(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn backup_corrupt(path: &Path) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let dst = dir.join(format!("profile.corrupt.{}.json", now_secs()));
    fs::rename(path, dst)
}

#[cfg(not(target_arch = "wasm32"))]
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Atomic save: write a temp file, fsync, rename over the old one.
#[cfg(not(target_arch = "wasm32"))]
pub fn save(profile: &Profile) -> bool {
    let path = save_path();
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    if let Err(e) = fs::create_dir_all(&dir) {
        eprintln!("inkfront: cannot create save dir {}: {e}", dir.display());
        return false;
    }
    let json = match serde_json::to_string_pretty(profile) {
        Ok(j) => j,
        Err(e) => {
            eprintln!("inkfront: cannot serialize profile: {e}");
            return false;
        }
    };
    let tmp = dir.join("profile.json.tmp");
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
        Ok(())
    };
    if let Err(e) = write() {
        eprintln!("inkfront: save write failed: {e}");
        return false;
    }
    if let Err(e) = fs::rename(&tmp, &path) {
        eprintln!("inkfront: save rename failed: {e}");
        return false;
    }
    true
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;

    /// Upper bound for a saved profile (the JSON is a few KB; this is generous).
    const CAP: usize = 64 * 1024;

    #[link(wasm_import_module = "env")]
    extern "C" {
        /// Copy the browser-local save into `ptr` (at most `cap` bytes).
        /// Returns the byte count, -1 when there is no save yet, -2 if it does not fit.
        fn ink_storage_load(ptr: *mut u8, cap: usize) -> i32;
        /// Persist `len` bytes at `ptr` as the save. Returns 1 on success.
        fn ink_storage_save(ptr: *const u8, len: usize) -> i32;
    }

    pub fn load() -> Profile {
        let mut buf = vec![0u8; CAP];
        let n = unsafe { ink_storage_load(buf.as_mut_ptr(), buf.len()) };
        if n <= 0 {
            return Profile::new_game();
        }
        buf.truncate(n as usize);
        match serde_json::from_slice::<Profile>(&buf) {
            Ok(mut p) => {
                p.sanitize();
                p
            }
            Err(e) => {
                eprintln!("inkfront: web save unreadable ({e}); starting fresh");
                Profile::new_game()
            }
        }
    }

    pub fn save(profile: &Profile) -> bool {
        match serde_json::to_string(profile) {
            Ok(json) => unsafe { ink_storage_save(json.as_ptr(), json.len()) > 0 },
            Err(e) => {
                eprintln!("inkfront: cannot serialize profile: {e}");
                false
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::{load, save};
