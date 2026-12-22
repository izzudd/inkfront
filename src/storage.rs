//! Save-file plumbing: one JSON profile in the platform's app-data directory,
//! written atomically, recovered from corruption, never panicking.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::data::profile::Profile;

static ANDROID_FILES_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Called from the Java bridge with `Context.getFilesDir()`.
pub fn set_android_files_dir(path: String) {
    let _ = ANDROID_FILES_DIR.set(PathBuf::from(path));
}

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

pub fn save_path() -> PathBuf {
    save_dir().join("profile.json")
}

/// Load the profile, or start a new game. A corrupt file is moved aside to
/// `profile.corrupt.json` so the player never loses a save silently.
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

#[cfg(target_arch = "wasm32")]
fn now_secs() -> u64 {
    0
}

/// Atomic save: write a temp file, fsync, rename over the old one.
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
