//! Career progression graph. Event keys are qualified names for the race and
//! world readers. Positions use the same track coordinate system as race gates.
use super::races::{self, Entry, Gate, Index};
use super::{cstr, name_hash, BARRIER_GROUPS};
use crate::{Error, Result};
use std::collections::{BTreeMap, HashMap, HashSet};

const NAME: u32 = 0x3e22_5ec1;
const BIN: u32 = 0x6ce2_3062;
const CHILDREN: u32 = 0x916e_0e78;
const EVENTS: u32 = 0xa7ef_40ef;
const SHOWDOWN: u32 = 0xd5a1_74aa;
const NEXT: u32 = 0x6427_3c71;
const STAT: u32 = 0x704f_72e8;
const PLAYER_PRESET: u32 = 0xc0ee_b909;
const HEAT: u32 = 0xe421_1f4f;

#[derive(Clone, Debug, PartialEq)]
pub struct CareerCatalog {
    /// Career order, 15 through 1.
    pub ranks: Vec<Rank>,
    pub challenges: Vec<Challenge>,
    pub bonus_cars: Vec<BonusCar>,
    pub sites: Vec<Site>,
    pub intro: Vec<String>,
    pub intro_preset: String,
    /// Plane triggers and vehicle markers keyed by "gpcore/event/role".
    pub triggers: BTreeMap<String, Gate>,
    pub finale: Finale,
    /// Leading and trailing movie identifiers, keyed by qualified event name.
    pub movies: BTreeMap<String, String>,
    pub end_movies: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rank {
    pub rank: u8,
    /// Boss collection until localized, then the driver's alias.
    pub name: String,
    pub full_name: String,
    pub strength: String,
    pub bio: String,
    pub preset: String,
    pub model: String,
    pub wins: u8,
    pub milestones: u8,
    pub bounty: u32,
    pub heat: u8,
    pub races: Vec<String>,
    pub showdown: Vec<String>,
    pub objectives: Vec<Objective>,
    pub rewards: Vec<Reward>,
    pub unlocks: Vec<Upgrade>,
    pub barriers: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reward {
    PinkSlip,
    Cash(u32),
    AddStrike,
    Release,
    JailFree,
    Part(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upgrade {
    pub part: String,
    pub level: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectiveKind {
    CopsDamaged,
    Bounty,
    CostToState,
    Infractions,
    Roadblocks,
    Spikes,
    EvasionTime,
    Duration,
    Speed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Objective {
    pub id: String,
    pub kind: ObjectiveKind,
    /// Seconds for time objectives, km/h for cameras.
    pub target: u32,
    pub bounty: u32,
    pub start: Gate,
    pub camera: Option<Gate>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Challenge {
    /// One-based position in the authored series, separate from EventID.
    pub number: u8,
    /// Authored language label index. The series alternates two sublists.
    pub label: u8,
    pub access: ChallengeAccess,
    pub unique_parts: bool,
    pub title: String,
    pub description: String,
    pub event: Option<String>,
    pub objective: Option<Objective>,
    pub start: Gate,
    pub heat: u8,
    pub heat_cap: u8,
    pub police: Option<PoliceGrid>,
    pub preset: String,
    pub model: String,
    pub unlocks: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChallengeAccess {
    InitiallyOpen,
    Linked,
    Code(String),
    BlackEdition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BonusCar {
    pub preset: String,
    pub model: String,
    pub condition: BonusCondition,
    pub hint: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BonusCondition {
    Challenge(u8),
    Series,
    Career,
    Completion,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoliceGrid {
    pub model: String,
    pub starts: Vec<Gate>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteKind {
    Safehouse,
    Dealer,
    Shop,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub id: String,
    pub kind: SiteKind,
    pub rank: u8,
    pub gate: Gate,
    pub spawn: Gate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finale {
    pub id: String,
    pub start: Gate,
    pub heat: u8,
    pub preset: String,
    pub cash: u32,
    pub police: PoliceGrid,
    pub win: Gate,
    pub lose: Gate,
    pub barrier: Gate,
}

fn frontend_key(label: &str) -> u32 {
    label
        .bytes()
        .fold(u32::MAX, |h, c| h.wrapping_mul(33).wrapping_add(c.into()))
}

fn english_text(english: &[u8], label: &str) -> Result<String> {
    crate::language::english_label(english, frontend_key(label))
}

// The executable's label selector at 0x7a3c00 compares frontend preset
// hashes and returns the corresponding CARLOT_BONUSCAR_UNLOCK_MSG key.
const BONUS_HINTS: [(u32, u32, BonusCondition); 4] = [
    (0xcb6a_af2f, 0xbd8b_ac91, BonusCondition::Challenge(68)),
    (0x2cf3_85b2, 0xbd8b_ac92, BonusCondition::Series),
    (0x03a9_4520, 0xbd8b_ac93, BonusCondition::Career),
    (0x2cf3_70f0, 0xbd8b_ac94, BonusCondition::Completion),
];

fn bonus_cars(models: &HashMap<String, String>) -> Result<Vec<BonusCar>> {
    BONUS_HINTS
        .into_iter()
        .map(|(key, _, condition)| {
            let mut found = models
                .iter()
                .filter(|(preset, _)| frontend_key(preset) == key);
            let (preset, model) = found.next().ok_or(Error("missing bonus car preset"))?;
            if found.next().is_some() {
                return Err(Error("ambiguous bonus car preset"));
            }
            Ok(BonusCar {
                preset: preset.clone(),
                model: model.clone(),
                condition,
                hint: String::new(),
            })
        })
        .collect()
}

impl CareerCatalog {
    /// Resolve names from the supplied English table, independently of
    /// collection names (several are early development names).
    pub fn localize(&mut self, english: &[u8]) -> Result<()> {
        for rank in &mut self.ranks {
            let label = |suffix: &str| {
                english_text(
                    english,
                    &format!("BLACKLIST_RIVAL_{:02}_{suffix}", rank.rank),
                )
            };
            rank.name = label("AKA")?;
            rank.full_name = label("NAME")?;
            rank.strength = label("STRENGTH")?;
            rank.bio = label("BIO")?;
        }
        for challenge in &mut self.challenges {
            let key = format!("CHALLENGE_SERIES_DESC_{:02}", challenge.label);
            challenge.title = english_text(english, &format!("{key}_HEADER"))?;
            let mut text = english_text(english, &key)?;
            if let Some(goal) = &challenge.objective {
                let value = if matches!(
                    goal.kind,
                    ObjectiveKind::EvasionTime | ObjectiveKind::Duration
                ) {
                    // The supplied English challenge prompts use minutes.
                    (goal.target as f64 / 60.).to_string()
                } else {
                    goal.target.to_string()
                };
                text = text.replace("%s", &value);
            }
            challenge.description = text;
        }
        for car in &mut self.bonus_cars {
            let (_, key, _) = BONUS_HINTS
                .iter()
                .find(|row| row.2 == car.condition)
                .ok_or(Error("unknown bonus car condition"))?;
            car.hint = crate::language::english_label(english, *key)?;
        }
        Ok(())
    }
}

fn small(value: u32) -> Result<u8> {
    u8::try_from(value).map_err(|_| Error("career value exceeds byte range"))
}

fn integral(bits: u32) -> Result<u32> {
    let n = f32::from_bits(bits);
    if !(0.0..=16_777_216.).contains(&n) || n.fract() != 0. {
        return Err(Error("invalid integral career value"));
    }
    Ok(n as u32)
}

fn width(value: f32) -> Result<f32> {
    if !(0.1..=1000.).contains(&value) {
        return Err(Error("invalid career trigger width"));
    }
    Ok(value)
}

fn vehicle(
    entry: Entry<'_>,
    key: u32,
    models: &HashMap<String, String>,
) -> Result<(String, String)> {
    let preset = entry.text(key)?.to_ascii_uppercase();
    let model = models
        .get(&preset)
        .ok_or(Error("missing career vehicle preset"))?;
    Ok((preset, model.clone()))
}

impl<'a> Index<'a> {
    fn marker(&self, entry: Entry<'a>, width: f32) -> Result<Gate> {
        let heading_deg = f32::from_bits(self.word(entry, name_hash("Rotation"))?);
        if !heading_deg.is_finite() {
            return Err(Error("invalid career marker heading"));
        }
        Ok(Gate {
            position: entry.vector(name_hash("Position"))?,
            heading_deg,
            width,
            bonus_s: 0.,
        })
    }

    fn linked(&self, entry: Entry<'a>, key: u32) -> Result<Vec<Entry<'a>>> {
        let ids = entry.references(key)?;
        let mut unique = HashSet::new();
        ids.into_iter()
            .map(|id| {
                if !unique.insert(id) {
                    return Err(Error("duplicate career array reference"));
                }
                self.get(id)
            })
            .collect()
    }

    fn plane(&self, entry: Entry<'a>) -> Result<Gate> {
        self.marker(
            entry,
            width(f32::from_bits(self.word(entry, 0x5816_c1fc)?))?,
        )
    }

    fn start_grid(&self, entry: Entry<'a>) -> Result<Gate> {
        self.gate(entry.record.field(races::START)?.1, "startgrid")
    }

    fn stat(&self, entry: Entry<'a>) -> Result<ObjectiveKind> {
        // An override can change the objective even if the collection
        // still carries an unrelated name and parent class.
        let owner = self
            .owner(entry, STAT)?
            .ok_or(Error("missing pursuit stat"))?;
        Ok(match owner.text(STAT)? {
            "cops_damaged" => ObjectiveKind::CopsDamaged,
            "bounty_in_pursuit" => ObjectiveKind::Bounty,
            "cost_to_state_in_pursuit" => ObjectiveKind::CostToState,
            "total_infractions" => ObjectiveKind::Infractions,
            "roadblocks_dodged" => ObjectiveKind::Roadblocks,
            "tire_spikes_dodged" => ObjectiveKind::Spikes,
            "pursuit_evasion_time" => ObjectiveKind::EvasionTime,
            "pursuit_length" => ObjectiveKind::Duration,
            _ => return Err(Error("unknown pursuit stat")),
        })
    }

    fn objectives(&self, rank: u8) -> Result<Vec<Objective>> {
        let mut objectives = Vec::new();
        for group in ["milestones", "speedtraps"] {
            let folder = self.get(name_hash(&format!("{group}/bin_{rank:02}")))?;
            for entry in self.linked(folder, CHILDREN)? {
                if entry.record.parent == name_hash("taggedcarmarker") {
                    continue;
                }
                if entry.record.field(BIN)?.1 != u32::from(rank) {
                    return Err(Error("objective assigned to wrong rank"));
                }
                let spawn = self.get(entry.record.field(0xddf4_11f5)?.1)?;
                let (kind, key, camera) = if group == "speedtraps" {
                    let gate = self.gate(entry.record.id, "speedtrap")?;
                    (ObjectiveKind::Speed, 0xc371_0777, Some(gate))
                } else {
                    (self.stat(entry)?, 0x8445_af47, None)
                };
                let target = integral(entry.record.field(key)?.1)?;
                if target == 0 {
                    return Err(Error("zero milestone target"));
                }
                objectives.push(Objective {
                    id: entry.text(NAME)?.to_owned(),
                    kind,
                    target,
                    bounty: entry.record.field(0x8e19_04c7)?.1,
                    start: self.marker(spawn, 0.)?,
                    camera,
                });
            }
        }
        Ok(objectives)
    }

    fn reward(&self, entry: Entry<'a>) -> Result<Reward> {
        let class = self.get(entry.record.parent)?;
        Ok(match class.text(NAME)? {
            "reward_pink_slip" => Reward::PinkSlip,
            "reward_out_of_jail_free" => Reward::JailFree,
            "reward_release_car_from_impound" => Reward::Release,
            "reward_add_impound_box" => Reward::AddStrike,
            "reward_cash_bonus" => Reward::Cash(integral(entry.record.field(0xab01_79f4)?.1)?),
            name if class.record.parent == name_hash("reward_backroom") => {
                let part = match name {
                    "reward_body" => "bodykit",
                    "reward_vinyl" => "vinyls",
                    _ => name
                        .strip_prefix("reward_")
                        .ok_or(Error("invalid reward part"))?,
                };
                Reward::Part(part.to_owned())
            }
            _ => return Err(Error("unknown career reward")),
        })
    }

    fn upgrade(&self, entry: Entry<'a>) -> Result<Upgrade> {
        let class = self.get(entry.record.parent)?;
        let part = class
            .text(NAME)?
            .strip_prefix("upgrade_")
            .ok_or(Error("invalid upgrade"))?;
        Ok(Upgrade {
            part: part.to_owned(),
            level: small(entry.record.field(0xd267_facc)?.1)?,
        })
    }

    fn sites(&self) -> Result<Vec<Site>> {
        let mut sites = Vec::new();
        for (name, kind) in [
            ("safehouse", SiteKind::Safehouse),
            ("carlot", SiteKind::Dealer),
            ("customshop", SiteKind::Shop),
        ] {
            let menu = self.get(name_hash(&format!("menu_gate_{name}")))?;
            for entry in self.linked(menu, 0x6489_3da8)? {
                let rank = small(entry.record.field(BIN)?.1)?;
                if entry.record.parent != name_hash(&format!("zone_{name}"))
                    || !(1..=16).contains(&rank)
                {
                    return Err(Error("invalid career site"));
                }
                sites.push(Site {
                    id: entry.text(NAME)?.to_owned(),
                    kind,
                    rank,
                    gate: Gate {
                        position: entry.vector(name_hash("Position"))?,
                        heading_deg: 0.,
                        width: width(
                            2. * f32::from_bits(entry.record.field(name_hash("Radius"))?.1),
                        )?,
                        bonus_s: 0.,
                    },
                    spawn: self.marker(self.get(entry.record.field(0x2241_f4cd)?.1)?, 0.)?,
                });
            }
        }
        Ok(sites)
    }

    fn police_grid(&self, entry: Entry<'a>) -> Result<PoliceGrid> {
        let key = 0xd686_d61e;
        let model = self
            .owner(entry, key)?
            .ok_or(Error("missing police vehicle"))?
            .text(key)?
            .to_ascii_uppercase();
        let starts: Vec<_> = self
            .linked(entry, 0xf124_b151)?
            .into_iter()
            .map(|car| {
                if car.record.parent != name_hash("carmarker")
                    && car.record.parent != name_hash("taggedcarmarker")
                {
                    return Err(Error("invalid pursuit vehicle marker"));
                }
                self.marker(car, 0.)
            })
            .collect::<Result<_>>()?;
        if starts.is_empty()
            || starts.len() > 64
            || model.is_empty()
            || !model
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err(Error("invalid pursuit grid"));
        }
        Ok(PoliceGrid { model, starts })
    }

    fn challenges(&self, models: &HashMap<String, String>) -> Result<Vec<Challenge>> {
        let order = self.linked(self.get(name_hash("race_bin_challenge"))?, EVENTS)?;
        let mut challenges = Vec::new();
        for (i, &entry) in order.iter().enumerate() {
            let number = u8::try_from(i + 1).map_err(|_| Error("too many challenges"))?;
            let (preset, model) = vehicle(entry, PLAYER_PRESET, models)?;
            let start = self.start_grid(entry)?;
            let heat = small(self.word(entry, HEAT)?)?;
            let heat_cap = small(integral(self.word(entry, name_hash("MaxHeatLevel"))?)?)?;
            // As in RaceEvent, one race inherits a cap of 10 from basicrace.
            if heat > heat_cap || heat_cap > 10 {
                return Err(Error("invalid challenge heat range"));
            }
            let unlocks = self
                .linked(entry, 0xfc89_95c8)?
                .iter()
                .map(|next| {
                    let n = order
                        .iter()
                        .position(|other| other.record.id == next.record.id)
                        .ok_or(Error("missing challenge unlock"))?;
                    if n <= i {
                        return Err(Error("cycle or backward challenge unlock"));
                    }
                    u8::try_from(n + 1).map_err(|_| Error("invalid challenge unlock"))
                })
                .collect::<Result<_>>()?;
            let id = entry.qualified_name()?;
            let label = small(entry.record.field(0xdb89_ab5c)?.1)?;
            let initial = entry
                .record
                .optional(0xea85_5eaf)?
                .is_some_and(|(_, v)| v == 1);
            let access = if entry
                .record
                .optional(0x6375_84fe)?
                .is_some_and(|(_, v)| v == 1)
            {
                ChallengeAccess::BlackEdition
            } else if initial {
                ChallengeAccess::InitiallyOpen
            } else if label == 31 && id.ends_with("/challenge_burgerking") {
                // The supplied executable's special event code at 0x8f8520
                // matches this collection suffix. It has no incoming links.
                ChallengeAccess::Code("burgerking".into())
            } else {
                ChallengeAccess::Linked
            };
            let unique_parts = matches!(access, ChallengeAccess::Code(_));
            let (event, objective) = if entry.record.optional(0x4e90_219d)?.is_some() {
                let target = integral(entry.record.field(0x4e90_219d)?.1)?;
                if target == 0 || !(1..=7).contains(&heat) {
                    return Err(Error("invalid pursuit challenge"));
                }
                (
                    None,
                    Some(Objective {
                        id,
                        kind: self.stat(entry)?,
                        target,
                        bounty: 0,
                        start,
                        camera: None,
                    }),
                )
            } else {
                (Some(id), None)
            };
            challenges.push(Challenge {
                number,
                label,
                access,
                unique_parts,
                title: String::new(),
                description: String::new(),
                heat_cap,
                police: objective
                    .as_ref()
                    .map(|_| self.police_grid(entry))
                    .transpose()?,
                event,
                objective,
                start,
                heat,
                preset,
                model,
                unlocks,
            });
        }
        Ok(challenges)
    }

    fn finale(&self, entry: Entry<'a>, models: &HashMap<String, String>) -> Result<Finale> {
        let id = entry.qualified_name()?;
        let children = self.linked(entry, CHILDREN)?;
        let child = |role| {
            let key = name_hash(&format!("{id}/{role}"));
            children
                .iter()
                .copied()
                .find(|e| e.record.id == key)
                .ok_or(Error("missing final pursuit marker"))
        };
        let lose = child("lose_trigger")?;
        let (preset, _) = vehicle(entry, PLAYER_PRESET, models)?;
        Ok(Finale {
            start: self.start_grid(entry)?,
            police: self.police_grid(entry)?,
            heat: small(entry.record.field(HEAT)?.1)?,
            cash: integral(entry.record.field(name_hash("CashValue"))?.1)?,
            preset,
            win: self.plane(child("win_trigger")?)?,
            barrier: self.plane(child("barrier_area")?)?,
            lose: self.marker(lose, width(lose.vector(name_hash("Dimensions"))?[1])?)?,
            id,
        })
    }

    fn rank(&self, rank: u8, models: &HashMap<String, String>, finale: &Finale) -> Result<Rank> {
        let name = format!("race_bin_{rank:02}");
        let entry = self.get(name_hash(&name))?;
        let record = entry.record;
        if record.parent != name_hash("race_bin") || record.field(BIN)?.1 != u32::from(rank) {
            return Err(Error("unexpected career bin"));
        }
        let driver = self.get(record.field(0xa5f3_9dc7)?.1)?;
        if driver.record.parent != name_hash("boss") {
            return Err(Error("invalid career boss"));
        }
        let (preset, model) = vehicle(driver, name_hash("PresetRide"), models)?;
        let races: Vec<_> = self
            .linked(entry, EVENTS)?
            .into_iter()
            .map(Entry::qualified_name)
            .collect::<Result<_>>()?;
        let mut sequence = self.linked(entry, SHOWDOWN)?;
        for pair in sequence.windows(2) {
            if pair[0].record.field(NEXT)?.1 != pair[1].record.id {
                return Err(Error("inconsistent showdown links"));
            }
        }
        if rank == 1
            && sequence
                .pop()
                .ok_or(Error("missing final pursuit"))?
                .qualified_name()?
                != finale.id
        {
            return Err(Error("unexpected final pursuit"));
        }
        let showdown: Vec<_> = sequence
            .into_iter()
            .map(Entry::qualified_name)
            .collect::<Result<_>>()?;
        let folder = self.get(name_hash(&format!("{name}/rewards")))?;
        let rewards: Vec<_> = self
            .linked(folder, CHILDREN)?
            .into_iter()
            .map(|e| self.reward(e))
            .collect::<Result<_>>()?;
        let unlocks = self
            .linked(entry, 0xbaf8_9280)?
            .into_iter()
            .map(|e| self.upgrade(e))
            .collect::<Result<_>>()?;
        let objectives = self.objectives(rank)?;
        let wins = small(record.field(0xd617_fedc)?.1)?;
        let milestones = small(record.field(0x6dd4_b98b)?.1)?;
        let heat = small(integral(record.field(0xe8c2_4416)?.1)?)?;
        if wins == 0
            || milestones == 0
            || usize::from(wins) > races.len()
            || usize::from(milestones) > objectives.len()
            || showdown.is_empty()
            || !(1..=7).contains(&heat)
            || (rank == 1 && !rewards.is_empty())
            || (rank != 1 && (rewards.len() != 6 || !rewards.contains(&Reward::PinkSlip)))
        {
            return Err(Error("invalid career requirements or reward deck"));
        }
        let mut barriers = Vec::new();
        if record.optional(BARRIER_GROUPS)?.is_some() {
            let pack = entry.pack;
            let p = pack.relocate(0, record.pointer(BARRIER_GROUPS)?)?;
            for i in 0..entry.references(BARRIER_GROUPS)?.len() {
                barriers.push(cstr(pack.data, pack.relocate(1, p + 8 + i * 4)?)?.to_owned());
            }
        }
        Ok(Rank {
            rank,
            name: driver.text(NAME)?.to_owned(),
            full_name: String::new(),
            bio: String::new(),
            strength: String::new(),
            model,
            preset,
            races,
            showdown,
            objectives,
            rewards,
            unlocks,
            barriers,
            wins,
            milestones,
            heat,
            bounty: record.field(0xd365_7d92)?.1,
        })
    }

    fn career(&self, models: &HashMap<String, String>) -> Result<CareerCatalog> {
        let finale = self.finale(self.get(name_hash("race_bin_01/epic_pursuit"))?, models)?;
        let ranks = (1..=15)
            .rev()
            .map(|rank| self.rank(rank, models, &finale))
            .collect::<Result<_>>()?;
        let mut intro = Vec::new();
        let mut triggers = BTreeMap::new();
        let mut entry = self.get(name_hash("16_1_0_partial_dday"))?;
        let (intro_preset, _) = vehicle(entry, PLAYER_PRESET, models)?;
        let mut visited = HashSet::new();
        loop {
            if !visited.insert(entry.record.id) || visited.len() > 32 {
                return Err(Error("invalid introductory chain"));
            }
            // The NIS shell between two races has a startgrid and EventID,
            // but no drivable route. Continue following its Next link.
            if entry.record.parent != name_hash("nis_shell") {
                intro.push(entry.qualified_name()?);
                for child in self.linked(entry, CHILDREN)? {
                    let gate = if child.record.parent == name_hash("planetrigger") {
                        self.plane(child)?
                    } else if child.record.parent == name_hash("carmarker") {
                        self.marker(child, 0.)?
                    } else {
                        continue;
                    };
                    triggers.insert(format!("gpcore/{}", child.text(NAME)?), gate);
                }
            }
            let Some((_, next)) = entry.record.optional(NEXT)? else {
                break;
            };
            entry = self.get(next)?;
        }
        let mut movies = BTreeMap::new();
        let mut end_movies = BTreeMap::new();
        for &event in self.0.values() {
            for (key, table) in [(0xf572_ede8, &mut movies), (0xb702_68c0, &mut end_movies)] {
                if event.record.optional(key)?.is_some() {
                    let movie = event.text(key)?;
                    if !movie.is_empty() {
                        table.insert(event.qualified_name()?, movie.to_ascii_lowercase());
                    }
                }
            }
        }
        Ok(CareerCatalog {
            ranks,
            intro,
            intro_preset,
            triggers,
            finale,
            movies,
            end_movies,
            sites: self.sites()?,
            challenges: self.challenges(models)?,
            bonus_cars: bonus_cars(models)?,
        })
    }
}

/// Join GLOBAL/gameplay.bin to the user's GLOBAL/GLOBALB.BUN presets.
pub fn catalog(gameplay: &[u8], global_b: &[u8]) -> Result<CareerCatalog> {
    let models = races::preset_models(global_b)?;
    races::with_index(gameplay, |index| index.career(&models))
}
