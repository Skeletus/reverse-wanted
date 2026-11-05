//! User preferences, deliberately separate from project documents and game assets.
use rockport_runtime::MasterGain;
use std::path::{Path, PathBuf};

pub struct AudioSettings {
    pub volume: u8,
    pub muted: bool,
    pub master: MasterGain,
    path: PathBuf,
}
impl AudioSettings {
    pub fn user_path() -> PathBuf {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .unwrap_or_else(|| PathBuf::from(".rockport"))
            .join("RockportEditor/audio.json")
    }
    pub fn load(path: PathBuf) -> (Self, Option<String>) {
        let mut settings = Self {
            volume: 50,
            muted: false,
            master: MasterGain::new(0.5),
            path,
        };
        let error = match std::fs::read(&settings.path) {
            Ok(bytes) => match serde_json::from_slice::<serde_json::Value>(&bytes) {
                Ok(value) => {
                    settings.volume = value["master_volume_percent"]
                        .as_u64()
                        .unwrap_or(50)
                        .min(100) as u8;
                    settings.muted = value["muted"].as_bool().unwrap_or(false);
                    None
                }
                Err(e) => Some(format!("Audio settings could not be read: {e}")),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => Some(format!("Audio settings could not be read: {e}")),
        };
        settings.apply();
        (settings, error)
    }
    pub fn apply(&self) {
        self.master.set(if self.muted {
            0.
        } else {
            f32::from(self.volume) / 100.
        });
    }
    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent().filter(|p| *p != Path::new("")) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(
            &self.path,
            serde_json::to_vec_pretty(&serde_json::json!({
                "master_volume_percent": self.volume, "muted": self.muted
            }))?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_survive_restart_and_mute_preserves_volume() {
        let dir = std::env::temp_dir().join(format!("rockport-audio-{}", uuid::Uuid::new_v4()));
        let path = dir.join("audio.json");
        let (mut settings, error) = AudioSettings::load(path.clone());
        assert!(error.is_none());
        assert_eq!(settings.master.get(), 0.5);
        settings.volume = 23;
        settings.muted = true;
        settings.apply();
        settings.save().unwrap();
        let (mut restored, error) = AudioSettings::load(path.clone());
        assert!(error.is_none());
        assert_eq!(restored.volume, 23);
        assert_eq!(restored.master.get(), 0.);
        restored.muted = false;
        restored.apply();
        assert_eq!(restored.master.get(), 0.23);
        std::fs::write(&path, br#"{"master_volume_percent": 500}"#).unwrap();
        assert_eq!(AudioSettings::load(path.clone()).0.volume, 100);
        std::fs::write(&path, b"invalid").unwrap();
        let (fallback, error) = AudioSettings::load(path);
        assert!(error.is_some());
        assert_eq!(fallback.volume, 50);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
