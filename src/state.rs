//! App folders and remembered window geometry.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path, path::PathBuf};

const APP_FOLDER: &str = "GMessagesDesktop";

/// Portable mode: a `data` folder next to the exe holds everything.
/// Otherwise `%LOCALAPPDATA%\GMessagesDesktop`. Owned by this app only.
pub fn app_dir() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    app_dir_from(exe_dir.as_deref(), dirs::data_local_dir())
}

fn app_dir_from(exe_dir: Option<&Path>, local_app_data: Option<PathBuf>) -> PathBuf {
    if let Some(portable) = exe_dir.map(|d| d.join("data")).filter(|d| d.is_dir()) {
        return portable;
    }
    local_app_data.unwrap_or_else(std::env::temp_dir).join(APP_FOLDER)
}

/// Private WebView2 profile. Never shared with any installed browser.
pub fn webview_dir() -> PathBuf {
    app_dir().join("webview")
}

pub fn window_state_path() -> PathBuf {
    app_dir().join("window.json")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowState {
    pub width: u32,
    pub height: u32,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub maximized: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self { width: 1100, height: 780, x: None, y: None, maximized: false }
    }
}

impl WindowState {
    /// Missing, unreadable or corrupt file → defaults. Tiny sizes are clamped.
    pub fn load(path: &Path) -> Self {
        let mut s: Self = fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        s.width = s.width.clamp(400, 10_000);
        s.height = s.height.clamp(300, 10_000);
        s
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("sub").join("window.json");
        let s = WindowState { width: 900, height: 700, x: Some(-5), y: Some(40), maximized: true };
        s.save(&p).unwrap();
        assert_eq!(WindowState::load(&p), s);
    }

    #[test]
    fn missing_or_corrupt_file_gives_default() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("window.json");
        assert_eq!(WindowState::load(&p), WindowState::default());
        fs::write(&p, b"{not json").unwrap();
        assert_eq!(WindowState::load(&p), WindowState::default());
    }

    #[test]
    fn absurd_sizes_are_clamped() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("window.json");
        fs::write(&p, br#"{"width":1,"height":0,"x":null,"y":null,"maximized":false}"#).unwrap();
        let s = WindowState::load(&p);
        assert_eq!((s.width, s.height), (400, 300));
    }

    #[test]
    fn installed_mode_uses_local_app_data() {
        let d = tempfile::tempdir().unwrap();
        let got = app_dir_from(Some(d.path()), Some(PathBuf::from("LAD")));
        assert_eq!(got, Path::new("LAD").join("GMessagesDesktop"));
    }

    #[test]
    fn portable_mode_uses_data_folder_next_to_exe() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir(d.path().join("data")).unwrap();
        let got = app_dir_from(Some(d.path()), Some(PathBuf::from("LAD")));
        assert_eq!(got, d.path().join("data"));
    }
}
