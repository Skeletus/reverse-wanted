//! Rules shared by the safe house, car lot, performance shop and save reader.
use super::{Book, Car, Profile, Ride, Stage};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The PC car lot checks ten player purchases. Rival presets and the
/// recovered BMW have separate slots and never block story progression.
pub const DEALER_CAPACITY: usize = 10;

/// The shop at 0x7b33fc selects PN_LEVEL_%d using 6 + the local stage
/// minus this car's upgrade count (0x672e80). The dealer already offsets
/// local stages by the missing FE tiers, so only the class cap remains.
pub fn package_name(part: &str, level: u8) -> &'static str {
    let cap = match part {
        "engine" | "transmission" | "brakes" => 4,
        "chassis" | "tires" | "induction" | "nitrous" => 3,
        _ => return "Unavailable",
    };
    match level {
        0 => "Stock",
        7 => "Junkman",
        n if n <= cap => ["Ultimate", "Super Pro", "Pro", "Race"][usize::from(cap - n)],
        _ => "Unavailable",
    }
}

/// The PC slider setup at 0x589f10 divides each [-1, 1] interval at
/// 0x8a9350 into ten steps. Store the signed position (-5 to +5) exactly.
/// Keep the neutral record out of v1 save digests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub steering: i8,
    pub handling: i8,
    pub brakes: i8,
    pub ride_height: i8,
    pub aerodynamics: i8,
    pub nitrous: i8,
    pub turbo: i8,
}

impl Tuning {
    pub(super) fn neutral(&self) -> bool {
        *self == Self::default()
    }

    fn sliders(&self) -> [(&'static str, i8); 7] {
        [
            ("steering", self.steering),
            ("handling", self.handling),
            ("brakes", self.brakes),
            ("ride_height", self.ride_height),
            ("aerodynamics", self.aerodynamics),
            ("nitrous", self.nitrous),
            ("turbo", self.turbo),
        ]
    }

    pub fn valid(&self) -> bool {
        self.sliders().iter().all(|(_, v)| (-5..=5).contains(v))
    }

    /// Use the same rules when preparing a standalone launch document
    /// as when opening the workshop or validating a save.
    pub(crate) fn fits_parts(
        &self,
        upgrades: &BTreeMap<String, u8>,
        junkman: &BTreeSet<String>,
        visuals: &BTreeMap<String, u32>,
        stock_induction: bool,
    ) -> bool {
        self.valid()
            && self
                .sliders()
                .iter()
                .all(|(field, v)| *v == 0 || can_tune(field, upgrades, visuals))
            && junkman
                .iter()
                .all(|part| marker_requirement(part, upgrades, stock_induction).is_ok())
    }
}

/// The PC tuning menu (0x593f20) checks positive regular stages at
/// +0x11c, +0x120, +0x12c and +0x130. Neither stock boost nor Junkman
/// increments a regular stage. Downforce also accepts upgraded suspension
/// here so the standalone player needs no cosmetic purchases.
fn can_tune(field: &str, upgrades: &BTreeMap<String, u8>, visuals: &BTreeMap<String, u32>) -> bool {
    let fitted = |part: &str| upgrades.get(part).is_some_and(|&level| level > 0);
    match field {
        "steering" | "handling" | "ride_height" => fitted("chassis"),
        "aerodynamics" => {
            fitted("chassis") || visuals.contains_key("bodykit") || visuals.contains_key("spoiler")
        }
        "brakes" | "nitrous" => fitted(field),
        "turbo" => fitted("induction"),
        _ => false,
    }
}

// The backroom (0x677fe0) checks for a working boost system, including
// factory turbos and superchargers. Other markers fit before any upgrade.
fn marker_requirement(
    part: &str,
    upgrades: &BTreeMap<String, u8>,
    stock_induction: bool,
) -> Result<(), &'static str> {
    match part {
        "nitrous" if !upgrades.contains_key(part) => Err("Install Nitrous first"),
        "induction" if !stock_induction && !upgrades.contains_key(part) => {
            Err("Install Forced Induction first")
        }
        _ => Ok(()),
    }
}

impl Ride {
    pub fn can_tune(&self, car: &Car, field: &str) -> bool {
        self.model == car.model && can_tune(field, &self.upgrades, &self.visuals)
    }

    pub(super) fn valid_workshop(&self, car: &Car) -> bool {
        self.tuning.fits_parts(
            &self.upgrades,
            &self.junkman,
            &self.visuals,
            car.stock_induction,
        ) && self
            .junkman
            .iter()
            .all(|part| car.upgrades.iter().any(|u| &u.part == part))
    }

    pub(super) fn install_junkman(&mut self, b: &Book, part: &str) -> Result<(), String> {
        let car = b
            .cars
            .iter()
            .find(|c| c.model == self.model)
            .ok_or("This car has a fixed loadout")?;
        let item = car
            .upgrades
            .iter()
            .find(|u| u.part.eq_ignore_ascii_case(part))
            .ok_or("No compatible performance package")?;
        marker_requirement(&item.part, &self.upgrades, car.stock_induction)?;
        if !self.junkman.insert(item.part.clone()) {
            return Err("Junkman part already fitted to this car".into());
        }
        Ok(())
    }
}

impl Profile {
    pub fn lot_full(&self) -> bool {
        self.cars.iter().filter(|r| r.preset.is_none()).count() >= DEALER_CAPACITY
    }

    /// The PC sale prompt reads the stock frontend price and shifts it
    /// right once. Installed parts and markers have no trade-in value.
    pub fn sale_price(&self, b: &Book, index: usize) -> Result<u32, String> {
        if !matches!(self.stage, Stage::Open | Stage::Complete) {
            return Err("Garage unavailable during this sequence".into());
        }
        let ride = self.cars.get(index).ok_or("Car unavailable")?;
        if ride.held() {
            return Err("Release this car from impound before selling it".into());
        }
        let car = b
            .cars
            .iter()
            .find(|c| c.model == ride.model)
            .ok_or("This car has no dealer value")?;
        if !self
            .cars
            .iter()
            .enumerate()
            .any(|(i, r)| i != index && !r.held())
        {
            return Err("Keep at least one driveable car in the safe house".into());
        }
        Ok(car.price / 2)
    }

    pub(super) fn sell(&mut self, b: &Book, index: usize) -> Result<(), String> {
        let price = self.sale_price(b, index)?;
        self.cars.remove(index);
        if self.active == index {
            self.active = self
                .cars
                .iter()
                .position(|r| !r.held())
                .ok_or("No available car")?;
        } else if self.active > index {
            self.active -= 1;
        }
        self.earn(price);
        Ok(())
    }

    pub(super) fn adjust(&mut self, b: &Book, tuning: Tuning) -> Result<(), String> {
        let ride = self.cars.get_mut(self.active).ok_or("No active car")?;
        let car = b
            .cars
            .iter()
            .find(|c| c.model == ride.model && !ride.held())
            .ok_or("This car cannot be tuned")?;
        if !tuning.fits_parts(
            &ride.upgrades,
            &ride.junkman,
            &ride.visuals,
            car.stock_induction,
        ) {
            return Err("Check the slider range and installed performance parts".into());
        }
        ride.tuning = tuning;
        Ok(())
    }
}
