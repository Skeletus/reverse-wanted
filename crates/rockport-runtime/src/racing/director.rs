//! Scoring is independent of the controller, frame rate and visual residency.
use super::{Course, Mode};
use glam::Vec3;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) enum Outcome {
    #[default]
    Running,
    Finished(f32),
    Out(&'static str),
}
#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub position: Vec3,
    pub speed: f32,
    pub impact: bool,
}
pub(super) struct Progress {
    pub lap: u8,
    pub next: usize,
    pub along: f32,
    pub total: f32,
    pub rank: usize,
    pub outcome: Outcome,
    pub score: f32,
    pub traps: usize,
    pub last_lap: f32,
    pub best_lap: f32,
    last_split: f32,
    previous: Sample,
    recorded: Vec<bool>,
    pub(super) elimination: usize,
}
impl Progress {
    fn new(grid: Vec3, rank: usize, cameras: usize) -> Self {
        Self {
            lap: 1,
            next: 0,
            along: 0.,
            total: 0.,
            rank,
            outcome: Outcome::Running,
            score: 0.,
            traps: 0,
            last_split: 0.,
            last_lap: 0.,
            best_lap: 0.,
            previous: Sample {
                position: grid,
                speed: 0.,
                impact: false,
            },
            recorded: vec![false; cameras],
            elimination: 0,
        }
    }
    pub fn active(&self) -> bool {
        self.outcome == Outcome::Running
    }
    fn ordering(&self, b: &Self, mode: Mode) -> std::cmp::Ordering {
        // Retired cars sort behind all remaining cars, in reverse retirement order.
        self.elimination
            .cmp(&b.elimination)
            .then_with(|| {
                if mode == Mode::Speedtrap {
                    b.score.total_cmp(&self.score)
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .then_with(|| match (self.outcome, b.outcome) {
                (Outcome::Finished(a), Outcome::Finished(b)) => a.total_cmp(&b),
                (Outcome::Finished(_), _) => std::cmp::Ordering::Less,
                (_, Outcome::Finished(_)) => std::cmp::Ordering::Greater,
                _ => b
                    .lap
                    .cmp(&self.lap)
                    .then_with(|| b.next.cmp(&self.next))
                    .then_with(|| b.total.total_cmp(&self.total)),
            })
    }
}
pub(super) struct Director {
    pub players: Vec<Progress>,
    pub laps: u8,
    pub countdown: f32,
    pub elapsed: f32,
    clock: f64,
    pub time_limit: f32,
    pub complete: bool,
    pub notice: &'static str,
    pub notice_until: f32,
    pub last_value: f32,
    next_cut: u8,
    first_finish: Option<f32>,
}
impl Director {
    pub fn new(course: &Course, positions: impl Iterator<Item = Vec3>) -> Self {
        let players: Vec<_> = positions
            .enumerate()
            .map(|(i, p)| {
                let mut r = Progress::new(p, i + 1, course.cameras.len());
                r.along = course.route.project(p, course.grid_distance);
                r.total = r.along;
                r
            })
            .collect();
        let laps = if course.event.mode == Mode::Knockout {
            players.len() as u8 - 1
        } else {
            course.event.laps
        };
        Self {
            players,
            laps,
            countdown: 3.,
            elapsed: 0.,
            clock: 0.,
            time_limit: course.src.initial_time_s,
            complete: false,
            notice: "",
            notice_until: 0.,
            last_value: 0.,
            next_cut: 1,
            first_finish: None,
        }
    }
    pub fn phase(&self) -> &'static str {
        if self.complete {
            match self.players[0].outcome {
                Outcome::Out(reason) => reason,
                _ if self.players[0].rank == 1 => "Victory",
                _ => "Results",
            }
        } else if self.countdown > 0. {
            "Starting grid"
        } else if !self.players[0].active() {
            "Awaiting scores"
        } else {
            "Racing"
        }
    }
    pub fn notice(&mut self, text: &'static str, value: f32) {
        self.notice = text;
        self.last_value = value;
        self.notice_until = self.elapsed + 1.5;
    }
    pub fn hold(&mut self, dt: f32) -> bool {
        if self.complete {
            return true;
        }
        if self.countdown > 0. {
            self.countdown = (self.countdown - dt).max(0.);
            if self.countdown < 1e-4 {
                self.countdown = 0.;
            }
            return true;
        }
        false
    }
    pub fn advance(&mut self, course: &Course, dt: f32, states: impl Iterator<Item = Sample>) {
        if self.complete || self.countdown > 0. {
            return;
        }
        let mode = course.event.mode;
        let route = &course.route;
        let len = route.length();
        let before = self.elapsed;
        self.clock += f64::from(dt);
        self.elapsed = self.clock as f32;
        let mut notice = None;
        for (i, (r, now)) in self.players.iter_mut().zip(states).enumerate() {
            if !r.active() {
                continue;
            }
            let prev = std::mem::replace(&mut r.previous, now);
            if mode == Mode::Drag && now.impact && prev.speed - now.speed > 10. {
                r.outcome = Outcome::Out("Totalled");
                r.elimination = 1;
                continue;
            }
            let proposed = route.project(now.position, r.along);
            let gate = &course.gates[r.next];
            if route.sample(proposed).distance_squared(now.position) < 45. * 45. {
                r.along = proposed.min(gate.distance + 4.);
            }
            r.total = (r.lap - 1) as f32 * len + r.along;
            if mode == Mode::Speedtrap {
                for (camera, recorded) in course.cameras.iter().zip(&mut r.recorded) {
                    if *recorded {
                        continue;
                    }
                    if let Some(t) = camera.crossing(prev.position, now.position) {
                        let kmh = (prev.speed + (now.speed - prev.speed) * t).max(0.) * 3.6;
                        r.score += kmh;
                        r.traps += 1;
                        *recorded = true;
                        if i == 0 {
                            notice = Some(("Camera", kmh));
                        }
                    }
                }
            }
            // Only a swept, forward crossing of the next ordered control scores.
            // Projection alone never counts, including after an off-course excursion.
            if let Some(t) = gate.crossing(prev.position, now.position) {
                let split = before + dt * t;
                if mode == Mode::Tollbooth {
                    if split > self.time_limit {
                        continue;
                    }
                    if gate.bonus > 0. {
                        self.time_limit += gate.bonus;
                        notice = Some(("Time bonus", gate.bonus));
                    }
                }
                r.along = gate.distance;
                r.next += 1;
                if r.next == course.gates.len() {
                    r.last_lap = split - r.last_split;
                    r.last_split = split;
                    if r.best_lap == 0. || r.last_lap < r.best_lap {
                        r.best_lap = r.last_lap;
                    }
                    if r.lap == self.laps {
                        r.total = len * self.laps as f32;
                        r.outcome = Outcome::Finished(split);
                        self.first_finish = Some(self.first_finish.map_or(split, |f| f.min(split)));
                    } else {
                        r.lap += 1;
                        r.next = 0;
                        r.along = 0.;
                        r.total = (r.lap - 1) as f32 * len;
                        if i == 0 {
                            notice = Some(("Lap time", r.last_lap));
                        }
                    }
                }
            }
        }
        if mode == Mode::Tollbooth && self.players[0].active() && self.elapsed >= self.time_limit {
            self.players[0].outcome = Outcome::Out("Time expired");
        }
        if mode == Mode::Knockout {
            // Once all but one active car have cleared the line, the last one
            // is determined even if it is still far from completing that lap.
            while self.next_cut <= self.laps {
                let mut remaining = self
                    .players
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.active() && r.lap <= self.next_cut);
                let trailing = remaining.next().map(|(i, _)| i);
                if remaining.next().is_some() {
                    break;
                }
                // Two cars can cross within one fixed step. Break that tie
                // with the actual crossing times, then stable grid order.
                let Some(index) = trailing.or_else(|| {
                    self.players
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| {
                            r.elimination == 0
                                && (r.lap == self.next_cut + 1
                                    || (r.lap == self.next_cut
                                        && matches!(r.outcome, Outcome::Finished(_))))
                        })
                        .max_by(|(_, a), (_, b)| a.last_split.total_cmp(&b.last_split))
                        .map(|(i, _)| i)
                }) else {
                    break;
                };
                let last = &mut self.players[index];
                last.outcome = Outcome::Out("Knocked out");
                last.elimination = self.laps as usize + 1 - self.next_cut as usize;
                self.next_cut += 1;
                notice = Some(("Elimination", 0.));
            }
        }
        if let Some(first) = self.first_finish.filter(|_| mode == Mode::Speedtrap) {
            for r in &mut self.players {
                let end = match r.outcome {
                    Outcome::Finished(t) => t,
                    _ => self.elapsed,
                };
                // Only deduct the part of this tick after the first finish.
                r.score = (r.score
                    - course.src.speed_penalty_per_s * (end - before.max(first)).max(0.))
                .max(0.);
                if self.elapsed - first >= 60. && r.active() {
                    r.outcome = Outcome::Out("Time expired");
                    r.elimination = 1;
                }
            }
            if self.players[0].active() && notice.is_none() {
                notice = Some(("Score penalty", course.src.speed_penalty_per_s));
            }
        }
        if let Some((message, value)) = notice {
            self.notice(message, value);
        }
        let mut order = [0usize, 1, 2, 3];
        let slots = &mut order[..self.players.len()];
        slots.sort_by(|&a, &b| self.players[a].ordering(&self.players[b], mode));
        for (i, &slot) in slots.iter().enumerate() {
            self.players[slot].rank = i + 1;
        }
        self.complete = match self.players[0].outcome {
            Outcome::Running => false,
            Outcome::Out(_) => true,
            Outcome::Finished(_) => {
                mode != Mode::Speedtrap || !self.players.iter().any(Progress::active)
            }
        };
    }
}
