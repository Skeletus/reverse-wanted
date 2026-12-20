//! A validated launch plan and its 120 Hz observer. Only observations
//! from the live vehicle and the M8/M9 directors resolve a player attempt.
use super::*;
use glam::Vec3;
use rockport_document::{Component, Document, Entity, SceneKind, SPAWN};
use serde_json::json;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Activity {
    Story,
    Race(String),
    Objective(String),
    Roam(Option<String>),
    Challenge(u8),
    Bonus(String, String),
    /// Exhibition with the active ride or the showroom loaner. No settlement.
    Quick(String),
}
#[derive(Clone, Debug)]
pub struct Report {
    pub won: bool,
    pub reason: &'static str,
    pub top_kmh: u32,
    pub pursuit: Option<Status>,
    pub cameras: BTreeSet<String>,
}
#[derive(Clone, Debug)]
pub struct Trial {
    pub activity: Activity,
    pub event: Option<String>,
    pub ride: Ride,
    pub goal: Option<Objective>,
    pub finale: Option<Finale>,
    pub kill: Option<Gate>,
    pub call: Option<Gate>,
    pub called: bool,
    pub bridge_open: bool,
    past_door: bool,
    ignore_summary: bool,
    // Only the latest incident is shown on the report. Earlier escapes in
    // this race still count when its result is committed.
    pub(super) earlier_escapes: Vec<Status>,
    pub report: Option<Report>,
    pub status: Status,
    pub position: Vec3,
    pub(crate) waypoint: Option<Vec3>,
    pub speed: u32,
    pub heat: u8,
    pub cap: u8,
    pub force: bool,
    pub sites: Vec<Site>,
    pub police: Option<PoliceGrid>,
    barriers: Vec<String>,
    pub cash: u64,
    pub bounty: u64,
    cameras: Vec<Objective>,
    spawn: Option<Gate>,
    previous: Option<Vec3>,
    score: Report,
}
pub fn point(g: Gate) -> Vec3 {
    let [x, y, z] = g.position;
    Vec3::new(x, z, -y)
}
fn crossed(g: Gate, a: Vec3, b: Vec3) -> bool {
    let (s, c) = g.heading_deg.to_radians().sin_cos();
    let n = Vec3::new(c, 0., -s);
    let p = point(g);
    let (from, to) = ((a - p).dot(n), (b - p).dot(n));
    if (from < 0.) == (to < 0.) || (from - to).abs() < 1e-5 {
        return false;
    }
    let hit = a.lerp(b, from / (from - to)) - p;
    hit.y.abs() < 12. && hit.with_y(0.).length() <= g.width * 0.5
}

pub fn met(o: &Objective, stats: Status) -> bool {
    let value = match o.kind {
        ObjectiveKind::Bounty => stats.bounty,
        ObjectiveKind::CopsDamaged => stats.damaged,
        ObjectiveKind::CostToState => stats.cost_to_state,
        ObjectiveKind::Infractions => stats.infractions,
        ObjectiveKind::Roadblocks => stats.roadblocks,
        ObjectiveKind::Spikes => stats.spikes,
        ObjectiveKind::Duration => stats.seconds,
        ObjectiveKind::EvasionTime => return stats.elapsed < o.target as f32,
        ObjectiveKind::Speed => return false,
    };
    value >= o.target
}

impl Profile {
    pub fn launch(&self, b: &Book, activity: Activity) -> Result<Trial, String> {
        self.validate(b)?;
        let rank = b.rank(self.rank);
        let mut ride = self.current().cloned();
        let mut cap = rank.map_or(5, |r| r.heat);
        let mut heat = 0;
        let mut event = None;
        let mut goal = None;
        let mut finale = None;
        let mut spawn = None;
        let mut force = false;
        let mut police = None;
        let mut kill = None;
        let mut call = None;
        let mut cameras = Vec::new();
        let free = matches!(self.stage, Stage::Open | Stage::Complete);
        match &activity {
            Activity::Quick(id) => {
                if !b.data.ranks.iter().any(|r| r.races.contains(id)) {
                    return Err("Unavailable quick race".into());
                }
                if ride.as_ref().is_none_or(Ride::held) {
                    ride = Some(Ride::bmw(&b.data.intro_preset));
                }
                event = Some(id.clone());
            }
            Activity::Bonus(preset, id) => {
                let car = b
                    .data
                    .bonus_cars
                    .iter()
                    .find(|c| &c.preset == preset && self.bonus_unlocked(b, c.condition))
                    .ok_or("Bonus car locked")?;
                if !b.data.ranks.iter().any(|r| r.races.contains(id)) {
                    return Err("Unavailable bonus event".into());
                }
                ride = Some(Ride::new(&car.model, Some(preset)));
                event = Some(id.clone());
            }
            Activity::Story => match self.stage {
                Stage::Intro(i) => {
                    let id = &b.data.intro[i];
                    event = Some(id.clone());
                    kill = b.data.triggers.get(&format!("{id}/kill_engine")).copied();
                    call = b.data.triggers.get(&format!("{id}/call_from_mia")).copied();
                }
                Stage::Open | Stage::Showdown(_) => {
                    let r = rank.ok_or("Missing rival")?;
                    if !self.ready(r) {
                        return Err("Challenge requirements not met".into());
                    }
                    let i = if let Stage::Showdown(i) = self.stage {
                        i
                    } else {
                        0
                    };
                    event = Some(r.showdown[i].clone());
                }
                Stage::Escape => {
                    let f = &b.data.finale;
                    finale = Some(f.clone());
                    police = Some(f.police.clone());
                    spawn = Some(f.start);
                    heat = f.heat;
                    cap = heat;
                    force = true;
                }
                _ => return Err("No story event available".into()),
            },
            Activity::Race(id)
                if free
                    && b.data
                        .ranks
                        .iter()
                        .any(|r| r.rank >= self.rank && r.races.contains(id)) =>
            {
                event = Some(id.clone())
            }
            Activity::Objective(id) if free => {
                let obj = b
                    .data
                    .ranks
                    .iter()
                    .filter(|r| r.rank >= self.rank)
                    .flat_map(|r| &r.objectives)
                    .find(|o| o.id == *id)
                    .ok_or("Unknown or locked objective")?;
                goal = Some(obj.clone());
                spawn = Some(obj.start);
                force = obj.camera.is_none();
            }
            Activity::Roam(location) if free => {
                if let Some(id) = location {
                    let site = b
                        .data
                        .sites
                        .iter()
                        .find(|s| s.id == *id && s.rank >= self.rank)
                        .ok_or("Location is locked")?;
                    spawn = Some(site.spawn);
                }
            }
            Activity::Challenge(n) if self.unlocked(b, *n) => {
                let c = b.challenge(*n).ok_or("Unknown challenge")?;
                ride = Some(Ride::new(&c.model, Some(&c.preset)));
                event = c.event.clone();
                goal = c.objective.clone();
                if event.is_none() {
                    spawn = Some(c.start);
                    heat = c.heat;
                    cap = c.heat_cap;
                    police = c.police.clone();
                    force = true;
                }
            }
            _ => return Err("This activity is locked".into()),
        }
        if matches!(activity, Activity::Objective(_) | Activity::Roam(_)) {
            cameras.extend(
                b.data
                    .ranks
                    .iter()
                    .filter(|r| r.rank >= self.rank)
                    .flat_map(|r| &r.objectives)
                    .filter(|o| {
                        o.camera.is_some()
                            && (!self.milestones.contains(&o.id)
                                || goal.as_ref().is_some_and(|g| g.id == o.id))
                    })
                    .cloned(),
            );
        }
        let ride = ride.ok_or("No active car")?;
        let barriers = rank.map(|r| r.barriers.clone()).unwrap_or_default();
        Ok(Trial {
            activity,
            event,
            ride,
            goal,
            finale,
            kill,
            call,
            called: false,
            bridge_open: false,
            report: None,
            status: Status::default(),
            position: Vec3::ZERO,
            waypoint: None,
            speed: 0,
            heat,
            cap,
            force,
            barriers,
            cash: self.cash,
            bounty: self.stats.bounty,
            cameras,
            spawn,
            previous: None,
            past_door: false,
            ignore_summary: false,
            earlier_escapes: Vec::new(),
            sites: b
                .data
                .sites
                .iter()
                .filter(|s| s.rank >= self.rank && free)
                .cloned()
                .collect(),
            police,
            score: Report {
                won: false,
                reason: "",
                top_kmh: 0,
                pursuit: None,
                cameras: BTreeSet::new(),
            },
        })
    }
}
impl Trial {
    pub fn set_destination(&mut self, position: Vec3) -> Result<(), String> {
        if !matches!(self.activity, Activity::Roam(_)) || !position.is_finite() {
            return Err("Choose a destination in free roam".into());
        }
        self.waypoint = Some(position);
        Ok(())
    }
    pub fn at_site(&self) -> Option<&Site> {
        if self.status.active || self.speed > 15 || !matches!(self.activity, Activity::Roam(_)) {
            return None;
        }
        self.sites
            .iter()
            .find(|s| point(s.gate).distance(self.position) <= s.gate.width * 0.5)
    }
    pub(crate) fn destination(&self) -> Option<Vec3> {
        if let Some(f) = &self.finale {
            return self
                .bridge_open
                .then(|| point(if self.past_door { f.win } else { f.barrier }));
        }
        self.goal.as_ref().and_then(|o| o.camera).map(point).or(self.waypoint)
    }
    pub fn document(&self, b: &Book, automatic: bool) -> Result<Document, String> {
        let mut doc = Document::default();
        let layer = doc.add_layer("Career");
        if let Some(id) = &self.event {
            let e = b.races.get(id).ok_or("Race not installed")?;
            doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
            let settings = racing::Settings {
                event: id.clone(),
                rivals: e.cars(),
                traffic: e.traffic,
                police: e.police,
                automatic: automatic && e.mode != racing::Mode::Drag,
                ..Default::default()
            };
            settings.validate(e)?;
            doc.project
                .extra
                .insert(racing::FIELD.into(), json!(settings));
        } else if let Some(g) = self.spawn {
            let mut entity = Entity::new("Event start");
            entity.components.insert(SPAWN.into(),Component::new(json!({
                "position":point(g).to_array(),"yaw":g.heading_deg.to_radians()-std::f32::consts::FRAC_PI_2
            })));
            doc.editable_layer(layer)?.entities.push(entity);
        }
        if let Some(grid) = &self.police {
            doc.project.extra.insert(
                "career_police".into(),
                json!([grid.model, grid.starts.len()]),
            );
        }
        if self.finale.is_some() {
            doc.project
                .extra
                .insert("career_bridge".into(), json!(true));
        } else if matches!(self.activity, Activity::Objective(_) | Activity::Roam(_)) {
            doc.project
                .extra
                .insert("career_barriers".into(), json!(self.barriers));
        }
        let mut vehicle = json!({
            "model": self.ride.model,
            "preset": self.ride.preset,
            "upgrades": self.ride.upgrades,
            "automatic": automatic,
        });
        if !self.ride.junkman.is_empty() {
            vehicle["junkman"] = json!(self.ride.junkman);
        }
        if !self.ride.tuning.neutral() {
            vehicle["tuning"] = json!(self.ride.tuning);
        }
        if !self.ride.visuals.is_empty() {
            vehicle["visuals"] = json!(self.ride.visuals);
        }
        if !self.ride.final_drive.factory() {
            vehicle["final_drive"] = json!(self.ride.final_drive);
        }
        doc.project
            .extra
            .insert(crate::garage::FIELD.into(), vehicle);
        doc.validate()?;
        Ok(doc)
    }
    fn end(&mut self, won: bool, reason: &'static str) {
        self.score.won = won;
        self.score.reason = reason;
        self.report = Some(self.score.clone());
    }
    pub(crate) fn after_escape(&mut self) {
        // The M8 HUD retains its last summary for twelve seconds.
        self.ignore_summary = true;
    }
    pub(super) fn observe_pursuit(&mut self, status: Status) {
        self.status = status;
        let Some(outcome) = status.summary else {
            self.ignore_summary = false;
            return;
        };
        if self.ignore_summary {
            return;
        }
        self.ignore_summary = true;
        if let Some(previous) = self.score.pursuit.replace(status) {
            self.earlier_escapes.push(previous);
        }
        match outcome {
            Phase::Busted => self.end(false, "Busted"),
            Phase::Wrecked => self.end(false, "Wrecked"),
            _ => {}
        }
    }
    pub(crate) fn tick(&mut self, drive: &mut crate::drive::Drive) {
        if self.report.is_some() {
            return;
        }
        let position = drive.vehicle.state.position;
        let prev = self.previous.replace(position).unwrap_or(position);
        self.position = position;
        self.speed = (drive.vehicle.state.velocity.length() * 3.6) as u32;
        self.score.top_kmh = self.score.top_kmh.max(self.speed);
        self.observe_pursuit(drive.pursuit_career().unwrap_or_default());
        if self.report.is_some() {
            return;
        }
        if self.call.is_some_and(|g| crossed(g, prev, position)) {
            self.called = true;
        }
        if self.kill.is_some_and(|g| crossed(g, prev, position)) {
            return self.end(true, "Engine failure");
        }
        if let Some(f) = &self.finale {
            self.bridge_open = self.status.active && self.status.seconds >= 300;
            drive.set_career_bridge_open(self.bridge_open);
            if self.bridge_open && position.distance(point(f.barrier)) < 35. {
                self.past_door = true;
            }
            if crossed(f.lose, prev, position) {
                return self.end(false, "Missed the jump");
            }
            if self.bridge_open
                && crossed(f.win, prev, position)
                && (position - prev).dot(point(f.lose) - point(f.win)) > 0.
            {
                let mut escaped = self.status;
                escaped.summary = Some(Phase::Escaped);
                self.score.pursuit = Some(escaped);
                return self.end(true, "Escaped");
            }
            drive.career_route(self.destination());
            return;
        }
        if let Some(race) = &drive.race {
            if let Some(won) = race.player_result() {
                if !won || !self.status.active {
                    self.end(
                        won && self.kill.is_none(),
                        if won { "First place" } else { "Race lost" },
                    );
                }
            }
            return;
        }
        drive.career_route(self.destination());
        for o in &self.cameras {
            let Some(g) = o.camera else { continue };
            let p = point(g);
            let d = position - prev;
            let t = ((p - prev).dot(d) / d.length_squared().max(1e-6)).clamp(0., 1.);
            if (prev + t * d).distance(p) <= g.width * 0.5 && self.speed >= o.target {
                self.score.cameras.insert(o.id.clone());
            }
        }
        if !self.status.active {
            if self
                .goal
                .as_ref()
                .is_some_and(|o| self.score.cameras.contains(&o.id))
            {
                return self.end(true, "Speed target reached");
            }
            if self.score.pursuit.is_some() {
                let won = self.goal.as_ref().is_none_or(|o| met(o, self.status));
                return self.end(won, if won { "Escaped" } else { "Objective missed" });
            }
            if !self.score.cameras.is_empty() && self.goal.is_none() {
                self.end(true, "Speed target reached");
            }
        }
    }
}

#[cfg(test)]
mod bridge_tests;
