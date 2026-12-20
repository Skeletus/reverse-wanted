//! Local free-roam progress. Testing Grounds and headless runs can use the
//! default in-memory ledger without touching the player's save.
//! See docs/rockport-engine/PURSUIT-CAREER.md for evidence and tuning.
use crate::{police_spawn::Reason, pursuit_director::Phase};
use std::collections::{BTreeMap, HashSet};

mod garage;
use garage::Garage;
pub use garage::RELEASE_FEE;

const LARGE_METAL_SUPPORT: u32 = 0x261d_6959;
const SUMMARY_SECONDS: f32 = 12.;

#[derive(Clone, Copy, Debug, Default)]
pub struct Status {
    pub active: bool,
    pub summary: Option<Phase>,
    pub summary_age: f32,
    pub peak_heat: u8,
    pub elapsed: f32,
    pub seconds: u32,
    pub bounty: u32,
    pub cost_to_state: u32,
    pub disabled: u32,
    pub damaged: u32,
    pub vehicle_heat: f32,
    pub roadblocks: u32,
    pub spikes: u32,
    pub infractions: u32,
    pub infraction_bits: u8,
    pub last_infraction: &'static str,
    pub ticket_age: f32,
    pub ticket_lines: [(&'static str, f32); 4],
    pub milestones: u32,
    pub completed_goals: u32,
    pub goal_count: u32,
    pub goal_flags: u8,
    pub objective: &'static str,
    pub total_bounty: u64,
    pub cash: i64,
    pub fine: u32,
    pub reward: u32,
    pub strikes: u8,
    pub release_in: u32,
    pub save_error: bool,
}

#[derive(Clone, Copy)]
enum Ticket {
    Excessive = 0,
    Speeding = 1,
    Reckless = 2,
    PoliceContact = 3,
    TrafficContact = 4,
    Property = 5,
    Fleeing = 6,
    Sidewalk = 7,
}

impl Ticket {
    fn label(self) -> &'static str {
        nfsmw_render::hud::INFRACTIONS[self as usize]
    }
}

#[derive(Default)]
struct Run {
    stats: Status,
    elapsed: f64,
    visible_time: f64,
    tickets: [Option<(Ticket, f64)>; 4],
    unit_value: u32,
    police_contact: Option<f64>,
    traffic_contact: Option<f64>,
    damaged_props: HashSet<u64>,
    summary_remaining: f32,
}

impl Run {
    fn ticket(&mut self, ticket: Ticket) {
        let bit = 1 << ticket as u8;
        if self.stats.infraction_bits & bit == 0 {
            self.stats.infraction_bits |= bit;
            self.stats.infractions = self.stats.infraction_bits.count_ones();
            self.tickets.rotate_right(1);
            self.tickets[0] = Some((ticket, self.elapsed));
        }
    }

    fn award(&mut self, amount: u32) {
        self.stats.bounty = self.stats.bounty.saturating_add(amount);
    }

    fn damage(&mut self, amount: u32) {
        self.stats.cost_to_state = self.stats.cost_to_state.saturating_add(amount);
    }

    // Reset the debounce on every impulse. Sliding along a car for several
    // seconds is still a single incident, even at a high physics tick rate.
    fn vehicle_contact(&mut self, police: bool) {
        let last = if police {
            &mut self.police_contact
        } else {
            &mut self.traffic_contact
        };
        if last
            .replace(self.elapsed)
            .is_some_and(|t| self.elapsed - t < 0.75)
        {
            return;
        }
        if police {
            self.ticket(Ticket::PoliceContact);
            self.damage(500);
        } else {
            self.ticket(Ticket::TrafficContact);
            // Vehicle branch of 0x4163f0. Applying it to traffic contact is
            // provisional until the native branch predicate is identified.
            self.damage(2_000);
        }
    }

    // Stable bit positions in the garage save. A single escape may meet
    // several objectives. The player can complete these in any order.
    fn objectives(&self) -> [(&'static str, bool); 7] {
        [
            ("Escape after 60s", self.stats.seconds >= 60),
            ("Escape with 4 infractions", self.stats.infractions >= 4),
            ("Evade 2 roadblocks and escape", self.stats.roadblocks >= 2),
            ("Escape with 2 units disabled", self.stats.disabled >= 2),
            ("Escape at Heat 3+", self.stats.peak_heat >= 3),
            (
                "Escape with $15000 damage",
                self.stats.cost_to_state >= 15_000,
            ),
            ("Escape with 25000 bounty", self.stats.bounty >= 25_000),
        ]
    }
}

#[derive(Default)]
pub struct Career {
    external: bool,
    garage: Garage,
    run: Run,
    prop_values: BTreeMap<u32, u32>,
}

impl Career {
    // Campaign sessions report the measured incident to the profile's
    // transaction. Never award the separate M8 free-roam goals or wallet.
    pub(crate) fn attach_profile(&mut self, trial: &crate::career::Trial, heat: f32) {
        self.external = true;
        self.garage = Garage::default();
        self.garage.vehicle.heat = heat;
        self.garage.vehicle.strikes = trial.ride.strikes;
        self.garage.total_bounty = trial.bounty;
        self.garage.cash = trial.cash as i64;
    }
    /// Attach persistent progress only when an interactive free roam starts.
    pub fn open(&mut self, vehicle: &str) {
        self.reset();
        self.garage = Garage::open(vehicle);
    }

    pub fn load_prop_values(&mut self, bytes: &[u8]) {
        self.prop_values =
            rockport_assets::props::pursuit_prop_values(bytes).unwrap_or_else(|error| {
                eprintln!("Using default pursuit property value ({error})");
                BTreeMap::new()
            });
    }

    pub fn heat(&self) -> f32 {
        self.garage.vehicle.heat
    }

    pub fn impounded(&self) -> bool {
        self.garage.vehicle.release_in > 0.
    }

    /// Optional immediate release. Waiting out the hold is always free.
    pub fn release(&mut self) -> bool {
        if !self.impounded() || self.garage.cash < RELEASE_FEE {
            return false;
        }
        self.garage.cash -= RELEASE_FEE;
        self.garage.release();
        true
    }

    /// Called on simulation time, including between pursuits.
    pub fn tick(&mut self, dt: f32) {
        if self.run.stats.summary.is_some() {
            self.run.summary_remaining -= dt;
            if self.run.summary_remaining <= 0. {
                self.run = Run::default();
            }
        }
        if self.impounded() {
            self.garage.vehicle.release_in -= f64::from(dt);
            if !self.impounded() {
                self.garage.release();
            }
        }
    }

    pub fn begin(&mut self, reason: Reason) {
        if self.run.stats.active || self.impounded() {
            return;
        }
        self.run = Run::default();
        self.run.stats.active = true;
        self.run.stats.peak_heat = self.heat() as u8;
        match reason {
            Reason::WitnessedSpeeding => self.run.ticket(Ticket::Speeding),
            Reason::PoliceContact => self.police_hit(),
            // The collision handler supplies the affected vehicle or prop.
            Reason::WitnessedCollision => {}
        }
    }

    /// Elapsed time includes cooldown. Only confirmed sightings can add
    /// driving infractions and survival bounty.
    pub fn observe(&mut self, dt: f32, heat: f32, bounty: u32, speed_mps: f32, visible: bool) {
        let run = &mut self.run;
        if !run.stats.active {
            return;
        }
        self.garage.vehicle.heat = heat;
        run.stats.peak_heat = run.stats.peak_heat.max(heat as u8);
        run.unit_value = bounty;
        run.elapsed += f64::from(dt);
        run.stats.seconds = run.elapsed as u32;
        if !visible {
            return;
        }
        // 0x6f21c8..0x6f223d compares the same vehicle value three times.
        // The separate ambient witness event can already have cited speeding.
        let speed = speed_mps.abs();
        if speed > 67. {
            run.ticket(Ticket::Speeding);
        }
        if speed > 80.5 {
            run.ticket(Ticket::Excessive);
        }
        if speed > 89.4 {
            run.ticket(Ticket::Reckless);
        }
        run.visible_time += f64::from(dt);
        let intervals = (run.visible_time / 10.) as u32;
        run.visible_time -= f64::from(intervals) * 10.;
        // The installed callback compares integer buckets of length * 0.1
        // and passes the current tier's +0x88 value to the player interface.
        run.award(intervals.saturating_mul(bounty));
    }

    pub fn lost_contact(&mut self) {
        if self.run.stats.active {
            self.run.ticket(Ticket::Fleeing);
        }
    }

    pub fn sidewalk(&mut self) {
        if self.run.stats.active {
            self.run.ticket(Ticket::Sidewalk);
        }
    }

    pub fn police_hit(&mut self) {
        if self.run.stats.active {
            self.run.vehicle_contact(true);
        }
    }

    pub fn traffic_hit(&mut self) {
        if self.run.stats.active {
            self.run.vehicle_contact(false);
        }
    }

    pub fn prop_contact(&mut self, id: u64, attribute: u32) {
        if !self.run.stats.active || !self.run.damaged_props.insert(id) {
            return;
        }
        self.run.ticket(Ticket::Property);
        self.run
            .damage(self.prop_values.get(&attribute).copied().unwrap_or(100));
    }

    /// Each breaker supplies a single structural failure event. Detached
    /// visual pieces do not represent additional damaged property.
    pub fn breaker(&mut self) {
        if self.run.stats.active {
            self.run.ticket(Ticket::Property);
            self.run.damage(
                self.prop_values
                    .get(&LARGE_METAL_SUPPORT)
                    .copied()
                    .unwrap_or(2_000),
            );
        }
    }

    /// Sent once on the transition to disabled, never on streaming retirement.
    pub fn disabled(&mut self) {
        let run = &mut self.run;
        if run.stats.active {
            run.stats.disabled += 1;
            run.damage(5_000 * u32::from(run.stats.peak_heat));
            run.award(run.unit_value);
        }
    }

    pub fn dodged(&mut self, spikes: bool) {
        let run = &mut self.run;
        if run.stats.active {
            run.stats.roadblocks += 1;
            run.stats.spikes += u32::from(spikes);
            run.award(if spikes { 500 } else { 250 });
        }
    }

    /// Abandoning an active pursuit retains Heat without paying a reward.
    pub fn reset(&mut self) -> f32 {
        if self.run.stats.active || self.impounded() {
            self.garage.save();
        }
        self.run = Run::default();
        self.heat()
    }

    pub fn finish(&mut self, outcome: Phase) -> f32 {
        let run = &mut self.run;
        if !run.stats.active {
            return self.heat();
        }
        match outcome {
            Phase::Chase | Phase::Cooldown => return self.heat(),
            Phase::Escaped => {
                run.award(100 * u32::from(run.stats.peak_heat));
                if self.external {
                    run.stats.active = false;
                    run.stats.summary = Some(outcome);
                    run.summary_remaining = SUMMARY_SECONDS;
                    return self.heat();
                }
                for (i, (label, met)) in run.objectives().into_iter().enumerate() {
                    let bit = 1 << i;
                    if met && self.garage.completed & bit == 0 {
                        self.garage.completed |= bit;
                        run.stats.milestones += 1;
                        run.stats.objective = label;
                    }
                }
                self.garage.total_bounty = self
                    .garage
                    .total_bounty
                    .saturating_add(u64::from(run.stats.bounty));
                let cash = 250 + run.stats.bounty / 10 + run.stats.milestones * 1_000;
                run.stats.reward = cash;
                self.garage.cash = self.garage.cash.saturating_add(i64::from(cash));
            }
            Phase::Busted | Phase::Wrecked => {
                run.stats.fine = 150 * u32::from(run.stats.peak_heat)
                    + 100 * run.stats.infractions
                    + run.stats.cost_to_state / 100;
                if !self.external {
                    self.garage.cash = self.garage.cash.saturating_sub(i64::from(run.stats.fine));
                    self.garage.strike();
                }
            }
        }
        run.stats.active = false;
        run.stats.summary = Some(outcome);
        run.summary_remaining = SUMMARY_SECONDS;
        self.garage.save();
        self.heat()
    }

    pub fn status(&self) -> Status {
        let mut status = self.run.stats;
        status.vehicle_heat = self.heat();
        status.elapsed = self.run.elapsed as f32;
        if status.summary.is_some() {
            status.summary_age = SUMMARY_SECONDS - self.run.summary_remaining;
        }
        status.ticket_lines = self.run.tickets.map(|entry| {
            entry.map_or(("", f32::INFINITY), |(ticket, at)| {
                (ticket.label(), (self.run.elapsed - at) as f32 + status.summary_age)
            })
        });
        (status.last_infraction, status.ticket_age) = status.ticket_lines[0];
        let goals = self.run.objectives();
        status.goal_count = goals.len() as u32;
        let available = u8::MAX >> (u8::BITS - status.goal_count);
        status.completed_goals = (self.garage.completed & available).count_ones();
        // The HUD has time, state cost, roadblock and spike icons. Only the
        // first three correspond to saved goals (stable bits 0, 5 and 2).
        status.goal_flags = u8::from(goals[0].1)
            | (u8::from(goals[5].1) << 1)
            | (u8::from(goals[2].1) << 2)
            | (u8::from(status.spikes > 0) << 3);
        if status.milestones == 0 {
            let next = self.garage.completed.trailing_ones() as usize;
            status.objective = goals
                .get(next)
                .map_or("All objectives complete", |(label, _)| *label);
        }
        status.total_bounty = self.garage.total_bounty;
        status.cash = self.garage.cash;
        status.strikes = self.garage.vehicle.strikes;
        status.release_in = self.garage.vehicle.release_in.ceil() as u32;
        status.save_error = self.garage.save_error;
        if self.external {
            status.goal_count = 0;
            status.goal_flags = 0;
            status.objective = "";
        }
        status
    }
}

impl Drop for Career {
    fn drop(&mut self) {
        // Preserve fractional Heat and the remaining hold when leaving a drive.
        if self.run.stats.active || self.impounded() {
            self.garage.save();
        }
    }
}

#[test]
fn ticket_lines_keep_the_four_newest_unique_events_on_simulation_time() {
    let mut c = Career::default();
    c.begin(Reason::WitnessedSpeeding);
    c.observe(1., 1., 100, 0., true);
    c.traffic_hit();
    c.observe(2., 1., 100, 0., true);
    c.police_hit();
    c.sidewalk();
    c.observe(1., 1., 100, 0., false);
    c.lost_contact();
    c.traffic_hit();
    c.finish(Phase::Busted);
    c.tick(0.5);
    let status = c.status();
    assert_eq!(status.infractions, 5);
    assert_eq!(
        status.ticket_lines,
        [
            (Ticket::Fleeing.label(), 0.5),
            (Ticket::Sidewalk.label(), 1.5),
            (Ticket::PoliceContact.label(), 1.5),
            (Ticket::TrafficContact.label(), 3.5),
        ]
    );
    assert_eq!(
        (status.last_infraction, status.ticket_age),
        status.ticket_lines[0]
    );
    c.tick(SUMMARY_SECONDS);
    assert_eq!(c.status().ticket_lines, [("", f32::INFINITY); 4]);
}

#[test]
fn hud_goal_icons_track_this_run_without_banking_until_escape() {
    let mut c = Career::default();
    c.begin(Reason::WitnessedCollision);
    assert_eq!(c.status().goal_count, 7);
    c.observe(59.5, 3., 100, 0., false);
    c.dodged(true);
    assert_eq!(c.status().goal_flags, 0b1000);
    c.disabled();
    assert_eq!(c.status().goal_flags, 0b1010);
    c.dodged(false);
    assert_eq!(c.status().goal_flags, 0b1110);
    c.observe(0.5, 3., 100, 0., false);
    assert_eq!(c.status().goal_flags, 0b1111);
    assert_eq!(c.status().completed_goals, 0);
    c.finish(Phase::Escaped);
    // Time, cost, roadblocks and Heat 3 are saved. The spike only lights an icon.
    assert_eq!(c.status().completed_goals, 4);
    c.begin(Reason::WitnessedCollision);
    assert_eq!(c.status().goal_flags, 0);
    assert_eq!(c.status().completed_goals, 4);
}

#[cfg(test)]
mod tests;
