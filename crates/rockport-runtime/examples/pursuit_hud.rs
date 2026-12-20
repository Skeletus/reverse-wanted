//! Synthetic HUD checkpoints against one installed street scene. All states
//! use the gameplay renderer. No career file is opened or changed.
//! cargo run --offline -p rockport-runtime --example pursuit_hud -- 1024 768
use nfsmw_render::{
    hud::{HudAssets, HudState, MapCar, PursuitPhase, PursuitState},
    Driver, DrivingFrame, DrivingInput, Options, SceneUpdate,
};
use rockport_runtime::{drive, pursuit_career::RELEASE_FEE};
use std::{env, error::Error, path::PathBuf};

// Keep the actual scenery upload and acknowledgement path. A single sector
// can end between the car and its chase camera.
struct Preview {
    car: drive::Drive,
    hud: HudState,
}

impl Driver for Preview {
    fn reset(&mut self) {
        self.car.reset();
    }
    fn step(&mut self, input: DrivingInput, dt: f32) {
        self.car.step(input, dt);
    }
    fn frame(&self) -> DrivingFrame {
        self.car.frame()
    }
    fn hud_assets(&self) -> Option<HudAssets> {
        self.car.hud_assets()
    }
    fn hud_frame(&self) -> HudState {
        self.hud
    }
    fn sectors_ready(&mut self, ids: &[u32]) {
        self.car.sectors_ready(ids);
    }
    fn take_scene_updates(&mut self) -> Vec<SceneUpdate> {
        self.car.take_scene_updates()
    }
    fn residency_scene_updates(&self) -> Vec<SceneUpdate> {
        self.car.residency_scene_updates()
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let size: Vec<u32> = env::args()
        .skip(1)
        .map(|v| v.parse())
        .collect::<Result<_, _>>()?;
    let (width, height) = match size.as_slice() {
        [] => (1280, 720),
        &[w, h] if w > 0 && h > 0 => (w, h),
        _ => return Err("give width and height in pixels or omit both".into()),
    };
    let mut output = PathBuf::from("target/pursuit-hud");
    if !size.is_empty() {
        output.push(format!("{width}x{height}"));
    }
    let options = Options {
        width,
        height,
        capture_dir: Some(output),
        ..Default::default()
    };
    let (mut scene, mut car, _) = drive::load_at(&root, None)?;
    car.enable_rockport(&root, &mut scene)?;
    let snapshot = PursuitState {
        heat: 5,
        elapsed: 213.47,
        bounty: 147_250,
        cost_to_state: 85_450,
        disabled: 3,
        damaged: 5,
        completed_goals: 4,
        goal_count: 7,
        goal_flags: 3,
        roadblocks: 4,
        spikes_dodged: 2,
        infractions: 5,
        infraction_bits: 0b0011_1011,
        last_infraction: "Excessive speeding",
        ticket_age: 1.,
        ticket_lines: [
            ("Excessive speeding", 1.),
            ("Speeding", 1.2),
            ("", 0.),
            ("", 0.),
        ],
        objective: "Escape with 4 infractions",
        total_bounty: 684_700,
        cash: 27_950,
        strikes: 2,
        release_fee: RELEASE_FEE,
        summary_age: 1.,
        ..Default::default()
    };
    use PursuitPhase::*;
    let states = [
        ("radar", PursuitState::default()),
        (
            "chase",
            PursuitState {
                phase: Chase,
                elapsed: 218.47,
                units: 6,
                evade: 0.36,
                backup_in: Some(42.3),
                elite: true,
                roadblock: true,
                spikes: true,
                air: true,
                caption: "Spike strip ahead. Stay clear.",
                ..snapshot
            },
        ),
        (
            "arrest",
            PursuitState {
                phase: Chase,
                units: 4,
                bust: 0.87,
                ticket_age: 9.,
                backup_in: Some(4.2),
                suv: true,
                roadblock: true,
                ..snapshot
            },
        ),
        (
            "search",
            PursuitState {
                phase: Cooldown,
                display_time: Some(189.17),
                cooldown: 0.14,
                ticket_age: 0.9,
                last_infraction: "Resisting arrest",
                ..snapshot
            },
        ),
        (
            "cooldown",
            PursuitState {
                phase: Cooldown,
                display_time: Some(189.17),
                cooldown: 0.67,
                hiding_rate: 9.,
                ticket_age: 12.,
                caption: "Contact lost. Search the area.",
                ..snapshot
            },
        ),
        (
            "escaped",
            PursuitState {
                phase: Escaped,
                milestones: 2,
                reward: 16975,
                caption: "End the search. Return to patrol.",
                ..snapshot
            },
        ),
        (
            "moving",
            PursuitState {
                phase: Escaped,
                milestones: 2,
                reward: 16975,
                ..snapshot
            },
        ),
        (
            "wrecked",
            PursuitState {
                phase: Wrecked,
                fine: 2104,
                infraction_bits: 0xff,
                infractions: 8,
                ..snapshot
            },
        ),
        (
            "camera",
            PursuitState {
                phase: Busted,
                fine: 2104,
                summary_age: 0.92,
                ..snapshot
            },
        ),
        (
            "busted",
            PursuitState {
                phase: Busted,
                fine: 2_104,
                strikes: 3,
                release_in: 29,
                caption: "Driver in custody. Clear the channel.",
                ..snapshot
            },
        ),
        (
            "impounded",
            PursuitState {
                phase: Impounded,
                strikes: 3,
                release_in: 14,
                cash: snapshot.cash,
                heat: 1,
                release_fee: RELEASE_FEE,
                ..Default::default()
            },
        ),
    ];
    let labels = states.iter().map(|(label, _)| label.to_string()).collect();
    let preview = Preview {
        car,
        hud: HudState::default(),
    };
    nfsmw_render::capture_streaming_driver(
        scene,
        options,
        preview,
        labels,
        |preview, i| {
            if i == 0 {
                for _ in 0..300 {
                    preview.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
                }
            }
            let (label, state) = states[i];
            let mut hud = preview.car.hud_frame();
            hud.time_seconds = 215. + i as f32 * 12.;
            hud.speed_mps = if label == "moving" { 28. } else { 0. };
            hud.heat = Some(if matches!(state.phase, Busted | Impounded | Wrecked) {
                1.
            } else {
                f32::from(state.heat) + 0.36
            });
            hud.pursuit = (label != "radar").then_some(state);
            if label == "radar" {
                hud.police_radar = Some([45., 0.76]);
                hud.heat = Some(1.);
            }
            if matches!(state.phase, Chase | Cooldown) {
                let map = hud.map.as_mut().unwrap();
                let [x, z] = map.player.xz;
                map.breakers[0] = Some([x - 130., z + 210.]);
                map.hiding_spots[0] = Some([x + 190., z - 120.]);
                map.safehouses[0] = Some([x + 310., z + 120.]);
                hud.police_damage = Some(0.48);
                if matches!(state.phase, Chase) {
                    if label == "chase" {
                        hud.speed_mps = 58.;
                        hud.rpm = 6_300.;
                        hud.gear = 5;
                    }
                    map.spikes = state.spikes;
                    map.roadblock = Some([x - 160., z - 245.]);
                    map.air = state.air.then_some(MapCar {
                        xz: [x - 245., z - 75.],
                        ..map.player
                    });
                    map.police[0] = Some(MapCar {
                        xz: [x + 60., z + 140.],
                        lights: true,
                        ..map.player
                    });
                }
            }
            preview.hud = hud;
            Ok(())
        },
        |p| p.car.streaming_ready(),
    )
}
