//! Offscreen inspection using installed civilian models, native lane geometry,
//! actual NPC transforms and the same streaming uploads as gameplay.
//! cargo run --offline -p rockport-runtime --example civilian_lighting -- target/lights all
//! Use the grounds-hitches job for daylight views of the coupling and tandem.
use glam::{Mat4, Quat, Vec3};
use nfsmw_render::{CameraLimits, Driver, DrivingFrame, DrivingInput, Options, Scene, SceneUpdate};
use rockport_assets::{
    catalog::Catalog,
    vehicles::{self, Role, CIVILIAN},
};
use rockport_document::{Document, SceneKind};
use rockport_runtime::{
    drive::{self, Drive},
    project,
    traffic_grounds::{self, EffectPreview},
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
// Four tunnel approaches, the coastal road and six long lane segments
// with resident physical support at all three initial offsets.
const SITES: [(u32, u32); 11] = [
    (10068, 10070),
    (10111, 360),
    (3872, 3008),
    (6546, 6546),
    (10071, 10069),
    (361, 10110),
    (6561, 6561),
    (3667, 3667),
    (6617, 6617),
    (1017, 1017),
    (635, 635),
];

#[derive(Clone, Copy)]
struct Subject {
    name: &'static str,
    origin: Vec3,
    rotation: Quat,
    low: Vec3,
    high: Vec3,
    speed: f32,
}

impl Subject {
    fn frame(self, angle: &str) -> (Vec3, Vec3) {
        let span = self.high - self.low;
        let y = (span.y * 0.39).clamp(0.58, 1.12);
        let distance = (span.x * 1.38).max(2.5);
        let front = Vec3::new(0., y, self.low.z);
        let rear = Vec3::new(0., y, self.high.z);
        let (eye, target) = match angle {
            // Stay inside the 9 m gap between display centerlines.
            "hitch" | "tandem" => {
                let z = if angle == "hitch" { 2.94 } else { self.high.z - 3. };
                (Vec3::new(-7., 1.12, z), Vec3::new(0., 1.45, z))
            }
            "front" => (front + Vec3::new(-0.31, 0.10, -1.) * distance, front),
            // The next display row is 24 m away. Stay in the aisle
            // between the cargo and the nose of the following trailer.
            "rear" if self.origin.y == 0. && (15.0..16.).contains(&self.high.z) => (
                rear + Vec3::new(0.1, -0.12, 2.22),
                rear - Vec3::Y * 0.50,
            ),
            "rear" => (rear + Vec3::new(0.24, 0.10, 1.) * distance, rear),
            "beam" => (
                front + Vec3::new(3.25, 2.75, 4.6),
                front + Vec3::new(-0.5, -0.48, -4.3),
            ),
            "overview" => (
                front + Vec3::new(-3.8, 1.55, -4.8),
                front + Vec3::new(0., 0.20, 1.45),
            ),
            _ => unreachable!(),
        };
        (
            self.origin + self.rotation * eye,
            self.origin + self.rotation * target,
        )
    }
}

// Use the actual ends of long combinations. The tractor's collision box
// excludes the trailer and would put the rear camera inside it.
fn bounds(meshes: impl Iterator<Item = Vec3>) -> Result<(Vec3, Vec3)> {
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = -low;
    for vertex in meshes {
        low = low.min(vertex);
        high = high.max(vertex);
    }
    if !low.is_finite() || (high - low).min_element() <= 0. {
        return Err("missing civilian mesh bounds".into());
    }
    Ok((low, high))
}

fn grounds(root: &Path) -> Result<(Scene, Vec<Subject>)> {
    let grounds = traffic_grounds::preview(root)?;
    if grounds.displays.len() != CIVILIAN.len() {
        return Err(format!(
            "incomplete Traffic Testing Grounds: {:?}",
            grounds.unavailable
        )
        .into());
    }
    let mut subjects = Vec::new();
    for display in grounds.displays {
        let origin = display.position;
        let carrier = format!("{}_KIT00_", display.definition.model_name);
        let towed = CIVILIAN
            .iter()
            .find(|d| Some(d.collection) == display.profile.towed_collection)
            .map(|d| format!("{}_KIT00_", d.model_name));
        let points = grounds
            .scene
            .meshes
            .iter()
            .filter(|m| {
                let tow = towed.as_ref().is_some_and(|n| m.name.contains(n));
                if !tow && !m.name.contains(&carrier) {
                    return false;
                }
                let offset = Vec3::from(m.vertices[0].position) - origin;
                offset.x.abs() < 3.5
                    && if tow {
                        (-1.0..21.).contains(&offset.z)
                    } else {
                        offset.z.abs() < 11.
                    }
            })
            .flat_map(|m| m.vertices.iter().map(|v| Vec3::from(v.position) - origin));
        let (low, high) = bounds(points)?;
        subjects.push(Subject {
            name: display.definition.name,
            origin,
            rotation: Quat::IDENTITY,
            low,
            high,
            speed: 0.,
        });
    }
    Ok((grounds.scene, subjects))
}

fn scenario(
    root: &Path,
    lane: (u32, u32),
    names: &[&str],
    stationary: bool,
) -> Result<(Scene, Drive)> {
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    doc.add_layer("Main");
    let cars = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            serde_json::json!({
                "vehicle": name, "start": lane.0, "goal": lane.1,
                "offset": 5. + i as f32 * 26., "stationary": stationary,
                "speed_kmh": if stationary {0.} else {32. + i as f32 * 4.}
            })
        })
        .collect::<Vec<_>>();
    doc.project
        .extra
        .insert(traffic_grounds::SCENARIO_FIELD.into(), cars.into());
    let prepared = project::prepare(
        root,
        &doc,
        &Catalog {
            entries: Vec::new(),
        },
    )?;
    if prepared.blocked() {
        return Err("scenario blocked by project validation".into());
    }
    Ok((prepared.scene, prepared.driver))
}

// TRAFCAMPER is a towable without an installed powered combination. Keep it
// parked on the roadside beside a moving pickup. No artificial drivetrain,
// collision body, fifth wheel or active brake circuit is supplied.
fn parked_camper(root: &Path, scene: &mut Scene, driver: &Drive) -> Result<Subject> {
    let source = vehicles::Source::open(root)?;
    let definition = *CIVILIAN
        .iter()
        .find(|d| d.name == "TRAFCAMPER")
        .ok_or("missing camper")?;
    let profile = vehicles::profile(&source.attributes()?, definition)?;
    let mut camper = source.model(definition, &profile)?.scene;
    let (low, high) = bounds(
        camper
            .meshes
            .iter()
            .filter(|m| !m.name.ends_with("::CIVILIAN_OPTICS"))
            .flat_map(|mesh| mesh.vertices.iter().map(|v| Vec3::from(v.position))),
    )?;
    let car = driver.traffic_decisions().next().ok_or("missing pickup")?;
    let (point, y) = [3.7, -3.7, 2.7, -2.7]
        .into_iter()
        .find_map(|offset| {
            let point = car.position + car.forward * 18. + car.forward.cross(Vec3::Y) * offset;
            driver
                .world
                .ground_height(point, 3., 5.)
                .map(|y| (point, y))
        })
        .ok_or("missing camper shoulder")?;
    let n = driver
        .world
        .ground_contact(point, 3., 5.)
        .ok_or("missing road normal")?
        .normal;
    let normal = Vec3::from(n).normalize();
    let rotation = Quat::from_rotation_arc(Vec3::Y, normal * normal.y.signum())
        * Quat::from_rotation_y(car.state.yaw);
    let origin = Vec3::new(point.x, y, point.z);
    for mesh in &mut camper.meshes {
        for vertex in &mut mesh.vertices {
            vertex.position = (origin + rotation * Vec3::from(vertex.position)).to_array();
            vertex.normal = (rotation * Vec3::from(vertex.normal)).to_array();
        }
    }
    scene.meshes.extend(camper.meshes);
    Ok(Subject {
        name: definition.name,
        origin,
        rotation,
        low,
        high,
        speed: 0.,
    })
}

// Preserve only the pre-upload local extents. Exclude added lenses from
// camera framing to keep the comparison invariant under optical changes.
struct Part {
    name: String,
    ends: [Vec3; 2],
}

fn live_subjects(meshes: &[Part], drive: &Drive, names: &[&'static str]) -> Result<Vec<Subject>> {
    let frame = drive.frame();
    drive
        .traffic_decisions()
        .enumerate()
        .map(|(i, car)| {
            let rotation = Quat::from_euler(
                glam::EulerRot::YXZ,
                car.state.yaw,
                car.state.pitch,
                car.state.roll,
            );
            let mut parts = frame.mesh_transforms.iter().filter(|part| {
                if meshes[part.mesh_index].name.ends_with("::CIVILIAN_OPTICS") {
                    return false;
                }
                let origin = Mat4::from_cols_array_2d(&part.matrix).w_axis.truncate();
                let delta = rotation.inverse() * (car.position - origin);
                delta.x.abs() < 0.01 && delta.z.abs() < 0.01 && (0.01..4.).contains(&delta.y)
            });
            let first = parts.next().ok_or("civilian has no body transforms")?;
            let origin = Mat4::from_cols_array_2d(&first.matrix).w_axis.truncate();
            let (low, high) = bounds(
                std::iter::once(first)
                    .chain(parts)
                    .flat_map(|t| meshes[t.mesh_index].ends),
            )?;
            let name = if let Some(&name) = names.get(i) {
                name
            } else {
                let raw = &meshes[first.mesh_index].name;
                let key = raw
                    .strip_prefix(nfsmw_render::TRAFFIC_SLOT_PREFIX)
                    .and_then(|n| n.split('/').next())
                    .ok_or("unknown traffic slot")?;
                let key = u32::from_str_radix(key, 16)?;
                CIVILIAN
                    .iter()
                    .find(|d| d.collection == key)
                    .ok_or("unknown traffic model")?
                    .name
            };
            Ok(Subject {
                name,
                origin,
                rotation,
                low,
                high,
                speed: car.state.speed * 3.6,
            })
        })
        .collect()
}

struct Inspection {
    drive: Option<Drive>,
    view: Option<(Vec3, Vec3)>,
    warmup: usize,
}

impl Driver for Inspection {
    fn reset(&mut self) {
        if let Some(d) = &mut self.drive {
            d.reset();
        }
    }
    fn step(&mut self, input: DrivingInput, dt: f32) {
        if let Some(d) = &mut self.drive {
            d.step(input, dt);
        }
    }
    fn presentation_started(&mut self) {
        if let Some(d) = &mut self.drive {
            d.presentation_started();
        }
    }
    fn sectors_ready(&mut self, ids: &[u32]) {
        if let Some(d) = &mut self.drive {
            d.sectors_ready(ids);
        }
    }
    fn residency_scene_updates(&self) -> Vec<SceneUpdate> {
        self.drive
            .as_ref()
            .map_or_else(Vec::new, Drive::residency_scene_updates)
    }
    fn take_scene_updates(&mut self) -> Vec<SceneUpdate> {
        let Some(d) = &mut self.drive else {
            return Vec::new();
        };
        if self.warmup > 0 && d.streaming_ready() {
            for _ in 0..8 {
                d.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
            }
            d.update_visuals(8. * nfsmw_vehicle::FIXED_DT);
            self.warmup -= 1;
        }
        if let Some((eye, target)) = self.view {
            d.set_inspection_camera(eye, target);
        }
        d.take_scene_updates()
    }
    fn frame(&self) -> DrivingFrame {
        let mut frame = self.drive.as_ref().map_or_else(
            || DrivingFrame {
                mesh_transforms: Vec::new(),
                brakes: Vec::new(),
                civilian_lights: Vec::new(),
                camera_eye: [0.; 3],
                camera_target: [0.; 3],
                camera_up: Vec3::Y.to_array(),
                camera_vertical_fov_degrees: 45.,
                camera_native_fov_turns: None,
                camera_recording_fov: false,
                camera_motion: None,
                speed_kmh: 0.,
            },
            Drive::frame,
        );
        if let Some((eye, target)) = self.view {
            frame.camera_eye = eye.to_array();
            frame.camera_target = target.to_array();
            frame.camera_vertical_fov_degrees = 42.;
            frame.camera_up = Vec3::Y.to_array();
            frame.camera_native_fov_turns = None;
            frame.camera_recording_fov = false;
        }
        frame
    }
    fn telemetry(&self) -> String {
        self.drive.as_ref().map_or_else(
            || "Traffic Testing Grounds display".into(),
            Drive::telemetry,
        )
    }
    fn status(&self) -> &'static str {
        self.drive.as_ref().map_or("", Drive::status)
    }
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let out = PathBuf::from(args.next().ok_or("provide output directory")?);
    let job = args.next().unwrap_or_else(|| "all".into());
    let root = PathBuf::from(env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    // Winit owns one event loop per process. Reuse the renderer within
    // each location, then release its stream, assets and device together.
    if job == "all" {
        let jobs = [
            "grounds",
            "effects",
            "ambient",
            "camper",
            "day",
            "tunnel",
            "bench-city",
            "bench-tunnel",
            "bench-fleet",
        ];
        for name in jobs
            .map(String::from)
            .into_iter()
            .chain((0..SITES.len()).map(|i| format!("road-{i:02}")))
        {
            eprintln!("Capturing {name}");
            if !Command::new(env::current_exe()?)
                .arg(&out)
                .arg(&name)
                .status()?
                .success()
            {
                return Err(format!("{name} failed").into());
            }
        }
        return Ok(());
    }
    let dir = out.join(&job);
    fs::create_dir_all(&dir)?;
    env::remove_var("ROCKPORT_CAPTURE_VIEW");
    env::remove_var("ROCKPORT_GRAPHICS_BENCH");
    if job.starts_with("bench-") {
        // The renderer requests TIMESTAMP_QUERY only at device creation.
        env::set_var("ROCKPORT_GRAPHICS_BENCH", "1");
    }
    env::set_var(
        "ROCKPORT_CAPTURE_HOUR",
        if matches!(job.as_str(), "day" | "tunnel" | "grounds-hitches") {
            "13"
        } else {
            "22"
        },
    );
    let mut names = Vec::new();
    let mut parked = Vec::new();
    let (scene, drive) = match job.as_str() {
        "grounds" | "grounds-rigs" | "grounds-hitches" | "bench-fleet" => {
            let (s, mut c) = grounds(&root)?;
            if job == "grounds-rigs" {
                c.retain(|v| v.high.z > 10. || v.name == "TRAILERB");
            } else if job == "grounds-hitches" {
                c.retain(|v| v.high.z > 10. && v.name.starts_with("SEMI"));
            } else if job == "bench-fleet" {
                c.retain(|v| v.name == "TRAFTAXI");
            }
            parked = c;
            (s, None)
        }
        "ambient" => {
            let (mut s, mut d, _) = drive::load(&root)?;
            d.enable_rockport(&root, &mut s)?;
            d.configure_traffic(&root, &mut s, Default::default())?;
            (s, Some(d))
        }
        "camper" => {
            let (mut s, d) = scenario(&root, (6546, 6546), &["TRAFPICKUPA"], false)?;
            parked.push(parked_camper(&root, &mut s, &d)?);
            (s, Some(d))
        }
        _ => {
            let lane = if let Some(n) = job.strip_prefix("road-") {
                let n = n.parse::<usize>()?;
                names = CIVILIAN
                    .iter()
                    .filter(|d| d.role == Role::Powered)
                    .skip(n)
                    .step_by(SITES.len())
                    .map(|d| d.name)
                    .collect();
                *SITES.get(n).ok_or("unknown route")?
            } else {
                names.push("TRAFTAXI");
                match job.as_str() {
                    "day" | "effects" | "bench-city" => (3872, 3008),
                    "tunnel" | "bench-tunnel" => (10068, 10070),
                    _ => return Err("unknown capture job".into()),
                }
            };
            let (s, d) = scenario(&root, lane, &names, job == "effects")?;
            (s, Some(d))
        }
    };
    let mut labels = Vec::new();
    if drive.is_some() {
        labels.push("arrival".to_owned());
    }
    let angles = if job == "effects" {
        vec![
            "rear",
            "brake",
            "reverse",
            "left",
            "right",
            "right-dark",
            "off",
        ]
    } else if job == "grounds-hitches" {
        vec!["hitch", "tandem"]
    } else if job.starts_with("bench-") {
        vec!["beam"]
    } else if job == "ambient" {
        vec!["front", "rear"]
    } else if job == "camper" {
        vec!["overview", "front", "rear"]
    } else {
        vec!["front", "rear", "beam"]
    };
    let count = names.len().max(parked.len()).max(1);
    for i in 0..count {
        let name = parked
            .get(i)
            .map(|s| s.name)
            .or_else(|| names.get(i).copied())
            .unwrap_or("ambient");
        labels.extend(angles.iter().map(|view| format!("{name}-{view}")));
    }
    let options = Options {
        width: 1280,
        height: 720,
        capture_dir: Some(dir.clone()),
        camera_limits: Some(CameraLimits {
            near: 0.05,
            far: 1500.,
            min_distance: 0.1,
            max_distance: 2000.,
        }),
        ..Default::default()
    };
    let rig = Inspection {
        drive,
        view: None,
        warmup: if job == "ambient" { 160 } else { 0 },
    };
    let mut subjects = parked;
    let parts: Vec<_> = scene
        .meshes
        .iter()
        .map(|m| {
            let ends = m.vertices.iter().map(|v| Vec3::from(v.position)).fold(
                [Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)],
                |[a, b], p| [a.min(p), b.max(p)],
            );
            Part {
                name: m.name.clone(),
                ends,
            }
        })
        .collect();
    nfsmw_render::capture_streaming_driver(
        scene,
        options,
        rig,
        labels.clone(),
        |rig, index| {
            let mut shot = index;
            if let Some(d) = &mut rig.drive {
                if index == 0 {
                    // Stream and acknowledge the initial world before timing.
                    env::remove_var("ROCKPORT_GRAPHICS_BENCH");
                    return Ok(());
                }
                shot -= 1;
                if index == 1 || angles[shot % angles.len()] == "right-dark" {
                    let ticks = if job == "effects" {
                        if index == 1 {
                            0
                        } else {
                            60
                        }
                    } else {
                        72
                    };
                    for _ in 0..ticks {
                        d.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
                    }
                    if ticks > 0 {
                        d.update_visuals(ticks as f32 * nfsmw_vehicle::FIXED_DT);
                    }
                    if job != "camper" {
                        subjects = live_subjects(&parts, d, &names)?;
                    }
                    if job == "ambient" {
                        subjects.sort_by(|a, b| {
                            a.origin
                                .distance_squared(d.vehicle.state.position)
                                .total_cmp(&b.origin.distance_squared(d.vehicle.state.position))
                        });
                    }
                }
            }
            let s = *subjects
                .get(shot / angles.len())
                .ok_or("no civilian NPC visible")?;
            let angle = angles[shot % angles.len()];
            let view = if job == "effects" {
                let d = rig.drive.as_mut().unwrap();
                let effect = match angle {
                    "brake" => EffectPreview::Brake,
                    "reverse" => EffectPreview::Reverse,
                    "left" => EffectPreview::SignalLeft,
                    "right" => EffectPreview::SignalRight,
                    _ => EffectPreview::Driving,
                };
                d.set_traffic_effects(false, angle != "off", effect);
                "rear"
            } else {
                angle
            };
            let (eye, target) = if job == "bench-fleet" {
                (Vec3::new(32., 3.1, 568.), Vec3::new(42., 0.82, 609.))
            } else {
                s.frame(view)
            };
            rig.view = Some((eye, target));
            if job.starts_with("bench-") {
                env::set_var("ROCKPORT_GRAPHICS_BENCH", "1");
                env::set_var(
                    "ROCKPORT_CAPTURE_VIEW",
                    format!(
                        "{} {} {} {} {} {}",
                        eye.x, eye.y, eye.z, target.x, target.y, target.z
                    ),
                );
            }
            let info = serde_json::json!({"model":s.name,"kmh":s.speed,"origin":s.origin.to_array(),
            "low":s.low.to_array(),"high":s.high.to_array(),"eye":eye.to_array(),"target":target.to_array()});
            fs::write(
                dir.join(format!("{}-pose.json", labels[index])),
                info.to_string(),
            )?;
            Ok(())
        },
        |rig| rig.warmup == 0 && rig.drive.as_ref().is_none_or(Drive::streaming_ready),
    )
}
