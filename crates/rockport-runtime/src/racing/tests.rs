use super::{
    course::{Control, Route},
    director::{Director, Outcome, Sample},
    *,
};
use nfsmw_formats::event_barriers::races::Gate;

/// Convert the line planner's target into player input for full-course tests.
/// The production player steering filter, gearbox and tyres stay enabled.
pub(crate) struct Pilot(driver::Driver, crate::pursuit_grounds::Unit);
impl Pilot {
    pub(crate) fn new(root: &std::path::Path) -> Result<Self, Box<dyn std::error::Error>> {
        let source = rockport_assets::vehicles::Source::open(root)?;
        let unit = driver::installed(&source, &source.attributes()?, "BMWM3GTRE46")?.0;
        Ok(Self(driver::Driver::new(0), unit))
    }
    pub(crate) fn controls(&mut self, drive: &crate::drive::Drive) -> nfsmw_render::DrivingInput {
        self.plan(drive, false)
    }
    pub(crate) fn field_controls(
        &mut self,
        drive: &crate::drive::Drive,
    ) -> nfsmw_render::DrivingInput {
        self.plan(drive, true)
    }
    fn plan(&mut self, drive: &crate::drive::Drive, field: bool) -> nfsmw_render::DrivingInput {
        let race = drive.race.as_ref().unwrap();
        let p = &race.director.players[0];
        if race.director.countdown > 0. || !p.active() {
            return Default::default();
        }
        let traffic = if field { race.test_traffic() } else { &[] };
        let input = self.0.step(
            &drive.vehicle,
            &self.1,
            &race.course.route,
            p.along,
            0.,
            Difficulty::Hard,
            race.course.event.mode,
            &race
                .obstacles()
                .chain(traffic.iter().copied())
                .collect::<Vec<_>>(),
            &drive.world,
            nfsmw_vehicle::FIXED_DT,
        );
        let state = drive.vehicle.state;
        let aim = (self.0.aim - state.position).with_y(0.).normalize_or_zero();
        let nose = nfsmw_vehicle::forward(state.yaw);
        let steer = nose.cross(aim).y.atan2(nose.dot(aim)) * 2.25;
        let mut throttle = input.throttle.max(0.);
        let mut brake = input.brake.max(-input.throttle);
        if race.course.event.mode == Mode::Tollbooth && input.throttle >= 0. {
            // A player can carry more speed through a bend than the
            // cautious stock rival plan. Only change test pedal demands.
            let target = self.0.target_speed + 20.;
            brake = ((state.speed - target) / 4.).clamp(0., 1.);
            throttle = ((target - state.speed) * 0.55).clamp(0., 1.);
        }
        if field && input.throttle >= 0. && brake > 0. && state.speed < 2.5 {
            // Direct AI brake holds the car. The player brake key requests
            // reverse at low speed (native_input::direction_request).
            // Release for idle braking, or use the forward key to stop a
            // reversing car. Explicit reverse requests still use brake.
            throttle = if state.speed < -0.5 { brake } else { 0. };
            brake = 0.;
        }
        nfsmw_render::DrivingInput {
            throttle,
            brake,
            steering: if race.course.event.mode == Mode::Drag {
                // A key tap changes the lane by 3.3 m. Choose the closest
                // available lane to the planner's lateral target.
                let delta = race.test_drag_lane() - self.0.planned_lane();
                if delta.abs() > 1.65 {
                    delta.signum()
                } else {
                    0.
                }
            } else if input.throttle < 0. {
                input.steer
            } else {
                steer.clamp(-1., 1.)
            },
            handbrake: input.handbrake,
            ..Default::default()
        }
    }
}

fn track(kind: RaceKind) -> Course {
    let marker = Gate {
        position: [0.; 3],
        heading_deg: 0.,
        width: 10.,
        bonus_s: 0.,
    };
    let src = RaceEvent {
        name: "test".into(),
        code: "T".into(),
        kind,
        laps: 2,
        opponents: vec!["one".into(), "two".into()],
        opponent_presets: vec![],
        opponent_starts: vec![],
        skills: vec![],
        performance_floor: 0.,
        start: marker,
        finish: marker,
        reverse: None,
        checkpoints: vec![marker],
        speedtraps: vec![],
        speed_penalty_per_s: 5.,
        initial_time_s: 2.,
        length_m: 100.,
        bin: 10,
        traffic_level: 0,
        effective_traffic_level: 0,
        traffic_spawns: vec![],
        cops_in_race: false,
        cop_density: 0,
        max_heat: 0,
        forced_heat: 0,
        difficulty_level: 50,
        catch_up: false,
        catch_up_override: false,
        catch_up_skill: 0.,
        boss: false,
        cash: 0,
    };
    let gate = |distance, bonus| Control {
        point: Vec3::X * distance,
        forward: Vec3::X,
        half_width: 5.,
        distance,
        bonus,
    };
    Course {
        event: Event::from(&src),
        src,
        route: Route::new(vec![Vec3::ZERO, Vec3::X * 100.], false).unwrap(),
        gates: vec![gate(40., 3.), gate(100., 0.)],
        cameras: vec![gate(30., 0.)],
        scenery: Default::default(),
        fallback_legs: 0,
        grid_distance: 0.,
    }
}
fn launch(c: &Course, n: usize) -> Director {
    let mut d = Director::new(c, std::iter::repeat_n(Vec3::ZERO, n));
    for _ in 0..360 {
        assert!(d.hold(1. / 120.));
    }
    assert!(!d.hold(1. / 120.));
    assert_eq!(d.elapsed, 0.);
    d
}
fn sample(x: f32) -> Sample {
    Sample {
        position: Vec3::X * x,
        speed: 25.,
        impact: false,
    }
}
fn step(c: &Course, d: &mut Director, xs: &[f32]) {
    d.advance(c, 1., xs.iter().copied().map(sample));
}

/// Walk the selected road through the actual gate logic. This checks ordering,
/// seam handling and scoring separately from the physical driving tests.
pub(super) fn traverse(c: &Course) -> Result<(), String> {
    let n = 1 + usize::from(c.event.opponents);
    let mut d = Director::new(c, std::iter::repeat_n(c.route.sample(c.grid_distance), n));
    d.countdown = 0.;
    assert_eq!(d.laps, c.event.laps);
    d.time_limit = f32::INFINITY;
    let mut distance = c.grid_distance;
    let length = c.route.length();
    let end = length * f32::from(d.laps);
    while distance < end + 2. {
        distance += 1.;
        let p = if distance > length && !c.route.closed {
            c.route.sample(length) + c.route.tangent(length) * (distance - length)
        } else {
            c.route.sample(distance)
        };
        d.advance(
            c,
            0.025,
            std::iter::repeat_n(
                Sample {
                    position: p,
                    speed: 40.,
                    impact: false,
                },
                n,
            ),
        );
        if d.complete {
            if !matches!(d.players[0].outcome, Outcome::Finished(_)) {
                return Err(d.phase().into());
            }
            if d.players[0].traps != c.cameras.len() {
                return Err(format!(
                    "scored {} of {} cameras",
                    d.players[0].traps,
                    c.cameras.len()
                ));
            }
            if (end - distance).abs() > 3. {
                return Err(format!("early finish at {distance} of {end}"));
            }
            return Ok(());
        }
    }
    let p = &d.players[0];
    Err(format!(
        "did not finish at lap {} control {}/{} ({:.2} m)",
        p.lap,
        p.next + 1,
        c.gates.len(),
        c.gates[p.next].distance
    ))
}

#[test]
fn sprint_rejects_missed_gate_wrong_way_and_other_storey() {
    let c = track(RaceKind::Sprint);
    let mut d = launch(&c, 1);
    for y in [12., 0.] {
        d.advance(
            &c,
            1.,
            std::iter::once(Sample {
                position: Vec3::new(55., y, 12.),
                ..sample(0.)
            }),
        );
    }
    step(&c, &mut d, &[102.]);
    step(&c, &mut d, &[0.]);
    assert_eq!(d.players[0].next, 0);
    step(&c, &mut d, &[50.]);
    step(&c, &mut d, &[105.]);
    assert!(d.complete);
    assert_eq!(d.phase(), "Victory");
    let t = d.elapsed;
    step(&c, &mut d, &[0.]);
    assert_eq!(t, d.elapsed);
    assert!(d.hold(1.));
}

#[test]
fn sprint_places_by_fraction_of_finish_tick() {
    let c = track(RaceKind::Sprint);
    let mut d = launch(&c, 2);
    step(&c, &mut d, &[50., 50.]);
    step(&c, &mut d, &[100., 110.]);
    assert_eq!(d.players[0].rank, 2);
    assert_eq!(d.players[0].outcome, Outcome::Finished(2.));
    assert!(d.complete);
}

#[test]
fn circuit_requires_every_lap_and_measures_best() {
    let c = track(RaceKind::Circuit);
    let mut d = launch(&c, 2);
    for x in [50., 100., 0., 50.] {
        step(&c, &mut d, &[x, 0.]);
    }
    assert_eq!(d.players[0].lap, 2);
    assert!(!d.complete);
    step(&c, &mut d, &[100., 0.]);
    assert!(d.complete);
    assert_eq!(d.players[0].best_lap, 2.);
    assert_eq!(d.players[0].last_lap, 3.);
}

#[test]
fn knockout_removes_exactly_one_per_lap_even_on_shared_finish_ticks() {
    let c = track(RaceKind::LapKnockout);
    let mut d = launch(&c, 3);
    step(&c, &mut d, &[50., 50., 50.]);
    step(&c, &mut d, &[108., 103., 101.]);
    assert_eq!(d.players[2].outcome, Outcome::Out("Knocked out"));
    for x in [0., 50.] {
        step(&c, &mut d, &[x, x, 0.]);
    }
    step(&c, &mut d, &[102., 103., 0.]);
    assert!(d.complete);
    assert_eq!(d.players[0].rank, 2);
    assert_eq!(d.players[1].rank, 1);
    assert_eq!(d.players[2].rank, 3);
    assert_eq!(d.phase(), "Knocked out");
    let mut d = launch(&c, 3);
    step(&c, &mut d, &[0., 50., 50.]);
    step(&c, &mut d, &[0., 110., 0.]);
    assert!(!d.complete);
    step(&c, &mut d, &[0., 0., 110.]);
    assert!(d.complete);
    assert_eq!(d.players[0].rank, 3);
}

#[test]
fn speedtrap_cannot_farm_a_camera_and_deducts_only_late_time() {
    let c = track(RaceKind::Speedtrap);
    let mut d = launch(&c, 2);
    for x in [20., 50., 20., 50.] {
        step(&c, &mut d, &[x, x]);
    }
    assert_eq!(d.players[0].traps, 1);
    assert_eq!(d.players[0].score, 90.);
    step(&c, &mut d, &[100., 50.]);
    assert_eq!(d.phase(), "Awaiting scores");
    step(&c, &mut d, &[110., 75.]);
    step(&c, &mut d, &[110., 125.]);
    assert_eq!(d.players[1].score, 82.5);
    assert_eq!(d.phase(), "Victory");
}

#[test]
fn tollbooth_uses_crossing_time_for_bonuses_and_expiry() {
    let c = track(RaceKind::Tollbooth);
    let mut d = launch(&c, 1);
    step(&c, &mut d, &[20.]);
    step(&c, &mut d, &[40.]);
    assert_eq!(d.time_limit, 5.);
    for x in [45., 70., 101.] {
        step(&c, &mut d, &[x]);
    }
    assert_eq!(d.phase(), "Victory");
    let mut d = launch(&c, 1);
    d.advance(&c, 3., std::iter::once(sample(42.)));
    assert_eq!(d.phase(), "Time expired");
}

#[test]
fn drag_requires_an_impact_for_a_crash_loss() {
    let c = track(RaceKind::Drag);
    let mut d = launch(&c, 2);
    step(&c, &mut d, &[30., 30.]);
    let stopped = Sample {
        speed: 0.,
        impact: true,
        ..sample(31.)
    };
    d.advance(
        &c,
        1.,
        [
            stopped,
            Sample {
                impact: false,
                ..stopped
            },
        ]
        .into_iter(),
    );
    assert_eq!(d.phase(), "Totalled");
    assert_eq!(d.players[0].rank, 2);
    assert!(d.players[1].active());
}
