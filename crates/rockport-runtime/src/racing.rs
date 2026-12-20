//! Local event imports and the fixed-step racing simulation. No asset files are bundled.
use glam::Vec3;
use nfsmw_formats::event_barriers::races::{self, RaceEvent, RaceKind};
use serde::{Deserialize, Serialize};
use std::path::Path;

mod course;
mod director;
pub(crate) mod driver;
mod environment;
pub use environment::closed_roads;
pub(crate) use environment::{career_barriers, BridgeDoor};
mod field;
#[cfg(test)]
mod grid_tests;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) use course::Course;
use course::Route;
pub use driver::CARS;
pub(crate) use field::Race;

pub const FIELD: &str = "race";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Sprint,
    Circuit,
    Knockout,
    Speedtrap,
    Drag,
    Tollbooth,
}
impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sprint => "Sprint",
            Self::Circuit => "Circuit",
            Self::Knockout => "Lap Knockout",
            Self::Speedtrap => "Speedtrap",
            Self::Drag => "Drag",
            Self::Tollbooth => "Tollbooth",
        }
    }
    fn closed(self) -> bool {
        matches!(self, Self::Circuit | Self::Knockout)
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub event: String,
    pub rivals: Vec<String>,
    pub difficulty: Difficulty,
    pub traffic: bool,
    pub police: bool,
    pub automatic: bool,
    pub debug: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            event: String::new(),
            rivals: CARS.iter().take(3).map(|s| s.to_string()).collect(),
            difficulty: Difficulty::Normal,
            traffic: true,
            police: false,
            automatic: true,
            debug: false,
        }
    }
}
impl Settings {
    pub(crate) fn validate(&self, event: &Event) -> Result<(), String> {
        if event.mode == Mode::Tollbooth {
            if !self.rivals.is_empty() {
                return Err("Tollbooth is a solo time trial".into());
            }
        } else if !(1..=3).contains(&self.rivals.len()) {
            return Err("Choose between one and three opponents".into());
        }
        if let Some(id) = self.rivals.iter().find(|id| !CARS.contains(&id.as_str())) {
            return Err(format!("Unknown rival vehicle {id}"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Event {
    pub cash: u32,
    pub presets: Vec<Option<String>>,
    pub id: String,
    pub name: String,
    pub mode: Mode,
    pub laps: u8,
    pub opponents: u8,
    pub checkpoints: usize,
    pub traffic: bool,
    pub police: bool,
}
impl From<&RaceEvent> for Event {
    fn from(src: &RaceEvent) -> Self {
        let mode = match src.kind {
            RaceKind::Sprint => Mode::Sprint,
            RaceKind::Circuit => Mode::Circuit,
            RaceKind::LapKnockout => Mode::Knockout,
            RaceKind::Speedtrap => Mode::Speedtrap,
            RaceKind::Drag => Mode::Drag,
            RaceKind::Tollbooth => Mode::Tollbooth,
        };
        let opponents = if mode == Mode::Tollbooth {
            0
        } else {
            (src.opponents.len() as u8).clamp(1, 3)
        };
        Self {
            cash: src.cash,
            id: src.name.clone(),
            name: src.code.clone(),
            mode,
            opponents,
            presets: Vec::new(),
            laps: match mode {
                Mode::Knockout => opponents,
                Mode::Circuit => src.laps.max(1),
                _ => 1,
            },
            checkpoints: src.checkpoints.len(),
            traffic: src.effective_traffic_level != 0 || !src.traffic_spawns.is_empty(),
            police: src.cops_in_race,
        }
    }
}
impl Event {
    /// Suggested stock cars, independently grouped by career bin. Editable per grid slot.
    pub fn cars(&self) -> Vec<String> {
        let bin = self
            .id
            .strip_prefix("race_bin_")
            .and_then(|id| id.split('/').next()?.parse::<u8>().ok());
        let choices = match bin {
            Some(12..=15) => ["GTI", "RX8", "ECLIPSEGT"],
            Some(8..=11) => ["LANCEREVO8", "MUSTANGGT", "CAYMANS"],
            Some(4..=7) => ["GALLARDO", "VIPER", "911TURBO"],
            _ => ["CORVETTEC6R", "CARRERAGT", "FORDGT"],
        };
        choices
            .into_iter()
            .take(self.opponents as usize)
            .enumerate()
            .map(|(i, car)| {
                self.presets
                    .get(i)
                    .and_then(Option::as_deref)
                    .filter(|name| CARS.contains(name))
                    .unwrap_or(car)
                    .to_owned()
            })
            .collect()
    }
}
fn read(root: &Path) -> Result<Vec<RaceEvent>, String> {
    let data = std::fs::read(root.join("GLOBAL/gameplay.bin"))
        .map_err(|e| format!("Reading events: {e}"))?;
    races::catalog(&data).map_err(|e| format!("Reading event data: {e}"))
}
pub fn catalog(root: &Path) -> Result<Vec<Event>, String> {
    let language = std::fs::read(root.join("LANGUAGES/English.bin")).unwrap_or_default();
    let models = races::preset_models(
        &std::fs::read(root.join("GLOBAL/GLOBALB.BUN")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mut list: Vec<_> = read(root)?
        .iter()
        .map(|src| {
            let mut event = Event::from(src);
            event.presets = src
                .opponent_presets
                .iter()
                .map(|id| id.as_ref().and_then(|s| models.get(s)).cloned())
                .collect();
            if let Some(label) = src.track_name(&language) {
                event.name = label;
            }
            event
        })
        .collect();
    list.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(list)
}
#[derive(Debug, Clone)]
pub struct Preview {
    pub fallback_legs: usize,
    pub points: Vec<Vec3>,
    pub start: Vec3,
    pub finish: Vec3,
    pub checkpoints: Vec<Vec3>,
    pub cameras: Vec<Vec3>,
    pub bonuses: Vec<Vec3>,
}
pub fn preview(root: &Path, id: &str) -> Result<Preview, String> {
    let course = Course::load(root, id)?;
    let (finish, checkpoints) = course.gates.split_last().ok_or("Race has no finish")?;
    Ok(Preview {
        fallback_legs: course.fallback_legs,
        start: course.grid(0).0,
        finish: finish.point,
        checkpoints: checkpoints
            .iter()
            .filter(|g| g.bonus <= 0.)
            .map(|g| g.point)
            .collect(),
        cameras: course.cameras.iter().map(|g| g.point).collect(),
        bonuses: checkpoints
            .iter()
            .filter(|g| g.bonus > 0.)
            .map(|g| g.point)
            .collect(),
        points: course.route.points,
    })
}

#[derive(Debug, Clone)]
pub struct Status {
    pub phase: String,
    pub elapsed: f32,
    /// Stable grid order. The player always occupies slot zero.
    pub participants: Vec<Participant>,
}
#[derive(Debug, Clone)]
pub struct Participant {
    pub name: String,
    pub position: Vec3,
    pub rank: usize,
    pub lap: u8,
    pub checkpoint: usize,
    pub distance: f32,
    pub speed_kmh: f32,
    pub target_kmh: f32,
    pub steer: f32,
    pub throttle: f32,
    pub brake: f32,
    pub action: String,
    pub target: Vec3,
}
