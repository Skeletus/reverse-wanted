//! Persistent player state. Installed definitions and transient simulation
//! telemetry are deliberately excluded from the save format.
use crate::{pursuit_career::Status, pursuit_director::Phase, racing};
pub use nfsmw_formats::event_barriers::career::*;
use nfsmw_formats::event_barriers::races::Gate;
use rockport_assets::garage::Car;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
mod results;
mod save;
mod trial;
mod workshop;
pub use save::Slot;
pub use trial::{point, Activity, Report, Trial};
pub use workshop::{package_name, Tuning, DEALER_CAPACITY};
#[cfg(test)]
mod tests;

pub struct Book {
    pub data: CareerCatalog,
    pub races: BTreeMap<String, racing::Event>,
    pub cars: Vec<Car>,
}
impl Book {
    pub fn load(root: &Path) -> Result<Self, String> {
        let read = |p: &str| std::fs::read(root.join(p)).map_err(|e| format!("{p} ({e})"));
        let mut data = catalog(&read("GLOBAL/gameplay.bin")?, &read("GLOBAL/GLOBALB.BUN")?)
            .map_err(|e| e.to_string())?;
        data.localize(&read("LANGUAGES/English.bin")?)
            .map_err(|e| e.to_string())?;
        let cars = rockport_assets::garage::catalog(root)?;
        let races: BTreeMap<_, _> = racing::catalog(root)?
            .into_iter()
            .map(|e| (e.id.clone(), e))
            .collect();
        if data.ranks.len() != 15 || data.intro.is_empty() || data.challenges.is_empty() {
            return Err("Incomplete career graph".into());
        }
        for (i, r) in data.ranks.iter().enumerate() {
            if r.rank as usize != 15 - i
                || r.races.len() < r.wins as usize
                || r.objectives.len() < r.milestones as usize
                || r.showdown.is_empty()
                || (r.rank > 1 && r.rewards.len() != 6)
            {
                return Err(format!("Invalid career requirements for #{}", r.rank));
            }
        }
        for id in data
            .intro
            .iter()
            .chain(
                data.ranks
                    .iter()
                    .flat_map(|r| r.races.iter().chain(&r.showdown)),
            )
            .chain(data.challenges.iter().filter_map(|c| c.event.as_ref()))
        {
            if !races.contains_key(id) {
                return Err(format!("Unlinked race {id}"));
            }
        }
        Ok(Self { data, races, cars })
    }
    pub fn rank(&self, n: u8) -> Option<&Rank> {
        self.data.ranks.iter().find(|r| r.rank == n)
    }
    pub fn challenge(&self, n: u8) -> Option<&Challenge> {
        self.data.challenges.iter().find(|c| c.number == n)
    }
    /// First rival whose defeat opens this package, in career order.
    pub fn part_unlock(&self, part: &str, level: u8) -> Option<u8> {
        // Gameplay's upgrade_nos is the nitrous class in the vehicle tables.
        let part = if part == "nitrous" { "nos" } else { part };
        self.data
            .ranks
            .iter()
            .find(|r| {
                r.unlocks
                    .iter()
                    .any(|u| u.part.eq_ignore_ascii_case(part) && u.level >= level)
            })
            .map(|r| r.rank)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    Intro(usize),
    Dealer,
    Open,
    Showdown(usize),
    Markers(Vec<usize>),
    Escape,
    Complete,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ride {
    pub model: String,
    pub preset: Option<String>,
    pub upgrades: BTreeMap<String, u8>,
    #[serde(default)]
    pub visuals: BTreeMap<String, u32>,
    pub strikes: u8,
    pub limit: u8,
    pub heat: f32,
    // Omit the neutral setting to preserve the checksum of existing v1 slots.
    #[serde(default, skip_serializing_if = "FinalDrive::factory")]
    pub final_drive: FinalDrive,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub junkman: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Tuning::neutral")]
    pub tuning: Tuning,
}

/// Rockport's player adjustment to the fitted transmission's differential.
/// It never mutates the installed gear table or an opponent's car.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FinalDrive {
    Tall,
    #[default]
    Factory,
    Short,
}

impl FinalDrive {
    pub(crate) fn factory(&self) -> bool {
        *self == Self::Factory
    }
    pub fn percent(self) -> i8 {
        match self {
            Self::Tall => -5,
            Self::Factory => 0,
            Self::Short => 5,
        }
    }
}

impl Ride {
    fn valid(&self, b: &Book) -> bool {
        if !(1.0..=7.0).contains(&self.heat)
            || !(3..=17).contains(&self.limit)
            || self.strikes > self.limit
        {
            return false;
        }
        if self.model == rockport_assets::vehicles::RACE_BMW.name {
            return self.upgrades.is_empty()
                && self.junkman.is_empty()
                && self.tuning.neutral()
                && self.visuals.is_empty()
                && self.final_drive.factory()
                && self
                    .preset
                    .as_ref()
                    .is_some_and(|p| p == &b.data.intro_preset || p == &b.data.finale.preset);
        }
        if self.preset.as_ref().is_some_and(|p| {
            !b.data
                .ranks
                .iter()
                .any(|r| r.model == self.model && &r.preset == p)
        }) {
            return false;
        }
        let Some(c) = b.cars.iter().find(|c| c.model == self.model) else {
            return self.preset.is_some()
                && self.upgrades.is_empty()
                && self.junkman.is_empty()
                && self.tuning.neutral()
                && self.visuals.is_empty()
                && self.final_drive.factory();
        };
        self.valid_workshop(c)
            && self.upgrades.iter().all(|(part, &level)| {
                c.upgrades
                    .iter()
                    .any(|u| &u.part == part && u.level == level)
            })
            && self.visuals.iter().all(|(part, &key)| {
                c.store
                    .iter()
                    .chain(&c.visuals)
                    .any(|v| &v.part == part && v.key == key)
            })
    }
    fn new(model: &str, preset: Option<&str>) -> Self {
        Self {
            model: model.into(),
            preset: preset.map(String::from),
            upgrades: BTreeMap::new(),
            visuals: BTreeMap::new(),
            strikes: 0,
            limit: 3,
            heat: 1.,
            final_drive: FinalDrive::Factory,
            junkman: BTreeSet::new(),
            tuning: Tuning::default(),
        }
    }
    fn bmw(preset: &str) -> Self {
        Self::new(rockport_assets::vehicles::RACE_BMW.name, Some(preset))
    }
    pub fn held(&self) -> bool {
        self.strikes >= self.limit
    }
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub recovered: u32,
    pub wins: u32,
    pub losses: u32,
    pub arrests: u32,
    pub escapes: u32,
    pub wrecks: u32,
    pub fines: u64,
    pub earnings: u64,
    pub spending: u64,
    pub bounty: u64,
    pub cost: u64,
    pub disabled: u64,
    pub roadblocks: u64,
    pub spikes: u64,
    pub infractions: u64,
    pub pursuit_seconds: u64,
    pub peak_heat: u8,
    pub top_kmh: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub stage: Stage,
    pub rank: u8,
    pub cash: u64,
    pub cars: Vec<Ride>,
    pub active: usize,
    pub stats: Stats,
    pub won: BTreeSet<String>,
    pub milestones: BTreeSet<String>,
    pub challenges: BTreeSet<u8>,
    #[serde(default)]
    pub codes: BTreeSet<u8>,
    pub read_messages: BTreeSet<u32>,
    pub parts: Vec<String>,
    pub releases: u8,
    pub jail_free: u8,
    pub rewards: BTreeMap<u8, Vec<usize>>,
    seed: u64,
}
#[derive(Debug, Clone)]
pub enum Action {
    BuyVisual(String, u32),
    UseVisual(usize, u32),
    Unlock(String),
    Purchase(String),
    Select(usize),
    Sell(usize),
    Release(usize),
    Install(String, u8),
    Tune(FinalDrive),
    Adjust(Tuning),
    UsePart(usize),
    Choose(usize),
    Read(u32),
}
impl Profile {
    pub fn new(book: &Book, name: String, seed: u64) -> Self {
        Self {
            name,
            seed,
            stage: Stage::Intro(0),
            rank: 15,
            cash: 0,
            cars: vec![Ride::bmw(&book.data.intro_preset)],
            active: 0,
            stats: Stats::default(),
            won: Default::default(),
            milestones: Default::default(),
            challenges: Default::default(),
            codes: Default::default(),
            read_messages: Default::default(),
            parts: Vec::new(),
            releases: 0,
            jail_free: 0,
            rewards: Default::default(),
        }
    }
    pub fn current(&self) -> Option<&Ride> {
        self.cars.get(self.active)
    }
    pub fn counts(&self, r: &Rank) -> (usize, usize) {
        (
            r.races.iter().filter(|id| self.won.contains(*id)).count(),
            r.objectives
                .iter()
                .filter(|o| self.milestones.contains(&o.id))
                .count(),
        )
    }
    pub fn ready(&self, r: &Rank) -> bool {
        let (w, m) = self.counts(r);
        self.rank == r.rank
            && w >= usize::from(r.wins)
            && m >= usize::from(r.milestones)
            && self.stats.bounty >= u64::from(r.bounty)
    }
    pub fn unlocked(&self, book: &Book, n: u8) -> bool {
        book.challenge(n).is_some_and(|c| match c.access {
            ChallengeAccess::InitiallyOpen | ChallengeAccess::BlackEdition => true,
            ChallengeAccess::Code(_) => self.codes.contains(&n),
            ChallengeAccess::Linked => self
                .challenges
                .iter()
                .filter_map(|id| book.challenge(*id))
                .any(|c| c.unlocks.contains(&n)),
        })
    }
    pub fn bonus_unlocked(&self, b: &Book, condition: BonusCondition) -> bool {
        let series = || {
            b.data
                .challenges
                .iter()
                .filter(|c| {
                    matches!(
                        c.access,
                        ChallengeAccess::InitiallyOpen | ChallengeAccess::Linked
                    )
                })
                .all(|c| self.challenges.contains(&c.number))
        };
        match condition {
            BonusCondition::Career => self.stage == Stage::Complete,
            BonusCondition::Series => series(),
            BonusCondition::Challenge(n) => self.challenges.contains(&n),
            BonusCondition::Completion => {
                self.stage == Stage::Complete
                    && series()
                    && b.data
                        .ranks
                        .iter()
                        .all(|r| self.counts(r) == (r.races.len(), r.objectives.len()))
            }
        }
    }
    pub fn can_install(&self, book: &Book, part: &str, level: u8) -> bool {
        book.part_unlock(part, level).is_some_and(|n| n > self.rank)
    }
    fn validate(&self, b: &Book) -> Result<(), String> {
        let rank = b.rank(self.rank);
        let ok = match &self.stage {
            Stage::Intro(i) => {
                self.rank == 15
                    && *i < b.data.intro.len()
                    && self.cars.len() == 1
                    && self.current().and_then(|c| c.preset.as_ref()) == Some(&b.data.intro_preset)
            }
            Stage::Dealer => self.rank == 15 && self.cars.is_empty() && self.active == 0,
            Stage::Open => rank.is_some(),
            Stage::Showdown(i) => {
                rank.is_some_and(|r| *i > 0 && *i < r.showdown.len() && self.ready(r))
            }
            Stage::Markers(v) => {
                self.rank > 1
                    && rank.is_some_and(|r| {
                        v.len() < 2 && v.iter().all(|i| *i < r.rewards.len()) && self.ready(r)
                    })
            }
            Stage::Escape | Stage::Complete => self.rank == 0,
            Stage::Failed => {
                (rank.is_some() || self.rank == 0)
                    && !self.cars.is_empty()
                    && self.cars.iter().all(Ride::held)
            }
        };
        if !ok
            || self.name.is_empty()
            || self.name.len() > 24
            || (!matches!(self.stage, Stage::Dealer | Stage::Failed)
                && self.current().is_none_or(Ride::held))
            || self.cars.iter().any(|c| !c.valid(b))
            || self.codes.iter().any(|&n| {
                !b.challenge(n)
                    .is_some_and(|c| matches!(c.access, ChallengeAccess::Code(_)))
            })
            || self.challenges.iter().any(|&n| !self.unlocked(b, n))
            || self.won.iter().any(|k| !b.races.contains_key(k))
            || self.milestones.iter().any(|k| {
                !b.data
                    .ranks
                    .iter()
                    .flat_map(|r| &r.objectives)
                    .any(|o| &o.id == k)
            })
            || self.rewards.iter().any(|(&n, v)| {
                n <= self.rank
                    || b.rank(n).is_none_or(|r| {
                        v.len() != 2 || v[0] == v[1] || v.iter().any(|&i| i >= r.rewards.len())
                    })
            })
        {
            return Err("Inconsistent profile or incompatible installed career data".into());
        }
        Ok(())
    }
    fn pay(&mut self, price: u32) -> Result<(), String> {
        self.cash = self
            .cash
            .checked_sub(price.into())
            .ok_or("Insufficient cash")?;
        self.stats.spending += u64::from(price);
        Ok(())
    }
    fn earn(&mut self, value: u32) {
        self.cash += u64::from(value);
        self.stats.earnings += u64::from(value);
    }
    /// Commands return the candidate state so callers can commit it only
    /// after the corresponding save transaction has succeeded.
    pub fn act(&self, b: &Book, a: Action) -> Result<Self, String> {
        let mut next = self.clone();
        next.change(b, a)?;
        next.validate(b)?;
        Ok(next)
    }
    fn change(&mut self, b: &Book, a: Action) -> Result<(), String> {
        match a {
            Action::Unlock(code) => {
                let c=b.data.challenges.iter().find(|c|matches!(&c.access,ChallengeAccess::Code(key) if code.trim().eq_ignore_ascii_case(key))).ok_or("Unknown event code")?;
                self.codes.insert(c.number);
            }
            Action::Read(n) => {
                self.read_messages.insert(n);
            }
            Action::Purchase(model)
                if matches!(self.stage, Stage::Dealer | Stage::Open | Stage::Complete) =>
            {
                if self.lot_full() {
                    return Err("Sell a purchased car to make room in the safe house".into());
                }
                let c = b
                    .cars
                    .iter()
                    .find(|c| c.model == model && c.unlock > self.rank)
                    .ok_or("Car unavailable")?;
                self.pay(c.price)?;
                self.active = self.cars.len();
                self.cars.push(Ride::new(&model, None));
                if self.stage == Stage::Dealer {
                    self.stage = Stage::Open;
                }
            }
            Action::Choose(i) => {
                let Stage::Markers(ref mut picks) = self.stage else {
                    return Err("No pending markers".into());
                };
                let r = b.rank(self.rank).ok_or("No rival")?;
                if picks.contains(&i) || i >= r.rewards.len() {
                    return Err("Marker unavailable".into());
                }
                picks.push(i);
                let picks = picks.clone();
                match &r.rewards[i] {
                    Reward::PinkSlip => self.cars.push(Ride::new(&r.model, Some(&r.preset))),
                    Reward::Cash(value) => self.earn(*value),
                    Reward::Release => self.releases += 1,
                    Reward::JailFree => self.jail_free += 1,
                    Reward::AddStrike => self.cars[self.active].limit += 1,
                    Reward::Part(kind) => self.parts.push(kind.clone()),
                }
                if picks.len() == 2 {
                    self.rewards.insert(self.rank, picks);
                    self.rank -= 1;
                    self.stage = Stage::Open;
                }
            }
            _ if !matches!(self.stage, Stage::Open | Stage::Complete) => {
                return Err("Garage unavailable during this sequence".into())
            }
            Action::Select(i) if self.cars.get(i).is_some_and(|r| !r.held()) => self.active = i,
            Action::Sell(i) => self.sell(b, i)?,
            Action::Adjust(tuning) => self.adjust(b, tuning)?,
            Action::Tune(setting) => {
                let ride = self.cars.get_mut(self.active).ok_or("No active car")?;
                if !b.cars.iter().any(|c| c.model == ride.model) {
                    return Err("This car has a fixed transmission".into());
                }
                ride.final_drive = setting;
            }
            Action::Release(i) if self.cars.get(i).is_some_and(Ride::held) => {
                if self.releases > 0 {
                    self.releases -= 1;
                } else {
                    self.pay(crate::pursuit_career::RELEASE_FEE as u32)?;
                }
                self.cars[i].strikes = 0;
                self.stats.recovered += 1;
            }
            Action::Install(part, level) => {
                let ride = &self.cars[self.active];
                let item = b
                    .cars
                    .iter()
                    .find(|c| c.model == ride.model)
                    .into_iter()
                    .flat_map(|c| &c.upgrades)
                    .find(|u| u.part == part && u.level == level)
                    .ok_or("Incompatible upgrade")?;
                if !self.can_install(b, &part, level)
                    || level <= ride.upgrades.get(&part).copied().unwrap_or(0)
                {
                    return Err("Upgrade locked or already fitted".into());
                }
                self.pay(item.price)?;
                self.cars[self.active].upgrades.insert(part, level);
            }
            Action::BuyVisual(part, key) => {
                let ride = &self.cars[self.active];
                let item = b
                    .cars
                    .iter()
                    .find(|c| c.model == ride.model)
                    .into_iter()
                    .flat_map(|c| &c.store)
                    .find(|v| v.part == part && v.key == key)
                    .ok_or("Incompatible visual part")?;
                if !self.can_install(b, &part, item.level) || ride.visuals.get(&part) == Some(&key)
                {
                    return Err("Visual part locked or already fitted".into());
                }
                self.pay(item.price)?;
                self.cars[self.active].visuals.insert(part, key);
            }
            Action::UseVisual(i, key) if i < self.parts.len() => {
                let ride = &mut self.cars[self.active];
                let part = &self.parts[i];
                if !b
                    .cars
                    .iter()
                    .find(|c| c.model == ride.model)
                    .into_iter()
                    .flat_map(|c| &c.visuals)
                    .any(|v| v.part == *part && v.key == key)
                    || ride.visuals.get(part) == Some(&key)
                {
                    return Err("Incompatible part or already installed".into());
                }
                ride.visuals.insert(self.parts.remove(i), key);
            }
            Action::UsePart(i) if i < self.parts.len() => {
                self.cars[self.active].install_junkman(b, &self.parts[i])?;
                self.parts.remove(i);
            }
            _ => return Err("Vehicle or item unavailable".into()),
        }
        Ok(())
    }
    /// Conceal non-part markers in a stable order, including on reload.
    pub fn markers(&self, r: &Rank) -> Vec<usize> {
        let (mut hidden, visible): (Vec<_>, Vec<_>) =
            (0..r.rewards.len()).partition(|&i| !matches!(r.rewards[i], Reward::Part(_)));
        let mut x = self.seed ^ u64::from(r.rank);
        for i in (1..hidden.len()).rev() {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            hidden.swap(i, ((x >> 32) as usize) % (i + 1));
        }
        hidden.extend(visible);
        hidden
    }
}
