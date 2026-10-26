//! Camera diagnostics: real native driving plus clearly separated imposed-state
//! camera fixtures. No fixture state is used by playable driving.
use glam::{Mat4, Vec3};
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, Options, Scene};
use nfsmw_vehicle::FIXED_DT;
use std::{error::Error, io::Write, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Exact previous host camera, retained only as a before-change comparator.
#[derive(Default)]
struct HostReference {
    eye: Vec3,
    target: Vec3,
    anchor: Vec3,
}
impl HostReference {
    fn update(&mut self, position: Vec3, yaw: f32, speed: f32, dt: f32) {
        let forward = nfsmw_vehicle::forward(yaw);
        let desired =
            position - forward * (5.8 + 0.45 * (1. - (-speed.abs() / 25.).exp())) + Vec3::Y * 2.05;
        let target = position + Vec3::Y * 1.35 + forward * 2.;
        if dt >= 1. {
            self.eye = desired;
            self.target = target;
        } else {
            let travel = position - self.anchor;
            let blend = 1. - (-5.5 * dt).exp();
            self.eye = (self.eye + travel).lerp(desired, blend);
            self.target = (self.target + travel).lerp(target, blend);
        }
        self.anchor = position;
    }
    fn frame(&self, mut frame: DrivingFrame) -> DrivingFrame {
        frame.camera_eye = self.eye.to_array();
        frame.camera_target = self.target.to_array();
        frame.camera_vertical_fov_degrees = 50.;
        frame.camera_up = Vec3::Y.to_array();
        frame.camera_native_fov_turns = None;
        frame.camera_recording_fov = false;
        frame
    }
}

fn projected_bounds(scene: &Scene, frame: &DrivingFrame) -> [f32; 4] {
    let projection = if let Some(angle) = frame.camera_native_fov_turns {
        if frame.camera_recording_fov {
            nfsmw_render::chase_projection::recording_matrix(angle, 1280. / 720., 0.05, 1500.)
        } else {
            nfsmw_render::chase_projection::matrix(angle, 1280. / 720., 0.05, 1500.)
        }
    } else {
        Mat4::perspective_rh(
            frame.camera_vertical_fov_degrees.to_radians(),
            1280. / 720.,
            0.05,
            1500.,
        )
    };
    let matrix = projection
        * Mat4::look_at_rh(
            frame.camera_eye.into(),
            frame.camera_target.into(),
            frame.camera_up.into(),
        );
    let mut bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for part in &frame.mesh_transforms {
        let transform = matrix * Mat4::from_cols_array_2d(&part.matrix);
        for vertex in &scene.meshes[part.mesh_index].vertices {
            let p = transform * Vec3::from(vertex.position).extend(1.);
            if p.w <= 0. {
                continue;
            }
            let x = (p.x / p.w + 1.) * 640.;
            let y = (1. - p.y / p.w) * 360.;
            bounds[0] = bounds[0].min(x);
            bounds[1] = bounds[1].min(y);
            bounds[2] = bounds[2].max(x);
            bounds[3] = bounds[3].max(y);
        }
    }
    bounds
}

struct Recorder<'a> {
    scene: &'a Scene,
    file: std::io::BufWriter<std::fs::File>,
    reference: HostReference,
    imposed_origin: Option<Vec3>,
    frames: Vec<(String, DrivingFrame, nfsmw_render::hud::HudState)>,
}
impl Recorder<'_> {
    #[allow(clippy::too_many_arguments)] // Explicit capture labels/input/reset metadata.
    fn sample(
        &mut self,
        drive: &crate::drive::Drive,
        scenario: &str,
        kind: &str,
        tick: u32,
        input: DrivingInput,
        reset: bool,
        capture: bool,
    ) -> Result<()> {
        let state = drive.vehicle.state;
        if reset || tick.is_multiple_of(4) {
            self.reference.update(
                state.position,
                state.yaw,
                state.speed,
                if reset { 1. } else { FIXED_DT * 4. },
            );
        }
        let mut active = drive.frame();
        if let Some(origin) = self.imposed_origin {
            // Native body state remains untouched: only this explicitly
            // synthetic supplied frame follows the imposed camera-test pose.
            let translation = Mat4::from_translation(state.position - origin);
            for part in &mut active.mesh_transforms {
                part.matrix =
                    (translation * Mat4::from_cols_array_2d(&part.matrix)).to_cols_array_2d();
            }
        }
        let reference = self.reference.frame(active.clone());
        for (camera, frame) in [("active", &active), ("previous_host", &reference)] {
            let eye = Vec3::from(frame.camera_eye);
            let target = Vec3::from(frame.camera_target);
            let relative = eye - state.position;
            let look = target - eye;
            let bounds = projected_bounds(self.scene, frame);
            if !bounds.into_iter().all(f32::is_finite)
                || bounds[2] <= bounds[0]
                || bounds[3] <= bounds[1]
            {
                return Err(format!(
                    "{scenario}/{camera}: invalid projected car bounds at tick{tick}"
                )
                .into());
            }
            let heading = (-look.x).atan2(-look.z);
            let heading_error = (heading - state.yaw)
                .sin()
                .atan2((heading - state.yaw).cos());
            let mut row = vec![
                scenario.to_string(),
                kind.to_string(),
                camera.to_string(),
                format!("{:.9}", f64::from(tick) / 120.),
                tick.to_string(),
            ];
            row.extend(
                [
                    state.speed * 3.6,
                    state.velocity.x,
                    state.velocity.y,
                    state.velocity.z,
                    state.position.x,
                    state.position.y,
                    state.position.z,
                    state.yaw,
                    state.pitch,
                    state.roll,
                    eye.x,
                    eye.y,
                    eye.z,
                    target.x,
                    target.y,
                    target.z,
                    Vec3::new(relative.x, 0., relative.z).length(),
                    relative.y,
                    heading_error,
                    look.y.atan2(Vec3::new(look.x, 0., look.z).length()),
                    frame.camera_vertical_fov_degrees,
                    bounds[0],
                    bounds[1],
                    bounds[2],
                    bounds[3],
                    bounds[2] - bounds[0],
                    bounds[3] - bounds[1],
                    input.throttle,
                    input.brake,
                    input.steering,
                ]
                .map(|v| format!("{v:.9}")),
            );
            row.extend([
                u8::from(input.handbrake).to_string(),
                u8::from(reset).to_string(),
                u8::from(drive.vehicle.telemetry.collided).to_string(),
                u8::from(drive.vehicle.telemetry.boundary_blocked).to_string(),
            ]);
            row.push(state.gear.to_string());
            row.extend(
                [
                    state.engine_rpm,
                    state.angular_velocity.x,
                    state.angular_velocity.y,
                    state.angular_velocity.z,
                ]
                .map(|v| format!("{v:.9}")),
            );
            row.extend(
                drive
                    .vehicle
                    .suspension_displacements()
                    .map(|v| format!("{v:.9}")),
            );
            writeln!(self.file, "{}", row.join(","))?;
        }
        if capture {
            let hud = drive.hud_frame();
            self.frames
                .push((format!("{scenario}-{tick:04}-active"), active, hud));
            self.frames.push((
                format!("{scenario}-{tick:04}-previous-host"),
                reference,
                hud,
            ));
        }
        Ok(())
    }
}

pub(crate) fn run(
    root: &Path,
    destination: &Path,
    capture: Option<Options>,
    recording_fov: bool,
) -> Result<()> {
    std::fs::create_dir_all(destination)?;
    let (mut scene, mut drive, report) = crate::drive::load(root)?;
    drive.set_recording_projection(recording_fov);
    drive.diagnostic_flat_scene(&mut scene)?;
    drive.presentation_started();
    let mut recorder = Recorder {
        scene: &scene,
        file: std::io::BufWriter::new(std::fs::File::create(destination.join("camera.csv"))?),
        reference: HostReference::default(),
        imposed_origin: None,
        frames: Vec::new(),
    };
    writeln!(recorder.file,"scenario,fixture,camera,time_s,tick,speed_kmh,vx,vy,vz,x,y,z,yaw_rad,body_pitch_rad,body_roll_rad,eye_x,eye_y,eye_z,target_x,target_y,target_z,boom_horizontal_m,eye_height_m,heading_error_rad,look_pitch_rad,vertical_fov_deg,car_left_px,car_top_px,car_right_px,car_bottom_px,car_width_px,car_height_px,throttle,brake,steering,handbrake,reset,collided,boundary_blocked,gear,rpm,angular_vx,angular_vy,angular_vz,wheel0_suspension_m,wheel1_suspension_m,wheel2_suspension_m,wheel3_suspension_m")?;
    std::fs::write(destination.join("fixture.txt"),format!("{report}\nCamera-only M5 diagnostics at1280x720. Active recording projection: {recording_fov}. Original meshes/textures/native physics are preserved. Native-driving cases use actual vehicle.step with the unchanged automatic test default, no injected state. The original recording uses manual Q/E; these inputs and shift times are not a matched replay. Camera-only cases impose explicit synthetic state without physics stepping and translate supplied render-frame meshes by imposedposition-origin; the internal rigid body remains untouched. These are test signals, never claims about car handling. Flat diagnostic floor is not playable geography. Previous_host is exact pre-change camera fit (50deg vertical FOV, target forward2m/height1.35m, boom5.8+0.45*(1-exp(-abs(speed)/25)),height2.05m,transported first-order smoothing rate5.5); no obstacle collision is expected on flat floor. Vehicle/CSV samples120Hz, camera updates30Hz after every4physics ticks with admitted4*FIXED_DT. Chosen fixture cadence matches recording image cadence but does not prove original camera updates30Hz. Car bounds project all transformed original car vertices including wheels into1280x720; no video world-space calibration. Sparse GPU snapshots at declared presentation ticks supplement complete CPU traces. No original/Rust input synchronization or visual parity is asserted.\n"))?;

    for scenario in [
        "stationary",
        "launch",
        "braking",
        "turn-left",
        "turn-right",
        "recovery",
        "reset",
    ] {
        drive.reset();
        for tick in 1..=240 {
            drive.step(DrivingInput::default(), FIXED_DT);
            if tick % 4 == 0 {
                drive.update_visuals(FIXED_DT * 4.);
            }
        }
        recorder.sample(
            &drive,
            scenario,
            "native_driving",
            0,
            DrivingInput::default(),
            true,
            true,
        )?;
        for tick in 1..=1200 {
            let mut input = DrivingInput::default();
            if scenario != "stationary" {
                if tick <= 720 {
                    input.throttle = 1.;
                } else if scenario == "braking" {
                    input.brake = 1.;
                } else if (scenario == "turn-left"
                    || scenario == "turn-right"
                    || scenario == "recovery")
                    && tick <= 780
                {
                    input.steering = if scenario == "turn-right" { -1. } else { 1. };
                }
            }
            let reset = scenario == "reset" && tick == 960;
            if reset {
                drive.reset();
            } else {
                drive.step(input, FIXED_DT);
                if tick % 4 == 0 {
                    drive.update_visuals(FIXED_DT * 4.);
                }
            }
            if drive.vehicle.telemetry.collided || drive.vehicle.telemetry.boundary_blocked {
                return Err(format!("camera {scenario} hit fixture guard at tick{tick}").into());
            }
            recorder.sample(
                &drive,
                scenario,
                "native_driving",
                tick,
                input,
                reset,
                [360, 720, 752, 780, 956, 960, 1200].contains(&tick),
            )?;
        }
    }
    // Imposed state is isolated from integration. It establishes transfer
    // behavior at exact signals and is never a vehicle-performance result.
    for (scenario, speed, lateral, yaw_rate) in [
        ("constant-low", 10., 0., 0.),
        ("constant-medium", 100., 0., 0.),
        ("constant-high", 350., 0., 0.),
        ("lateral-left", 100., -8., 0.),
        ("lateral-right", 100., 8., 0.),
        ("heading-left", 100., 0., 0.25),
        ("heading-right", 100., 0., -0.25),
    ] {
        drive.reset();
        let origin = drive.vehicle.state.position;
        recorder.imposed_origin = Some(origin);
        for tick in 0..=360 {
            let t = tick as f32 * FIXED_DT;
            let state = &mut drive.vehicle.state;
            state.speed = speed / 3.6;
            state.yaw = yaw_rate * t;
            state.velocity = Vec3::new(lateral, 0., -speed / 3.6);
            state.position = origin + state.velocity * t;
            if tick == 0 {
                drive.diagnostic_camera_update(1.);
            } else if tick % 4 == 0 {
                drive.update_visuals(FIXED_DT * 4.);
            }
            recorder.sample(
                &drive,
                scenario,
                "imposed_camera_state",
                tick,
                DrivingInput::default(),
                tick == 0,
                [0, 60, 120, 240, 360].contains(&tick),
            )?;
        }
    }
    recorder.file.flush()?;
    let frames = recorder.frames;
    if let Some(mut options) = capture {
        options.capture_dir = Some(destination.into());
        options.width = 1280;
        options.height = 720;
        nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())?;
    }
    Ok(())
}

/// Same-body before/after framing comparison. Grades and turns are imposed
/// camera inputs, not a physics replay or a claim about original terrain queries.
pub(crate) fn run_framing(
    root: &Path,
    destination: &Path,
    capture: Option<Options>,
    recording_fov: bool,
) -> Result<()> {
    std::fs::create_dir_all(destination)?;
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    drive.set_recording_projection(recording_fov);
    drive.diagnostic_flat_scene(&mut scene)?;
    drive.diagnostic_disable_camera_obstacles();
    let floor = scene.meshes.len() - 1;
    let mut frames = Vec::new();
    let mut csv = std::io::BufWriter::new(std::fs::File::create(destination.join("framing.csv"))?);
    writeln!(csv, "scenario,time_s,camera,grade_deg,speed_mps,eye_height,target_height,down_pitch_deg,horizontal_boom,fov_deg,center_x,center_y,width,height,up_x,up_y,up_z")?;
    for scenario in [
        "stationary",
        "constant",
        "acceleration",
        "downhill",
        "uphill",
        "flat-down-flat",
        "flat-up-flat",
        "gentle-turn",
        "sharp-turn",
    ] {
        drive.reset();
        let origin = drive.vehicle.state.position;
        let initial_yaw = drive.vehicle.state.yaw;
        let initial = drive.frame();
        let undo = Mat4::from_rotation_y(-initial_yaw) * Mat4::from_translation(-origin);
        let mut position = origin;
        let mut last_delta: Option<Vec3> = None;
        for tick in 0..=180 {
            let t = tick as f32 / 30.;
            // Smooth entry/exit over two seconds; no discontinuous grade steps.
            let transition = if t < 1. {
                0.
            } else if t < 3. {
                0.5 - 0.5 * (std::f32::consts::PI * (t - 1.) / 2.).cos()
            } else if t < 5. {
                0.5 + 0.5 * (std::f32::consts::PI * (t - 3.) / 2.).cos()
            } else {
                0.
            };
            let grade = match scenario {
                "downhill" => -8_f32.to_radians(),
                "uphill" => 8_f32.to_radians(),
                "flat-down-flat" => -8_f32.to_radians() * transition,
                "flat-up-flat" => 8_f32.to_radians() * transition,
                _ => 0.,
            };
            let yaw = match scenario {
                "gentle-turn" => 0.08 * (t - 1.).clamp(0., 3.),
                "sharp-turn" => 0.5 * (t - 1.).clamp(0., 3.),
                _ => 0.,
            };
            let speed = match scenario {
                "stationary" => 0.,
                "acceleration" => t * 5.,
                _ => 100. / 3.6,
            };
            let rotation = Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(grade);
            let velocity = rotation.transform_vector3(-Vec3::Z) * speed;
            if tick != 0 {
                position += velocity / 30.;
            }
            drive.vehicle.state.position = position;
            drive.vehicle.state.yaw = yaw;
            drive.vehicle.state.pitch = grade;
            drive.vehicle.state.velocity = velocity;
            drive.vehicle.state.speed = speed;
            drive.diagnostic_camera_update(if tick == 0 { 1. } else { 1. / 30. });
            let mut after = drive.frame();
            // Correct supplied render pose without touching the simulated body.
            let pose = Mat4::from_translation(position) * rotation * undo;
            after.mesh_transforms = initial
                .mesh_transforms
                .iter()
                .cloned()
                .map(|mut part| {
                    part.matrix =
                        (pose * Mat4::from_cols_array_2d(&part.matrix)).to_cols_array_2d();
                    part
                })
                .collect();
            let mut before = after.clone();
            before.camera_eye[1] -= crate::camera_framing::CLOSE_EYE_LIFT;
            before.camera_target[1] += crate::camera_framing::CLOSE_TARGET_DROP;
            let delta = Vec3::from(after.camera_eye) - Vec3::from(before.camera_eye);
            if let Some(previous) = last_delta {
                assert!(
                    delta.distance(previous) < 3e-5,
                    "framing added slope-dependent motion"
                );
            }
            last_delta = Some(delta);
            for (label, mut frame) in [("before", before), ("after", after)] {
                let eye = Vec3::from(frame.camera_eye);
                let target = Vec3::from(frame.camera_target);
                let look = target - eye;
                let bounds = projected_bounds(&scene, &frame);
                if !bounds.iter().all(|v| v.is_finite())
                    || bounds[2] <= bounds[0]
                    || bounds[3] <= bounds[1]
                {
                    return Err(
                        format!("{scenario}/{label}: invalid bounds at {t}: {bounds:?}").into(),
                    );
                }
                let horizontal = Vec3::new(eye.x - position.x, 0., eye.z - position.z).length();
                let down = (-look.y)
                    .atan2(Vec3::new(look.x, 0., look.z).length())
                    .to_degrees();
                writeln!(csv, "{scenario},{t},{label},{},{speed},{},{},{down},{horizontal},{},{},{},{},{},{},{},{}",
                    grade.to_degrees(),eye.y-position.y,target.y-position.y,frame.camera_vertical_fov_degrees,
                    (bounds[0]+bounds[2])/2560.,(bounds[1]+bounds[3])/1440.,
                    (bounds[2]-bounds[0])/1280.,(bounds[3]-bounds[1])/720.,
                    frame.camera_up[0],frame.camera_up[1],frame.camera_up[2])?;
                if [0, 60, 90, 120, 180].contains(&tick) {
                    // A moving tangent-plane fixture, not an actual Rockport slope.
                    frame.mesh_transforms.push(nfsmw_render::MeshTransform {
                        mesh_index: floor,
                        matrix: (Mat4::from_translation(position)
                            * Mat4::from_rotation_x(grade)
                            * Mat4::from_translation(-origin))
                        .to_cols_array_2d(),
                    });
                    frames.push((
                        format!("{scenario}-{tick:03}-{label}"),
                        frame,
                        drive.hud_frame(),
                    ));
                }
            }
        }
    }
    csv.flush()?;
    std::fs::write(destination.join("README.txt"), "Nine synthetic camera-only scenarios; 30Hz; same BMW pose before/after; no physics stepping. Before = corrected native camera without the framing adjustment. After = identical native output with eye+0.25m and target-0.25m. Road is a moving tangent plane, +/-8 degrees, not recovered Rockport terrain. Camera obstruction disabled only in this fixture; production guard is unchanged. Transition grades use smooth cosine ramps. Bounding boxes include transformed vehicle vertices and are normalized to 1280x720. HUD speed reflects imposed state; gear/RPM are not a drive replay. No original-game parity claim.\n")?;
    if let Some(mut options) = capture {
        options.capture_dir = Some(destination.into());
        options.width = 1280;
        options.height = 720;
        nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original installed assets"]
    fn framing_grades_remain_finite_and_add_no_transition_motion() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let out = std::env::temp_dir().join(format!("nfsmw-framing-{}", std::process::id()));
        run_framing(Path::new(&root), &out, None, true).unwrap();
    }
    #[test]
    #[ignore = "requires original installed assets"]
    fn camera_scenarios_preserve_native_guards_and_emit_finite_geometry() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let out = std::env::temp_dir().join(format!("nfsmw-camera-{}", std::process::id()));
        run(Path::new(&root), &out, None, false).unwrap();
        let text = std::fs::read_to_string(out.join("camera.csv")).unwrap();
        let mut lines = text.lines();
        let header: Vec<_> = lines.next().unwrap().split(',').collect();
        let column = |name| header.iter().position(|h| *h == name).unwrap();
        let mut samples = 0;
        for line in lines {
            let row: Vec<_> = line.split(',').collect();
            assert_eq!(row.len(), header.len());
            for name in [
                "boom_horizontal_m",
                "car_width_px",
                "car_height_px",
                "vertical_fov_deg",
            ] {
                let value = row[column(name)].parse::<f32>().unwrap();
                assert!(value.is_finite() && value > 0., "{name}: {line}");
            }
            assert_eq!(row[column("collided")], "0");
            assert_eq!(row[column("boundary_blocked")], "0");
            samples += 1;
        }
        assert_eq!(samples, 2 * (7 * 1201 + 7 * 361));
    }
}
