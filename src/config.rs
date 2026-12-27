use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub charm: String,
    pub anchor: f32, // 0..1 across the primary monitor
    pub rope: f32,
    pub scale: f32,
    pub custom: Option<PathBuf>,
    pub stamp: u64, // bumps on each upload
}

impl Default for Config {
    fn default() -> Self {
        Self { charm: "nazar".into(), anchor: 0.75, rope: 170.0, scale: 1.0, custom: None, stamp: 0 }
    }
}

pub fn dir() -> Option<PathBuf> {
    Some(directories::BaseDirs::new()?.config_dir().join("Hangman"))
}
fn path() -> Option<PathBuf> { Some(dir()?.join("config.json")) }
pub fn modified() -> Option<std::time::SystemTime> { std::fs::metadata(path()?).ok()?.modified().ok() }

impl Config {
    pub fn load() -> Self {
        let mut c: Self = path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        c.anchor = c.anchor.clamp(0.05, 0.95);
        c.rope = c.rope.clamp(60.0, 200.0);
        c.scale = c.scale.clamp(0.75, 1.3);
        c
    }
    pub fn save(&self) {
        if let Some(p) = path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            if let Ok(j) = serde_json::to_vec_pretty(self) { let t = p.with_extension("tmp");
                if std::fs::write(&t, j).is_ok() { let _ = std::fs::rename(t, p); }
            }
        }
    }
}
