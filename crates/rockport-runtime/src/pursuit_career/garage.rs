//! One local account, with separate Heat and impound progress for each car.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub const RELEASE_FEE: i64 = 1_000;
const MAX_STRIKES: u8 = 3;
const HOLD_SECONDS: f64 = 30.;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Vehicle {
    pub heat: f32,
    pub strikes: u8,
    pub release_in: f64,
}

impl Default for Vehicle {
    fn default() -> Self {
        Self {
            heat: 1.,
            strikes: 0,
            release_in: 0.,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct Garage {
    version: u32,
    pub cash: i64,
    pub total_bounty: u64,
    pub completed: u8,
    cars: BTreeMap<String, Vehicle>,
    #[serde(skip)]
    pub vehicle: Vehicle,
    #[serde(skip)]
    selected: String,
    #[serde(skip)]
    path: Option<PathBuf>,
    #[serde(skip)]
    pub save_error: bool,
}

impl Default for Garage {
    fn default() -> Self {
        Self {
            version: 1,
            cash: 5_000,
            total_bounty: 0,
            completed: 0,
            cars: BTreeMap::new(),
            vehicle: Vehicle::default(),
            selected: String::new(),
            path: None,
            save_error: false,
        }
    }
}

impl Garage {
    pub fn open(vehicle: &str) -> Self {
        let path = std::env::var_os("ROCKPORT_CAREER_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|| ".rockport/pursuit-career.json".into());
        Self::load(path, vehicle)
    }

    pub(super) fn load(path: PathBuf, vehicle: &str) -> Self {
        let mut garage = match Self::read(&path) {
            Ok(garage) => garage,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(e) => {
                // Keep the unreadable file intact and allow this drive to continue.
                eprintln!(
                    "Pursuit progress is in memory only ({}: {e})",
                    path.display()
                );
                return Self {
                    save_error: true,
                    ..Self::default()
                };
            }
        };
        garage.path = Some(path);
        garage.selected = vehicle.trim().to_ascii_uppercase();
        garage.vehicle = garage
            .cars
            .get(&garage.selected)
            .copied()
            .unwrap_or_default();
        garage
    }

    fn read(path: &Path) -> io::Result<Self> {
        let garage: Self = serde_json::from_slice(&fs::read(path)?)?;
        if garage.version != 1
            || garage.cars.values().any(|v| {
                !(1.0..=7.0).contains(&v.heat)
                    || !(0.0..=HOLD_SECONDS).contains(&v.release_in)
                    || v.strikes > MAX_STRIKES
                    || (v.strikes == MAX_STRIKES) != (v.release_in > 0.)
            })
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsupported career data",
            ));
        }
        Ok(garage)
    }

    pub fn save(&mut self) {
        let Some(path) = &self.path else { return };
        self.cars.insert(self.selected.clone(), self.vehicle);
        self.save_error = match self.write(path) {
            Ok(()) => false,
            Err(e) => {
                eprintln!(
                    "Could not save pursuit progress to {} ({e})",
                    path.display()
                );
                true
            }
        };
    }

    fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = path.with_file_name(format!(".pursuit-{}.tmp", uuid::Uuid::new_v4()));
        let mut file = fs::File::create_new(&temp)?;
        let result = (|| {
            serde_json::to_writer_pretty(&mut file, self)?;
            file.flush()?;
            drop(file);
            fs::rename(&temp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }

    pub fn strike(&mut self) {
        self.vehicle.heat = 1.;
        self.vehicle.strikes += 1;
        if self.vehicle.strikes == MAX_STRIKES {
            self.vehicle.release_in = HOLD_SECONDS;
        }
    }

    pub fn release(&mut self) {
        self.vehicle = Vehicle::default();
        self.save();
    }
}
