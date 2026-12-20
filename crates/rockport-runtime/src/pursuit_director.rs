//! Pursuit scheduler and player Heat. Addresses refer to the installed PC build.
use rockport_assets::pursuit_profiles::{profiles, Profile};

pub const MAX_HEAT: u8 = 7;
// Explicitly authored fleets retain their original test controls.
const TEST_LIMITS: [usize; 7] = [1, 3, 8, 8, 8, 8, 6];
const PLACEMENT_DELAY: f32 = 5.;
const PLACEMENT_RETRY: f32 = 1.;
const PASS: f32 = 1. / 60.;
const UPDATE: f32 = 4. * PASS;
const SIGHT_GRACE: f32 = 7.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Ready,
    Escalated,
    Requested,
    AtLimit,
    NoReserve,
    WaitingForPlacement,
    ReinforcementArrived,
    UnitRetired,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Chase,
    Cooldown,
    Busted,
    Wrecked,
    Escaped,
}

#[derive(Clone, Copy, Debug)]
pub struct Diagnostics {
    pub support: Support,
    pub heat: u8,
    pub heat_value: f64,
    pub population_limit: usize,
    pub active: usize,
    pub reserve: usize,
    pub arrival_in: Option<f32>,
    pub arrivals: u32,
    pub retired: u32,
    pub decision: Decision,
    pub phase: Phase,
    pub strategy: u32,
    pub cooldown_progress: f32,
    pub bust_progress: f32,
    pub backup_in: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Support {
    pub block_units: usize,
    pub plan: &'static str,
    pub unseen: f32,
    pub confidence: f32,
    pub fork_metres: Option<f32>,
    pub airborne: bool,
    pub air_sight: bool,
    pub roadblock: bool,
    pub spikes: bool,
    pub flats: [bool; 4],
}

#[derive(Clone, Copy)]
pub(crate) struct Observation {
    pub nearby: u32,
    pub visible: bool,
    pub nearest: f32,
    pub speed: f32,
}

// 0x6272f0 / 0x627320 / 0x402870. Local stream for reproducible tests.
// The original game shares this stream with other systems.
pub(crate) struct Random(pub(crate) u32);
impl Random {
    pub(crate) fn sample(&mut self, extent: f32) -> f32 {
        let product = self.0.wrapping_mul(123456789);
        self.0 = product & 0xffff;
        ((product >> 8) & 0xffff) as f32 * (extent / 65536.)
    }
}

struct Chase {
    pending: f64,
    pass: u8,
    updates: u32,
    phase: Phase,
    unseen: f32,
    time_in_phase: f32,
    cooldown: f32,
    shelter_credit: f32,
    bust: f32,
    bust_delta: f32,
    strategy: u32,
    strategy_in: f32,
    weighted: bool,
    rng: Random,
    remaining: u32,
    backup_in: Option<f32>,
    arrival_in: Option<f32>,
    arrivals: u32,
    retired: u32,
    decision: Decision,
}

impl Chase {
    fn new(profile: &Profile) -> Self {
        Self {
            pending: 0.,
            pass: 0,
            updates: 0,
            phase: Phase::Chase,
            unseen: -5.,
            time_in_phase: 0.,
            cooldown: 0.,
            shelter_credit: 0.,
            bust: 0.,
            bust_delta: 0.,
            strategy: 7,
            strategy_in: 0.,
            weighted: false,
            rng: Random(1),
            remaining: profile.backup,
            backup_in: None,
            arrival_in: None,
            arrivals: 0,
            retired: 0,
            decision: Decision::Ready,
        }
    }

    // 0x443f53..0x4440d9 alternates the default and weighted passes.
    fn select_strategy(&mut self, profile: &Profile) {
        self.updates = self.updates.saturating_add(1);
        self.strategy_in -= UPDATE;
        // 0x443f30, flag 0x8f8700=1, no event override. The host uses
        // pursuit start as the origin for this 15-second grace period.
        if self.updates <= 15 * 15 || self.strategy_in > 0. || profile.strategies.is_empty() {
            return;
        }
        self.strategy = 7;
        let mut delay = profile.default_delay;
        if self.weighted {
            let total = profile.strategies.iter().map(|s| s.weight).sum();
            let mut draw = self.rng.sample(total);
            for entry in &profile.strategies {
                draw -= entry.weight;
                if draw <= 0. {
                    self.strategy = entry.id;
                    delay = entry.delay;
                    break;
                }
            }
        }
        self.weighted = !self.weighted;
        self.strategy_in = delay + self.rng.sample(3.);
    }

    // Main callback, 0x44427a..0x444c69. The host supplies sight and speed
    // observations in place of the native car interfaces.
    fn observe(&mut self, profile: &Profile, view: Observation, ambient: bool) {
        // 0x44428e..0x4442c2 reconcile the wave with the observed near count.
        self.remaining = self.remaining.max(1).max(view.nearby);
        self.time_in_phase += UPDATE;
        let tracked = self.unseen < SIGHT_GRACE;
        self.bust_delta = UPDATE
            * if tracked && view.nearest < 15. && view.speed.abs() < profile.bust_speed_kmh / 3.6 {
                0.25
            } else {
                -0.5
            };
        if ambient && self.bust > 5. {
            self.phase = Phase::Busted;
            return;
        }

        if ambient && self.phase == Phase::Chase && self.remaining <= profile.backup_threshold {
            let time = self.backup_in.get_or_insert(profile.backup_seconds);
            if tracked {
                *time -= UPDATE;
                if *time < 0. {
                    self.remaining = profile.backup;
                    self.backup_in = None;
                }
            }
        }
        // The constructor starts this clock at -5. 0x444174 takes the
        // minimum, so an early sighting cannot shorten the initial grace.
        self.unseen += UPDATE;
        if view.visible {
            self.unseen = self.unseen.min(0.);
            self.shelter_credit = 0.;
        }
        if self.unseen > SIGHT_GRACE {
            if self.phase == Phase::Chase {
                if self.time_in_phase > 2.5 {
                    self.phase = Phase::Cooldown;
                    self.time_in_phase = 0.;
                    self.arrival_in = None;
                    self.backup_in = None;
                }
            } else {
                self.cooldown = ((self.unseen + self.shelter_credit) / profile.cooldown).clamp(0.05, 1.);
                if ambient && self.cooldown >= 1. {
                    self.phase = Phase::Escaped;
                }
            }
        } else if self.phase == Phase::Cooldown {
            self.cooldown = (self.cooldown * 0.93).max(0.05);
            if self.time_in_phase > 2.5 {
                self.phase = Phase::Chase;
                self.time_in_phase = 0.;
                self.cooldown = 0.;
            }
        }
    }
}

pub(crate) struct Director {
    initial_heat: u8,
    heat_bounds: (u8, u8),
    value: f32,
    profiles: [Profile; 7],
    factor: usize,
    ambient: bool,
    chase: Chase,
}

impl Director {
    pub fn installed(
        heat: u8,
        bytes: &[u8],
        factor: u8,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self::new(heat, profiles(bytes)?, factor))
    }

    pub fn free_roam(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        // The local garage has no event multiplier. Use the unrestricted index.
        let mut director = Self::installed(1, bytes, 0)?;
        director.ambient = true;
        Ok(director)
    }

    fn new(heat: u8, profiles: [Profile; 7], factor: u8) -> Self {
        let heat = heat.clamp(1, MAX_HEAT);
        Self {
            initial_heat: heat,
            heat_bounds: (1, MAX_HEAT),
            value: f32::from(heat),
            chase: Chase::new(&profiles[usize::from(heat - 1)]),
            profiles,
            factor: usize::from(factor.min(14)),
            ambient: false,
        }
    }

    pub(crate) fn race_heat(&mut self, forced: u8, cap: u8) {
        let max = if cap == 0 { MAX_HEAT } else { cap.min(MAX_HEAT) };
        self.initial_heat = forced.clamp(1, max);
        self.heat_bounds = (self.initial_heat, max);
        self.reset();
    }

    pub fn reset(&mut self) {
        self.value = f32::from(self.initial_heat);
        self.restart_chase();
    }

    pub fn restart_chase(&mut self) {
        self.chase = Chase::new(self.profile());
    }

    pub(crate) fn restore_heat(&mut self, value: f32) {
        self.value = value.max(f32::from(self.heat_bounds.0)).min(f32::from(self.heat_bounds.1));
        self.restart_chase();
    }

    pub(crate) fn shelter(&mut self, safehouse: bool, dt: f32) {
        if self.ambient && self.phase() == Phase::Cooldown && self.chase.unseen > SIGHT_GRACE {
            if safehouse {
                self.chase.phase = Phase::Escaped;
                self.chase.cooldown = 1.;
            } else {
                // 0x44484f accumulates key 0x7fcee250 in a separate clock.
                self.chase.shelter_credit += self.profile().shelter_bonus * dt;
            }
        }
    }

    pub fn heat(&self) -> u8 {
        self.value as u8
    }
    pub fn value(&self) -> f32 {
        self.value
    }
    pub fn strategy(&self) -> u32 {
        self.chase.strategy
    }
    pub fn phase(&self) -> Phase {
        self.chase.phase
    }

    /// Testing Grounds has no career clock. Count director passes, including
    /// a partially completed update, so this clock also restarts on reset.
    pub(crate) fn elapsed(&self) -> f32 {
        let chase = &self.chase;
        chase.updates as f32 * UPDATE + f32::from(chase.pass) * PASS + chase.pending as f32
    }

    /// Negative time is the initial sight grace. Reacquisition resets this
    /// meter even when the minimum cooldown duration keeps the phase latched.
    pub(crate) fn evade_progress(&self) -> f32 {
        (self.chase.unseen / SIGHT_GRACE).clamp(0., 1.)
    }
    /// Only time after the Evade meter fills belongs on the blue bar.
    /// The director's cooldown fraction includes the preceding sight grace.
    pub(crate) fn cooldown_meter(&self) -> f32 {
        let duration = self.profile().cooldown;
        let progress = self.chase.cooldown;
        if duration <= SIGHT_GRACE {
            return progress;
        }
        ((progress * duration - SIGHT_GRACE) / (duration - SIGHT_GRACE)).clamp(0., 1.)
    }
    pub fn profile(&self) -> &Profile {
        &self.profiles[usize::from(self.heat() - 1)]
    }
    pub fn fleets(&self) -> impl Iterator<Item = &rockport_assets::pursuit_profiles::Unit> {
        self.profiles.iter().map(|profile| &profile.fleet[0])
    }

    fn change_tier(&mut self) {
        self.chase.strategy_in = 0.;
        // The streaming host admits the new ground fleet on promotion.
        // Do not carry the previous row's smaller wave cap into later tiers.
        self.chase.remaining = self.profile().backup;
        self.chase.backup_in = None;
        self.chase.decision = Decision::Escalated;
    }

    pub fn escalate(&mut self) {
        if self.heat() < self.heat_bounds.1 {
            self.value = f32::from(self.heat() + 1);
            self.change_tier();
        }
    }

    fn limit(&self) -> usize {
        if self.ambient {
            (self.profile().fleet[0].limit.min(self.chase.remaining)) as usize
        } else {
            TEST_LIMITS[usize::from(self.heat() - 1)]
        }
    }

    pub fn status(&self, active: usize, reserve: usize) -> Diagnostics {
        let chase = &self.chase;
        Diagnostics {
            support: Support::default(),
            heat: self.heat(),
            heat_value: self.value.into(),
            population_limit: self.limit().min(active + reserve),
            active,
            reserve,
            arrival_in: chase.arrival_in,
            arrivals: chase.arrivals,
            retired: chase.retired,
            decision: chase.decision,
            phase: chase.phase,
            strategy: chase.strategy,
            cooldown_progress: chase.cooldown,
            bust_progress: (chase.bust / 5.).min(1.),
            backup_in: chase.backup_in,
        }
    }

    pub fn request(&mut self, active: usize, reserve: usize) {
        if self.chase.arrival_in.is_some() {
            return;
        }
        self.chase.decision = if reserve == 0 {
            Decision::NoReserve
        } else if active >= self.limit() {
            Decision::AtLimit
        } else {
            self.chase.arrival_in = Some(PLACEMENT_DELAY);
            Decision::Requested
        };
    }

    fn update(&mut self, view: Observation) {
        let before = self.heat();
        // 0x443cb5 checks state 2, not instantaneous visibility. Keep
        // intermediate precision through the division and round on FSTP.
        if self.phase() != Phase::Cooldown {
            let row = self.profile();
            let duration = f64::from(row.heat_seconds) * f64::from(row.factors[self.factor]);
            self.value = ((f64::from(self.value) + f64::from(UPDATE) / duration) as f32)
                .min(f32::from(self.heat_bounds.1));
            if self.heat() != before {
                self.change_tier();
            }
        }
        let row = &self.profiles[usize::from(self.heat() - 1)];
        self.chase.select_strategy(row);
        self.chase.observe(row, view, self.ambient);
    }

    pub fn tick(&mut self, dt: f32, view: Observation, active: usize, reserve: usize) -> bool {
        // 0x442ed3/0x442efb, 0x6ecd90. A 0.25 increment is one call
        // every four scheduler passes. The second task runs every pass.
        self.chase.pending += f64::from(dt);
        while self.chase.pending >= f64::from(PASS) {
            self.chase.pending -= f64::from(PASS);
            self.chase.pass = (self.chase.pass + 1) % 4;
            if self.chase.pass == 0 {
                self.update(view);
                if matches!(self.phase(), Phase::Escaped | Phase::Busted) {
                    return false;
                }
            }
            self.chase.bust = (self.chase.bust + self.chase.bust_delta).clamp(0., 5. + UPDATE);
        }
        if self.phase() == Phase::Cooldown {
            return false;
        }
        if reserve == 0 || active >= self.limit() {
            if self.chase.arrival_in.take().is_some() {
                self.chase.decision = if reserve == 0 {
                    Decision::NoReserve
                } else {
                    Decision::AtLimit
                };
            }
            return false;
        }
        if let Some(remaining) = &mut self.chase.arrival_in {
            // Prioritize the first backup for a lone highway witness.
            // A pending unit can still respond to the last radio report.
            if self.ambient && active < 2 && view.visible && view.speed >= 130. / 3.6 {
                *remaining = remaining.min(1.5);
            }
            *remaining = (*remaining - dt).max(0.);
            return *remaining == 0.;
        }
        if view.visible {
            self.request(active, reserve);
        }
        false
    }

    pub fn placement(&mut self, arrived: bool) {
        self.chase.arrival_in = (!arrived).then_some(PLACEMENT_RETRY);
        self.chase.arrivals += u32::from(arrived);
        self.chase.decision = if arrived {
            Decision::ReinforcementArrived
        } else {
            Decision::WaitingForPlacement
        };
    }

    pub fn retire(&mut self, destroyed: bool) {
        if destroyed {
            self.chase.remaining = self.chase.remaining.saturating_sub(1);
        }
        self.chase.retired += 1;
        self.chase.decision = Decision::UnitRetired;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rockport_assets::pursuit_profiles::{Strategy, Unit};

    const TRACK: Observation = Observation {
        nearby: 1,
        visible: true,
        nearest: 8.,
        speed: 20.,
    };
    const LOST: Observation = Observation {
        nearby: 0,
        visible: false,
        nearest: 100.,
        speed: 20.,
    };

    #[test]
    fn race_heat_survives_chase_and_grid_resets() {
        let mut d = fixture();
        d.race_heat(2, 4);
        d.restore_heat(6.);
        assert_eq!(d.heat(), 4);
        d.reset();
        assert_eq!(d.heat(), 2);
        d.restore_heat(1.);
        assert_eq!(d.heat(), 2);
        d.race_heat(0, 0);
        assert_eq!(d.heat(), 1);
    }

    fn fixture() -> Director {
        let rows = std::array::from_fn(|_| Profile {
            heat_seconds: 1.,
            factors: [120.; 15],
            cooldown: 20.,
            bust_speed_kmh: 9.,
            backup: 5,
            backup_threshold: 2,
            backup_seconds: 3.,
            fleet: vec![Unit {
                limit: 4,
                ..Default::default()
            }],
            strategies: vec![Strategy {
                id: 2,
                weight: 100.,
                delay: 40.,
            }],
            default_delay: 7.,
            ..Default::default()
        });
        let mut director = Director::new(1, rows, 0);
        director.ambient = true;
        director
    }

    fn run(d: &mut Director, updates: usize, view: Observation) {
        for _ in 0..updates {
            d.tick(UPDATE, view, 1, 0);
        }
    }

    #[test]
    fn pursuit_hud_clocks_follow_the_director_and_reset() {
        let mut d = fixture();
        d.tick(PASS * 0.5, TRACK, 1, 0);
        assert_eq!(d.elapsed(), PASS * 0.5);
        run(&mut d, 60, LOST);
        assert_eq!(d.evade_progress(), 0., "initial five seconds are grace");
        run(&mut d, 60, LOST);
        assert!((d.evade_progress() - 3. / 7.).abs() < 0.001);
        run(&mut d, 65, LOST);
        assert_eq!(d.evade_progress(), 1.);
        run(&mut d, 1, TRACK);
        assert_eq!(d.evade_progress(), 0.);
        d.reset();
        assert_eq!((d.elapsed(), d.evade_progress()), (0., 0.));
    }

    #[test]
    fn cooldown_display_counts_only_the_search_interval() {
        let mut d = fixture();
        let seconds = d.profile().cooldown;
        for fraction in [0., 0.5, 1.] {
            d.chase.cooldown = (SIGHT_GRACE + fraction * (seconds - SIGHT_GRACE)) / seconds;
            assert!((d.cooldown_meter() - fraction).abs() < 0.0001);
        }
    }

    #[test]
    fn four_pass_clock_waits_for_cooldown_and_resumes_on_reacquisition() {
        let mut d = fixture();
        for _ in 0..7 {
            d.tick(PASS * 0.5, TRACK, 1, 0);
        }
        assert_eq!(d.value(), 1.);
        d.tick(PASS * 0.5, TRACK, 1, 0);
        assert_eq!(d.value(), 1. + UPDATE / 120.);
        run(&mut d, 80, TRACK);
        run(&mut d, 90, LOST);
        assert_eq!(d.phase(), Phase::Chase);
        run(&mut d, 20, LOST);
        assert_eq!(d.phase(), Phase::Cooldown);
        let paused = d.value();
        run(&mut d, 60, LOST);
        assert!(d.chase.cooldown > 0.5);
        assert_eq!(d.value(), paused);
        run(&mut d, 3, TRACK);
        assert_eq!(d.phase(), Phase::Chase);
        assert!(d.value() > paused);
        run(&mut d, 310, LOST);
        assert_eq!(d.phase(), Phase::Escaped);
        let persisted = d.value();
        d.restart_chase();
        assert_eq!(d.value(), persisted);
        assert_eq!(d.phase(), Phase::Chase);
    }

    #[test]
    fn bust_requires_sustained_slow_proximity_and_recovers_at_speed() {
        let mut d = fixture();
        let slow = Observation { speed: 1., ..TRACK };
        run(&mut d, 60, slow);
        assert!((3.9..4.1).contains(&d.chase.bust));
        run(&mut d, 35, TRACK);
        assert_eq!(d.chase.bust, 0.);
        run(&mut d, 78, slow);
        assert_eq!(d.phase(), Phase::Busted);
    }

    #[test]
    fn strategy_pass_alternates_and_rng_uses_product_middle_bits() {
        let mut d = fixture();
        assert_eq!(Random(1).sample(65536.), 0x5bcd as f32);
        run(&mut d, 225, TRACK);
        assert_eq!(d.strategy(), 7);
        assert!(!d.chase.weighted);
        run(&mut d, 1, TRACK);
        assert!(d.chase.weighted);
        assert!((7. ..10.).contains(&d.chase.strategy_in));
        d.escalate();
        run(&mut d, 1, TRACK);
        assert_eq!(d.strategy(), 2);
        assert!((40. ..43.).contains(&d.chase.strategy_in));
        run(&mut d, 650, TRACK);
        assert_eq!(d.strategy(), 7);
    }

    #[test]
    fn only_destroyed_units_deplete_wave_and_trigger_backup() {
        let mut d = fixture();
        d.retire(false);
        for _ in 0..3 {
            d.retire(true);
        }
        assert_eq!(d.limit(), 2);
        run(&mut d, 30, TRACK);
        assert!(d.chase.backup_in.is_some());
        run(&mut d, 17, TRACK);
        assert_eq!(d.limit(), 4);
        assert!(d.chase.backup_in.is_none());
    }

    #[test]
    fn a_fast_lone_witness_can_call_backup_before_losing_contact() {
        let mut d = fixture();
        d.ambient = true;
        let fast = Observation { speed: 65., ..TRACK };
        assert!(!d.tick(0.1, fast, 1, 3));
        assert!(!d.tick(0.1, fast, 1, 3));
        assert!(d.tick(1.5, LOST, 1, 3));
        d.placement(true);
        assert!(!d.tick(0.1, fast, 2, 2));
        assert!(!d.tick(2., fast, 2, 2));
    }

    #[test]
    fn escalation_admission_retry_and_reset() {
        let mut d = fixture();
        d.ambient = false;
        d.request(1, 3);
        assert_eq!(d.status(1, 3).decision, Decision::AtLimit);
        d.escalate();
        d.request(1, 3);
        assert!(!d.tick(4., TRACK, 1, 3));
        assert!(d.tick(1., TRACK, 1, 3));
        d.placement(false);
        assert!(!d.tick(0.5, TRACK, 1, 3));
        assert!(d.tick(0.5, TRACK, 1, 3));
        d.placement(true);
        assert_eq!(d.status(2, 2).arrivals, 1);
        assert!(!d.tick(10., TRACK, 3, 1));
        d.reset();
        assert_eq!(d.heat(), 1);
        assert_eq!(d.status(1, 3).arrivals, 0);
    }

    #[test]
    #[ignore = "requires installed pursuit attributes"]
    fn installed_heat_clock() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let mut d = Director::free_roam(&bytes).unwrap();
        let mut transitions = Vec::new();
        for update in 1..=7300 {
            let before = d.heat();
            run(&mut d, 1, TRACK);
            if d.heat() != before {
                transitions.push((update, d.heat()));
            }
        }
        // Rounding the stored float on each callback delays the first
        // conversion by one update versus a double-precision accumulator.
        assert_eq!(transitions, [(1801, 2), (3601, 3), (5401, 4), (7201, 5)]);
        assert!(d.value() > 5. && d.value() < 5.02);
        run(&mut d, 9050, TRACK);
        assert_eq!(d.heat(), 6);
        run(&mut d, 9050, TRACK);
        assert_eq!(d.value(), 7.);
        let mut slow = Director::installed(1, &bytes, 255).unwrap();
        run(&mut slow, 1800, TRACK);
        assert!((slow.value() - 1.2).abs() < 0.001);
    }
}
