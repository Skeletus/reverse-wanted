//! Installed PC race definitions. The race-bin records link to objects in
//! other packages by collection ID. Package and child names alone give
//! neither the order of the route nor necessarily the mode of the event.
use super::{cstr, directory, name_hash, region, unpack, Package, Record};
use crate::{u32le, Error, Result};
use std::collections::HashMap;

pub(super) const START: u32 = 0xe43b_2ccc;
const FINISH: u32 = 0xb0a2_4adc;
const REVERSE_START: u32 = 0xfd94_5479;
const REVERSE_FINISH: u32 = 0x7c7c_f20f;
const MODE: u32 = 0x0f6b_cde1;
const NAME: u32 = 0x3e22_5ec1;
const POSITION: u32 = 0x9f74_3a0e;
const DIMENSIONS: u32 = 0x6d9e_21ad;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RaceKind {
    Sprint,
    Circuit,
    LapKnockout,
    Speedtrap,
    Drag,
    Tollbooth,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    /// Track coordinates (horizontal X,Y and height Z). Engine XYZ is (X,Z,-Y).
    pub position: [f32; 3],
    /// Rotation about track Z in degrees from +X. Radius triggers have no heading.
    pub heading_deg: f32,
    /// Local Y dimension, diameter for a speed camera, zero for a grid marker.
    pub width: f32,
    /// TimeBonus of this checkpoint, including inherited values.
    pub bonus_s: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrafficSpawn {
    /// Authored trigger center in the same track coordinates as Gate.
    pub position: [f32; 3],
    pub heading_deg: f32,
    pub radius: f32,
    /// TrafficCharacter.CarType, uppercased for the vehicle catalog.
    pub model: String,
    pub target: [f32; 3],
    /// Raw InitialSpeed. Unit conversion has not been verified.
    pub initial_speed: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RaceEvent {
    /// Qualified key accepted by the existing navigation event resolver.
    pub name: String,
    /// EventID, e.g. 15.2.1.
    pub code: String,
    pub kind: RaceKind,
    pub laps: u8,
    /// Opponent collection names, in the order of the Opponents array.
    pub opponents: Vec<String>,
    /// PresetRide names keyed by opponent slot. Generic opponents omit the
    /// preset and require a separate car-selection policy.
    pub opponent_presets: Vec<Option<String>>,
    /// Per-character spawn overrides for scripted starts. The ordinary
    /// formation uses the race's startgrid instead.
    pub opponent_starts: Vec<Option<Gate>>,
    /// SkillLevel for each entry of opponents, including shared characters.
    pub skills: Vec<u8>,
    /// Largest character scalar used to seed the career vehicle search,
    /// before the player-performance comparison at 0x60d580.
    pub performance_floor: f32,
    pub start: Gate,
    pub finish: Gate,
    /// Optional alternate start and finish, distinct from separately defined reverse events.
    pub reverse: Option<[Gate; 2]>,
    /// Ordered, sparse route anchors. Time-bonus checkpoints occur in this array.
    pub checkpoints: Vec<Gate>,
    /// Separate SpeedTrapList. Camera order and checkpoint order are independent.
    pub speedtraps: Vec<Gate>,
    /// Score units per second of deficit on the native mode-five score path.
    pub speed_penalty_per_s: f32,
    pub initial_time_s: f32,
    /// Total RaceLength for the event, zero where the class default is used.
    pub length_m: f32,
    /// Career bin containing the definition, falling back to the event code.
    pub bin: u8,
    pub traffic_level: u8,
    /// Initial ambient traffic level from 0x60dbd0. Scripted traffic is separate.
    pub effective_traffic_level: u8,
    /// Scripted drag traffic, separate from ambient traffic.
    pub traffic_spawns: Vec<TrafficSpawn>,
    pub cops_in_race: bool,
    pub cop_density: u8,
    /// Authored cap. Some records allow values above the standard pursuit range.
    pub max_heat: u8,
    /// Zero means no forced starting heat.
    pub forced_heat: u8,
    pub difficulty_level: u8,
    pub catch_up: bool,
    /// The career branch only selects the event curve when this is true.
    pub catch_up_override: bool,
    pub catch_up_skill: f32,
    pub boss: bool,
    pub cash: u32,
}

impl RaceEvent {
    /// Resolve TRACKNAME_ labels from a supplied language table. A number
    /// of challenges, intro fragments and test events have no track label.
    pub fn track_name(&self, language: &[u8]) -> Option<String> {
        let key = b"TRACKNAME_"
            .iter()
            .copied()
            .chain(self.code.bytes().map(|c| match c {
                b'.' => b'_',
                _ => c.to_ascii_uppercase(),
            }))
            .fold(u32::MAX, |h, c| {
                h.wrapping_mul(33).wrapping_add(u32::from(c))
            });
        crate::language::ascii_label(language, key).ok()
    }
}

#[derive(Clone, Copy)]
pub(super) struct Entry<'a> {
    package_name: &'a str,
    pub(super) pack: &'a Package<'a>,
    pub(super) record: &'a Record<'a>,
}

pub(super) struct Index<'a>(pub(super) HashMap<u32, Entry<'a>>);

impl<'a> Index<'a> {
    pub(super) fn get(&self, id: u32) -> Result<Entry<'a>> {
        self.0
            .get(&id)
            .copied()
            .ok_or(Error("missing gameplay collection reference"))
    }

    /// Defaults for lap counts, dimensions, skill and timers live on the
    /// parent collections in gpcore. Keep the owning package for relocation.
    pub(super) fn owner(&self, mut entry: Entry<'a>, key: u32) -> Result<Option<Entry<'a>>> {
        for _ in 0..16 {
            if entry.record.optional(key)?.is_some() {
                return Ok(Some(entry));
            }
            if entry.record.parent == 0 {
                return Ok(None);
            }
            entry = self.get(entry.record.parent)?;
        }
        Err(Error("cycle or excessive gameplay inheritance"))
    }

    pub(super) fn word(&self, entry: Entry<'a>, key: u32) -> Result<u32> {
        let owner = self
            .owner(entry, key)?
            .ok_or(Error("missing race attribute"))?;
        Ok(owner.record.field(key)?.1)
    }

    fn percentage(&self, entry: Entry<'a>, key: &str) -> Result<u8> {
        let value = self.word(entry, name_hash(key))?;
        if value > 100 {
            return Err(Error("invalid race percentage"));
        }
        Ok(value as u8)
    }

    pub(super) fn gate(&self, id: u32, expected: &str) -> Result<Gate> {
        let entry = self.get(id)?;
        let class = entry.record.parent;
        let time_bonus = class == name_hash("time_bonus_checkpoint");
        if class != name_hash(expected)
            && !(expected == "checkpoint" && (time_bonus || class == name_hash("proxy_checkpoint")))
        {
            return Err(Error("unexpected race marker class"));
        }
        let position = entry.vector(POSITION)?;
        let marker = matches!(expected, "startgrid" | "carmarker");
        let (heading_deg, width) = if expected == "speedtrap" {
            (
                0.,
                2. * f32::from_bits(self.word(entry, name_hash("Radius"))?),
            )
        } else {
            let width = if marker {
                0.
            } else {
                self.owner(entry, DIMENSIONS)?
                    .ok_or(Error("missing race gate dimensions"))?
                    .vector(DIMENSIONS)?[1]
            };
            (
                f32::from_bits(self.word(entry, name_hash("Rotation"))?),
                width,
            )
        };
        let bonus_s = if time_bonus {
            self.word(entry, name_hash("TimeBonus"))? as f32
        } else {
            0.
        };
        if !heading_deg.is_finite()
            || !(0.0..=1000.).contains(&width)
            || (width == 0. && !marker)
            || bonus_s > 3600.
        {
            return Err(Error("invalid race gate"));
        }
        Ok(Gate {
            position,
            heading_deg,
            width,
            bonus_s,
        })
    }

    fn traffic_spawn(&self, id: u32) -> Result<TrafficSpawn> {
        let trigger = self.get(id)?;
        let target = self.get(self.word(trigger, name_hash("TargetMarker"))?)?;
        let vehicle = self.get(self.word(trigger, name_hash("TrafficCharacter"))?)?;
        let model = vehicle.text(name_hash("CarType"))?.to_ascii_uppercase();
        let radius = f32::from_bits(self.word(trigger, name_hash("Radius"))?);
        let heading_deg = f32::from_bits(self.word(trigger, name_hash("Rotation"))?);
        let initial_speed = f32::from_bits(self.word(trigger, name_hash("InitialSpeed"))?);
        if trigger.record.parent != name_hash("trafficspawntrigger")
            || vehicle.record.parent != name_hash("character")
            || target.record.parent != name_hash("marker")
            || !heading_deg.is_finite()
            || !(0.1..=1000.).contains(&radius)
            || !(0.0..=500.).contains(&initial_speed)
            || model.is_empty()
            || !model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(Error("invalid drag traffic trigger"));
        }
        Ok(TrafficSpawn {
            position: trigger.vector(POSITION)?,
            target: target.vector(POSITION)?,
            heading_deg,
            radius,
            model,
            initial_speed,
        })
    }

    fn event(&self, entry: Entry<'a>) -> Result<RaceEvent> {
        let record = entry.record;
        // Four introductory sprints and two knockout races inherit from
        // circuit but supply explicit mode strings. Some test events supply
        // an empty mode string. In that case the class still determines play.
        let mode = self
            .owner(entry, MODE)?
            .ok_or(Error("missing race mode"))?
            .text(MODE)?;
        let kind = match mode {
            "p2p" => RaceKind::Sprint,
            "circuit" => RaceKind::Circuit,
            "knockout" => RaceKind::LapKnockout,
            "speedtrap" => RaceKind::Speedtrap,
            "drag" => RaceKind::Drag,
            "tollbooth" => RaceKind::Tollbooth,
            "" if record.parent == name_hash("p2p") => RaceKind::Sprint,
            "" if record.parent == name_hash("circuit") => RaceKind::Circuit,
            "" if record.parent == name_hash("speedtraprace") => RaceKind::Speedtrap,
            _ => return Err(Error("unknown race mode")),
        };
        let code = entry.text(name_hash("EventID"))?.to_owned();
        let package = entry.package_name;
        let bin = package
            .strip_prefix("race_bin_")
            .and_then(|s| s.parse().ok())
            .or_else(|| code.split('.').next()?.parse().ok())
            .unwrap_or(0);
        let name = entry.qualified_name()?;
        let start = self.gate(record.field(START)?.1, "startgrid")?;
        let finish = self.gate(record.field(FINISH)?.1, "finishline")?;
        let reverse = match (
            record.optional(REVERSE_START)?,
            record.optional(REVERSE_FINISH)?,
        ) {
            (Some((_, a)), Some((_, b))) => {
                Some([self.gate(a, "startgrid")?, self.gate(b, "finishline")?])
            }
            (None, None) => None,
            _ => return Err(Error("incomplete reverse grid")),
        };
        let gates = |key, class| -> Result<Vec<Gate>> {
            entry
                .references(name_hash(key))?
                .into_iter()
                .map(|id| self.gate(id, class))
                .collect()
        };
        let checkpoints = gates("Checkpoint", "checkpoint")?;
        let speedtraps = gates("SpeedTrapList", "speedtrap")?;
        let speed_penalty_per_s = if kind == RaceKind::Speedtrap {
            self.word(entry, 0x26fd_42b0)? as f32
        } else {
            0.
        };
        let mut opponents = Vec::new();
        let mut opponent_presets = Vec::new();
        let mut opponent_starts = Vec::new();
        let mut skills = Vec::new();
        let mut performance_floor = 0.0_f32;
        for id in entry.references(name_hash("Opponents"))? {
            let driver = self.get(id)?;
            let floor = f32::from_bits(self.word(driver, 0xb1ec_e070)?);
            if !(0.0..=1.).contains(&floor) {
                return Err(Error("invalid character performance"));
            }
            performance_floor = performance_floor.max(floor);
            opponents.push(driver.text(NAME)?.to_owned());
            let marker = self.word(driver, 0xfb84_be75)?;
            opponent_starts.push(
                (marker != 0)
                    .then(|| self.gate(marker, "carmarker"))
                    .transpose()?,
            );
            let preset = name_hash("PresetRide");
            opponent_presets.push(
                driver
                    .record
                    .optional(preset)?
                    .map(|_| driver.text(preset).map(str::to_owned))
                    .transpose()?,
            );
            skills.push(self.percentage(driver, "SkillLevel")?);
        }
        let laps = self.word(entry, name_hash("NumLaps"))?;
        let initial_time_s = f32::from_bits(self.word(entry, name_hash("TimeLimit"))?);
        let length_m = f32::from_bits(self.word(entry, name_hash("RaceLength"))?);
        let catch_up_key = name_hash("CatchUpSkill");
        let catch_up_skill = self
            .owner(entry, catch_up_key)?
            .ok_or(Error("missing CatchUpSkill"))?
            .text(catch_up_key)?
            .parse()
            .map_err(|_| Error("invalid CatchUpSkill"))?;
        let cash = f32::from_bits(self.word(entry, name_hash("CashValue"))?);
        let traffic_level = self.percentage(entry, "TrafficLevel")?;
        let traffic_spawns = entry
            .references(0xfdfe_1c3e)?
            .into_iter()
            .map(|id| self.traffic_spawn(id))
            .collect::<Result<_>>()?;
        let effective_traffic_level = match self.word(entry, 0x5e16_1bba)? {
            _ if kind == RaceKind::Drag => 0,
            0 => traffic_level,
            level @ 1..=100 => level as u8,
            _ => return Err(Error("invalid ambient traffic override")),
        };
        // MaxHeatLevel is stored as float but ForceHeatLevel is an integer.
        let max_heat = f32::from_bits(self.word(entry, name_hash("MaxHeatLevel"))?);
        let forced_heat = self.word(entry, name_hash("ForceHeatLevel"))?;
        if !(1..=255).contains(&laps)
            || !(0.0..=10.).contains(&max_heat)
            || max_heat.fract() != 0.
            || forced_heat > 10
            || !(0.0..=86400.).contains(&initial_time_s)
            || !(0.0..=1_000_000.).contains(&length_m)
            || !(0.0..=1.).contains(&catch_up_skill)
            || !cash.is_finite()
            || cash < 0.
            || (kind == RaceKind::Tollbooth && initial_time_s == 0.)
            || (kind == RaceKind::Speedtrap && speedtraps.is_empty())
        {
            return Err(Error("invalid race configuration"));
        }
        Ok(RaceEvent {
            name,
            code,
            kind,
            laps: laps as u8,
            opponents,
            opponent_presets,
            opponent_starts,
            skills,
            performance_floor,
            start,
            finish,
            reverse,
            checkpoints,
            speedtraps,
            speed_penalty_per_s,
            initial_time_s,
            length_m,
            bin,
            traffic_level,
            effective_traffic_level,
            traffic_spawns,
            cops_in_race: self.word(entry, name_hash("CopsInRace"))? != 0,
            cop_density: self.percentage(entry, "CopDensity")?,
            max_heat: max_heat as u8,
            forced_heat: forced_heat as u8,
            difficulty_level: self.percentage(entry, "DifficultyLevel")?,
            catch_up: self.word(entry, name_hash("CatchUp"))? != 0,
            catch_up_override: self.word(entry, name_hash("CatchUpOverride"))? != 0,
            catch_up_skill,
            boss: self.word(entry, name_hash("BossRace"))? != 0,
            cash: cash as u32,
        })
    }
}

/// Join a PresetRide to a vehicle model using the same GLOBALB.BUN rows
/// as the M1 livery probe. These bindings say nothing about upgrades.
pub fn preset_models(global_b: &[u8]) -> Result<HashMap<String, String>> {
    Ok(presets(global_b)?
        .into_iter()
        .map(|(name, preset)| (name, preset.model))
        .collect())
}

/// Part keys in the local GLOBALB vehicle preset table. A zero key is absent.
#[derive(Debug, Clone, Default)]
pub struct Preset {
    pub model: String,
    pub body: u32,
    pub hood: u32,
    pub paint: u32,
    pub vinyl: u32,
    pub spoiler: u32,
    pub roof: u32,
    pub rims: u32,
}

pub fn presets(global_b: &[u8]) -> Result<HashMap<String, Preset>> {
    const STRIDE: usize = 0x290;
    let mut presets = None;
    for chunk in crate::chunk::Chunks::new(global_b) {
        let chunk = chunk?;
        if chunk.id == 0x30220 && presets.replace(chunk.payload).is_some() {
            return Err(Error("duplicate vehicle preset chunk"));
        }
    }
    let data = presets.ok_or(Error("missing vehicle preset chunk"))?;
    let (rows, remainder) = data.as_chunks::<STRIDE>();
    if rows.is_empty() || !remainder.is_empty() {
        return Err(Error("invalid vehicle preset rows"));
    }
    let mut models = HashMap::new();
    for row in rows {
        let model = cstr(&row[8..40], 0)?;
        let preset = cstr(&row[40..72], 0)?;
        if model.is_empty()
            || !model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || preset.is_empty()
            || !preset.is_ascii()
            || models.contains_key(preset)
        {
            return Err(Error("invalid or duplicate vehicle preset"));
        }
        let key = |at: usize| u32::from_le_bytes(row[at..at + 4].try_into().unwrap());
        models.insert(preset.to_owned(), Preset {
            model: model.to_owned(),
            body: key(0xbc),
            hood: key(0x15c),
            paint: key(0x190),
            vinyl: key(0x194),
            spoiler: key(0x110),
            roof: key(0x158),
            rims: key(0x168),
        });
    }
    Ok(models)
}

impl<'a> Entry<'a> {
    pub(super) fn text(self, key: u32) -> Result<&'a str> {
        let (slot, _) = self.record.field(key)?;
        cstr(self.pack.data, self.pack.relocate(0, slot)?)
    }

    pub(super) fn qualified_name(self) -> Result<String> {
        let raw = self.text(NAME)?;
        let package = self.package_name;
        if name_hash(raw) == self.record.id {
            return Ok(if package == "gpcore" {
                format!("{package}/{raw}")
            } else {
                raw.to_owned()
            });
        }
        // One bin-11 Name is truncated. Accept its package filename only
        // when the reconstructed qualified name hashes to the stored ID.
        let name = format!("{package}/{}", self.text(0x93fd_9fda)?);
        if name_hash(&name) != self.record.id {
            return Err(Error("race name does not match collection"));
        }
        Ok(name)
    }

    pub(super) fn vector(self, key: u32) -> Result<[f32; 3]> {
        let p = self.pack.relocate(0, self.record.pointer(key)?)?;
        let bytes = region(self.pack.data, p, 12)?;
        let v = [0, 4, 8].map(|i| f32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()));
        if !v.iter().all(|x| x.is_finite() && x.abs() < 1_000_000.) {
            return Err(Error("invalid race vector"));
        }
        Ok(v)
    }

    pub(super) fn references(self, key: u32) -> Result<Vec<u32>> {
        if self.record.optional(key)?.is_none() {
            return Ok(Vec::new());
        }
        let p = self.pack.relocate(0, self.record.pointer(key)?)?;
        let header = region(self.pack.data, p, 8)?;
        let n = u32le(header, 0)?;
        if n >> 16 != n & 0xffff || n & 0xffff > 1024 || u32le(header, 4)? != 4 {
            return Err(Error("invalid race reference array"));
        }
        let data = region(self.pack.data, p + 8, (n & 0xffff) as usize * 4)?;
        Ok(data
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_le_bytes)
            .collect())
    }
}

/// Keep borrowed package data alive while either reader joins across packages.
pub(super) fn with_index<T>(
    gameplay: &[u8],
    read: impl FnOnce(&Index<'_>) -> Result<T>,
) -> Result<T> {
    let (directory, names) = directory(gameplay)?;
    let mut packs = Vec::new();
    for row in directory.as_chunks::<20>().0 {
        let name = cstr(names, u32le(row, 0)? as usize)?;
        packs.push((name, unpack(gameplay, row, |_, _| true)?));
    }
    let mut index = Index(HashMap::new());
    for (package_name, pack) in &packs {
        for record in &pack.selected {
            let entry = Entry {
                package_name,
                pack,
                record,
            };
            if index.0.insert(record.id, entry).is_some() {
                return Err(Error("duplicate gameplay collection"));
            }
        }
    }
    read(&index)
}

/// Read the installed GLOBAL/gameplay.bin. Non-racing pursuit challenges
/// and movie shells lack the race mode ancestry and are intentionally excluded.
pub fn catalog(gameplay: &[u8]) -> Result<Vec<RaceEvent>> {
    let classes = [
        "p2p",
        "circuit",
        "lapknockout",
        "speedtraprace",
        "drag",
        "tollboothrace",
    ]
    .map(name_hash);
    with_index(gameplay, |index| {
        let mut events = Vec::new();
        for &entry in index.0.values() {
            if classes.contains(&entry.record.parent) && entry.record.optional(START)?.is_some() {
                events.push(index.event(entry)?);
            }
        }
        events.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(events)
    })
}
