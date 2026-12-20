//! Launch policy is shared by the editor and driving application. Changing
//! materials after loading sectors would leave mixed versions in the GPU cache.
use std::path::Path;

const SETTING: &str = ".rockport/environment-mode.txt";
const VARIABLE: &str = "ROCKPORT_ENVIRONMENT";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Environment {
    #[default]
    Auto,
    Current,
    Remastered,
}

impl Environment {
    pub fn parse(value: Option<&str>) -> Result<Self, &'static str> {
        match value {
            Some("auto") => Ok(Self::Auto),
            Some("current") => Ok(Self::Current),
            Some("remastered") => Ok(Self::Remastered),
            _ => Err("--environment needs auto, current or remastered"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Current => "current",
            Self::Remastered => "remastered",
        }
    }

    pub fn saved() -> Self {
        std::fs::read_to_string(SETTING)
            .ok()
            .and_then(|s| Self::parse(Some(s.trim())).ok())
            .unwrap_or_default()
    }

    pub fn save(self, game_root: &Path) -> Result<(), String> {
        let path = Path::new(SETTING);
        rockport_document::storage::check_destination(path, game_root)?;
        std::fs::create_dir_all(".rockport").map_err(|e| e.to_string())?;
        std::fs::write(path, self.name()).map_err(|e| e.to_string())
    }

    /// Call once on the main thread, before starting any workers. The renderer
    /// resolves Auto against the local pack and owns all fallback decisions.
    pub fn launch(cli: Option<Self>) -> Result<Self, &'static str> {
        let mode = match (cli, std::env::var_os(VARIABLE)) {
            (Some(mode), _) => mode,
            (None, Some(value)) => Self::parse(value.to_str())
                .map_err(|_| "ROCKPORT_ENVIRONMENT needs auto, current or remastered")?,
            (None, None) => Self::saved(),
        };
        std::env::set_var(VARIABLE, mode.name());
        Ok(mode)
    }
}

#[cfg(test)]
mod tests {
    use super::Environment;

    #[test]
    fn mode_names_round_trip_and_reject_bad_options() {
        use Environment::*;
        for mode in [Auto, Current, Remastered] {
            assert_eq!(Environment::parse(Some(mode.name())), Ok(mode));
        }
        for bad in [None, Some(""), Some("updated"), Some("--project")] {
            assert!(Environment::parse(bad).is_err());
        }
    }
}
