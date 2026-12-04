use glam::{Mat4, Quat, Vec3};
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, MeshTransform, Scene};
use nfsmw_vehicle::{CollisionWorld, Input, Triangle, Vehicle};
use std::{error::Error, path::Path};

// User-requested visual width calibration; not an original asset dimension.
const WIDTH_SCALE: f32 = 1.08;

pub struct CarPart {
    index: usize,
    wheel: Option<(Vec3, bool, bool)>,
}
pub struct Drive {
    initial_sector: u32,
    pub vehicle: Vehicle,
    pub world: CollisionWorld,
    pub props: crate::props::PropRuntime,
    custom_collision: Option<std::sync::Arc<CollisionWorld>>,
    parts: Vec<CarPart>,
    camera_eye: Vec3,
    camera_target: Vec3,
    camera_obstacles: bool,
    native_camera: crate::native_chase::NativeChase,
    camera_vehicle_state: crate::native_chase::VehicleCameraState,
    camera_up: Vec3,
    camera_fov_turn_units: u16,
    presentation_camera: bool,
    camera_pending_time: f32,
    camera_stretch_speed: f32,
    camera_recording_fov: bool,
    lift: f32,
    pub elapsed: f32,
    pub collision_steps: usize,
    pub boundary_steps: usize,
    last_input: DrivingInput,
    pub(crate) last_shift_accepted: Option<bool>,
    streaming: Option<crate::streaming::Streaming>,
    hud: nfsmw_render::hud::HudAssets,
    audio: Option<crate::audio::Audio>,
    audio_paused: bool,
    audio_reset_serial: u32,
    audio_throttle: f32,
}
/// Prepared state can cross a worker boundary before the native audio device exists.
pub struct PreparedDrive {
    initial_sector: u32,
    pub vehicle: Vehicle,
    pub world: CollisionWorld,
    pub props: crate::props::PropRuntime,
    custom_collision: Option<std::sync::Arc<CollisionWorld>>,
    parts: Vec<CarPart>,
    camera_eye: Vec3,
    camera_target: Vec3,
    camera_obstacles: bool,
    native_camera: crate::native_chase::NativeChase,
    camera_vehicle_state: crate::native_chase::VehicleCameraState,
    camera_up: Vec3,
    camera_fov_turn_units: u16,
    presentation_camera: bool,
    camera_pending_time: f32,
    camera_stretch_speed: f32,
    camera_recording_fov: bool,
    lift: f32,
    pub elapsed: f32,
    pub collision_steps: usize,
    pub boundary_steps: usize,
    last_input: DrivingInput,
    pub(crate) last_shift_accepted: Option<bool>,
    streaming: Option<crate::streaming::Streaming>,
    hud: nfsmw_render::hud::HudAssets,
    audio_paused: bool,
    audio_reset_serial: u32,
    audio_throttle: f32,
}
impl Drive {
    /// Session-owned immutable authored colliders, retained across world streaming.
    pub fn set_custom_colliders(
        &mut self,
        geometry: Vec<nfsmw_vehicle::static_collision::CollisionTriangle>,
    ) -> Result<(), String> {
        if self.custom_collision.is_some() {
            return Err("custom colliders already installed in this session".into());
        }
        if geometry.is_empty() {
            return Ok(());
        }
        let mut custom = CollisionWorld::unloaded();
        custom.set_static_geometry(geometry)?;
        self.custom_collision = Some(std::sync::Arc::new(custom));
        let original = std::mem::replace(&mut self.world, CollisionWorld::unloaded());
        self.replace_collision_world(original);
        Ok(())
    }
    fn replace_collision_world(&mut self, original: CollisionWorld) {
        self.world = if let Some(custom) = &self.custom_collision {
            CollisionWorld::from_sectors(vec![
                std::sync::Arc::new(original),
                std::sync::Arc::clone(custom),
            ])
            .expect("two collision resources")
        } else {
            original
        };
    }
    pub fn into_prepared(self) -> Result<PreparedDrive, String> {
        if self.audio.is_some() {
            return Err("cannot transfer a drive with an active audio device".into());
        }
        let Self {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            camera_eye,
            camera_target,
            camera_obstacles,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
            audio: _,
        } = self;
        Ok(PreparedDrive {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            camera_eye,
            camera_target,
            camera_obstacles,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
        })
    }
}
impl PreparedDrive {
    pub fn activate(self) -> Drive {
        let Self {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            camera_eye,
            camera_target,
            camera_obstacles,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
        } = self;
        Drive {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            camera_eye,
            camera_target,
            camera_obstacles,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
            audio: None,
        }
    }
}

pub fn load(root: &Path) -> Result<(Scene, Drive, String), Box<dyn Error>> {
    load_at(root, None)
}
pub fn load_at(
    root: &Path,
    spawn: Option<(Vec3, f32)>,
) -> Result<(Scene, Drive, String), Box<dyn Error>> {
    let loaded = load_world(root, spawn, rockport_document::SceneKind::Rockport, &[])?;
    Ok((loaded.scene, loaded.driver, loaded.report))
}

pub(crate) struct LoadedWorld {
    pub scene: Scene,
    pub driver: Drive,
    pub report: String,
    pub rockport_loader: Option<rockport_assets::sector::SectorLoader>,
}

pub(crate) fn load_world(
    root: &Path,
    spawn: Option<(Vec3, f32)>,
    kind: rockport_document::SceneKind,
    authored: &[(uuid::Uuid, rockport_assets::props::OriginalProp)],
) -> Result<LoadedWorld, Box<dyn Error>> {
    let testing = kind != rockport_document::SceneKind::Rockport;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let mut rockport_loader = (!testing)
        .then(|| rockport_assets::sector::SectorLoader::new(root))
        .transpose()?;
    let (mut scene, sector_report, initial_sector, world, camera_obstacles) = if testing {
        let (scene, triangles) = crate::testing_grounds::terrain();
        let mut world = CollisionWorld::new(triangles.clone())?;
        // The authored surface supports both suspension queries and rigid
        // props/fragments. Wheel support alone does not populate body faces.
        world.set_static_geometry(
            triangles
                .into_iter()
                .enumerate()
                .map(
                    |(id, triangle)| nfsmw_vehicle::static_collision::CollisionTriangle {
                        owner: None,
                        triangle,
                        sector: 0,
                        resource: 0,
                        triangle_id: id as u32,
                        material: 0,
                    },
                )
                .collect(),
        )?;
        (
            scene,
            "Engine-authored testing surface".into(),
            0,
            world,
            false,
        )
    } else {
        let loader = rockport_loader.as_mut().expect("Rockport asset loader");
        let initial_sector = if let Some((position, _)) = spawn {
            if !position.is_finite() {
                return Err("spawn position must be finite".into());
            }
            loader
                .streaming_inventory()?
                .iter()
                .min_by(|a, b| {
                    let distance = |s: &rockport_assets::sector::SectorInfo| {
                        let min = Vec3::from(s.bounds_min);
                        let max = Vec3::from(s.bounds_max);
                        position.distance_squared(position.clamp(min, max))
                    };
                    distance(a).total_cmp(&distance(b))
                })
                .ok_or("empty scenery inventory")?
                .id
        } else {
            141
        };
        let ((scene, sector_report, _), collision) = loader.load_with_collision(initial_sector)?;
        let bounds = loader
            .inventory()?
            .into_iter()
            .find(|s| s.id == initial_sector)
            .ok_or("initial sector bounds absent")?;
        let mut triangles = Vec::new();
        let mut support = Vec::new();
        for m in &scene.meshes {
            // Leaf billboards and decorative signs are not solid obstacles. This
            // collision selection uses render geometry, not recovered native collision.
            if m.name.contains(":XT_") || m.name.contains(":XS_") {
                continue;
            }
            for tri in m.indices.chunks_exact(3) {
                let p = |i: u32| Vec3::from_array(m.vertices[i as usize].position);
                let triangle = Triangle::new(p(tri[0]), p(tri[1]), p(tri[2]));
                triangles.push(triangle);
                if m.name.contains(":TRN_") {
                    support.push(triangle);
                }
            }
        }
        let camera_obstacles = !triangles.is_empty();
        let world =
            crate::ground_world::build(collision, &bounds, &attributes, support, triangles)?;
        (
            scene,
            sector_report,
            initial_sector,
            world,
            camera_obstacles,
        )
    };
    let (mut car, car_report) = rockport_assets::bmw::load_with_car(root, "BMWM3GTRE46")?;
    let wheels = rockport_assets::attributes::wheels(&attributes, "BMWM3GTRE46")?;
    let axle_midpoint = (wheels.vectors[0][0] + wheels.vectors[2][0]) * 0.5;
    let lift = wheels.vectors[0][3] - wheels.vectors[0][2];
    let centers = wheels
        .vectors
        .map(|v| Vec3::new(-v[1] * WIDTH_SCALE, v[2], -v[0] + axle_midpoint));
    let mut parts = Vec::new();
    for m in &mut car.meshes {
        for v in &mut m.vertices {
            // M1 +X-forward -> driving -Z-forward, centered between axles.
            let [x, y, z] = v.position;
            v.position = [z * WIDTH_SCALE, y, -x + axle_midpoint];
            let [x, y, z] = v.normal;
            v.normal = Vec3::new(z / WIDTH_SCALE, y, -x)
                .normalize_or_zero()
                .to_array();
        }
        let solid = m.name.split("::").next().unwrap_or("");
        let instance: usize = m
            .name
            .rsplit("::")
            .next()
            .ok_or("missing car instance")?
            .parse()?;
        let wheel = if solid.ends_with("_FRONT_TIRE_A") {
            Some((centers[instance], instance < 2, true))
        } else if solid.ends_with("_FRONT_BRAKE_A") {
            Some((centers[instance], true, m.name.contains("ROTOR")))
        } else if solid.ends_with("_REAR_BRAKE_A") {
            Some((centers[instance + 2], false, m.name.contains("ROTOR")))
        } else {
            None
        };
        parts.push(CarPart {
            index: scene.meshes.len() + parts.len(),
            wheel,
        });
    }
    scene.meshes.extend(car.meshes);
    let config = nfsmw_vehicle::Config {
        wheel_offsets: [centers[0], centers[1], centers[3], centers[2]]
            .map(|v| Vec3::new(v.x, 0., v.z)),
        wheel_radius: wheels.vectors[0][3],
    };
    let mut vehicle = Vehicle::spawn_with_config(
        &world,
        spawn.map_or(Vec3::new(373.0, 168.0, -2468.0), |s| s.0),
        spawn.map_or(0.54, |s| s.1),
        config,
    )?;
    let (powertrain, mut powertrain_report) = crate::powertrain::read(&attributes)?;
    vehicle.configure_powertrain(powertrain)?;
    let dynamics = crate::powertrain::read_dynamics(&attributes)?;
    let hud_engine_domain = dynamics.domain_upper_rpm;
    vehicle.configure_powertrain_dynamics(dynamics)?;
    let (wheelbase, track) = crate::powertrain::read_steering_dimensions(&attributes)?;
    vehicle.configure_steering_dimensions(wheelbase, track)?;
    // Derived racer IVehicle8aa828+30 ->6880c0 returns owner144, initialized0
    // at6891fe. Damage/performance/controller interfaces are absent in this host.
    let (native_profile, native_report) = crate::native_handling::read(root, &attributes, 0)?;
    // Camera4725d0 queries Transmission+1c ->692580 ->66c610, the same
    // original reference speed already recovered for the tire-mix input.
    let camera_stretch_speed = native_profile.engine_speed_divisor;
    vehicle.configure_native_handling(native_profile.into_config())?;
    powertrain_report.push_str(&native_report);
    let (camera_profiles, camera_report) = crate::camera_profile::read(&attributes)?;
    let camera_keys =
        crate::camera_profile::read_response_keys(&std::fs::read(root.join("speed.exe"))?, 2)?;
    powertrain_report.push_str(&camera_report);
    powertrain_report.push_str(&format!("Native force adapter ACTIVE: per-wheel suspension, tire slip/grip/braking, differential, force/torque accumulation, body integration and aero. Independent front-wheel directions use native split with chassis wheelbase {wheelbase}, track {track}. Native crank/clutch coupling and induction spool are active. Native central player steering is active; ordinary original automatic decisions, shift timers and clutch transitions are active. Original pedal/direction/idle-brake arithmetic is active with declared host signed-speed input; original speed cache/device override, spatial collision selection remains provisional; original collision strips and surface collections are active; original driving parity is unmeasured.\n"));
    let mut props = crate::props::PropRuntime::default();
    if !testing
        || authored.iter().any(|(_, source)| {
            source.destruction.is_some()
                || source.kind == rockport_assets::props::PropKind::BreakableGlass
        })
    {
        let destruction = if let Some(loader) = &rockport_loader {
            loader.prop_catalog().destruction.clone()
        } else {
            let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
            std::sync::Arc::new(
                rockport_assets::destruction::StorefrontResources::from_sources(
                    &track,
                    &attributes,
                )?,
            )
        };
        props.preload_destruction(root, destruction)?;
    }
    if testing {
        // Authored tests do not stream sectors. Prepare the same original
        // programs and visuals, once for each resource actually in the scene.
        let resources: std::collections::BTreeMap<_, _> = authored
            .iter()
            .filter_map(|(_, source)| source.barrel.as_ref())
            .map(|r| ((r.solid_key, r.collision_key), std::sync::Arc::clone(r)))
            .collect();
        props.preload_barrels(root, resources.into_values())?;
    } else if let Some(loader) = &mut rockport_loader {
        props.preload_barrels(root, loader.prop_catalog().barrel_resources().cloned())?;
        props.sync(loader.load_prop_registrations(initial_sector)?, 0.);
    }
    let mut drive = Drive {
        initial_sector,
        vehicle,
        world,
        custom_collision: None,
        props,
        parts,
        camera_eye: Vec3::ZERO,
        camera_target: Vec3::ZERO,
        camera_obstacles,
        native_camera: crate::native_chase::NativeChase::new(camera_profiles.close, camera_keys),
        camera_vehicle_state: crate::native_chase::VehicleCameraState::default(),
        camera_up: Vec3::Y,
        camera_fov_turn_units: 0,
        presentation_camera: false,
        camera_pending_time: 0.,
        camera_stretch_speed,
        camera_recording_fov: false,
        lift,
        elapsed: 0.,
        collision_steps: 0,
        boundary_steps: 0,
        last_input: DrivingInput::default(),
        last_shift_accepted: None,
        streaming: None,
        hud: crate::hud_assets::load(root, hud_engine_domain)?,
        audio: None,
        audio_paused: false,
        audio_reset_serial: 0,
        audio_throttle: 0.,
    };
    drive.update_camera(1.0);
    if testing {
        let report = format!(
            "BMW M3 GTR / {}\nEngine-authored ground, {} support triangles.\n{car_report}\n{powertrain_report}",
            kind.title(),
            drive.world.triangle_count()
        );
        return Ok(LoadedWorld {
            scene,
            driver: drive,
            report,
            rockport_loader,
        });
    }
    let report = format!("M3 BMW M3 GTR / Rockport 141\nOriginal assets; independent Rust runtime.\nCollision triangles: {}. Car render parts: {}. Body ground lift: {lift:.4}.\nWheelbase {:.4}, track {:.4}, radius {:.4} from original BMW attribute data.\nDriving dynamics, collision selection and chase camera are provisional reconstruction rules; original behavioral equivalence is not established.\nOriginal CARP collision strips supply wheel support and surface keys. M6.2 decodes original wall rectangles and uses a provisional swept oriented chassis and impulse response. Camera obstruction still uses visual meshes; native impact parity remains unmeasured. All scene data is local/read-only.\n\n{sector_report}\n{car_report}", drive.world.triangle_count(),drive.parts.len(),wheels.vectors[0][0]-wheels.vectors[2][0],(wheels.vectors[0][1]-wheels.vectors[1][1]).abs(),wheels.vectors[0][3]);
    Ok(LoadedWorld {
        scene,
        driver: drive,
        report: format!("{report}\nDriving visual width scale: {WIDTH_SCALE}; height and length unchanged. Wheel support track uses the same lateral scale.\n{powertrain_report}"),
        rockport_loader,
    })
}

impl Drive {
    pub(crate) fn audio_snapshot(&self) -> crate::audio_state::State {
        crate::audio_state::State::read(
            &self.vehicle,
            self.audio_throttle,
            self.audio_paused,
            self.audio_reset_serial,
        )
    }
    fn publish_audio(&mut self) {
        if self.audio.is_none() {
            return;
        }
        let state = self.audio_snapshot();
        if let Some(audio) = &mut self.audio {
            let forward = (self.camera_target - self.camera_eye).normalize_or_zero();
            audio.update_environment(
                crate::audio_environment::Listener {
                    position: self.camera_eye,
                    car_position: self.vehicle.state.position,
                    forward: Vec3::new(forward.x, 0., forward.z).normalize_or_zero(),
                },
                &self.props.bodies,
            );
            audio.publish(state);
        }
    }
    pub fn enable_audio(&mut self, root: &Path) -> Result<(), String> {
        self.enable_audio_with_master(root, crate::MasterGain::new(1.))
    }
    pub fn enable_audio_with_master(
        &mut self,
        root: &Path,
        master: crate::MasterGain,
    ) -> Result<(), String> {
        if !self.vehicle.native_forces_active() {
            return Err("vehicle audio requires the native BMW diagnostics".into());
        }
        self.audio = Some(crate::audio::Audio::start_with_master(
            root,
            self.audio_snapshot(),
            master,
        )?);
        self.publish_audio();
        Ok(())
    }
    /// Isolated capture fixture; never used by the playable Rosewood path.
    pub fn diagnostic_flat_scene(&mut self, scene: &mut Scene) -> Result<(), String> {
        let start = self.parts.first().ok_or("car has no parts")?.index;
        scene.meshes = scene.meshes.split_off(start);
        for part in &mut self.parts {
            part.index -= start;
        }
        let origin = self.vehicle.state.position;
        let p = |x, z| origin + Vec3::new(x, 0., z);
        let corners = [
            p(-500., 500.),
            p(500., 500.),
            p(500., -500.),
            p(-500., -500.),
        ];
        self.world = CollisionWorld::new(vec![
            Triangle::new(corners[0], corners[1], corners[2]),
            Triangle::new(corners[0], corners[2], corners[3]),
        ])?;
        scene.meshes.push(nfsmw_render::Mesh {
            name: "diagnostic flat checker; not Rockport geometry".into(),
            vertices: corners
                .into_iter()
                .zip([[0., 0.], [100., 0.], [100., 100.], [0., 100.]])
                .map(|(position, uv)| nfsmw_render::Vertex {
                    position: position.to_array(),
                    normal: [0., 1., 0.],
                    uv,
                    color: [1.; 4],
                })
                .collect(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: nfsmw_render::Texture {
                width: 2,
                height: 2,
                rgba: vec![
                    90, 90, 90, 255, 115, 115, 115, 255, 115, 115, 115, 255, 90, 90, 90, 255,
                ]
                .into(),
            },
            tint: [1.; 4],
            transparent: false,
        });
        Ok(())
    }
    /// Synthetic contact-contract fixtures only; preserves the installed BMW and camera.
    pub(crate) fn diagnostic_ground_scene(
        &mut self,
        scene: &mut Scene,
        triangles: &[Triangle],
    ) -> Result<(), String> {
        let start = self.parts.first().ok_or("car has no parts")?.index;
        scene.meshes = scene.meshes.split_off(start);
        for part in &mut self.parts {
            part.index -= start;
        }
        let mut vertices = Vec::new();
        for t in triangles {
            let normal = (t.b - t.a).cross(t.c - t.a).normalize_or_zero().to_array();
            for p in [t.a, t.b, t.c] {
                vertices.push(nfsmw_render::Vertex {
                    position: p.to_array(),
                    normal,
                    uv: [p.x / 2., p.z / 2.],
                    color: [1.; 4],
                });
            }
        }
        scene.meshes.push(nfsmw_render::Mesh {
            name: "SYNTHETIC ground contract fixture; not Rockport".into(),
            indices: (0..vertices.len() as u32).collect(),
            vertices,
            texture: nfsmw_render::Texture {
                width: 2,
                height: 2,
                rgba: vec![
                    90, 90, 90, 255, 150, 150, 150, 255, 150, 150, 150, 255, 90, 90, 90, 255,
                ]
                .into(),
            },
            tint: [1.; 4],
            transparent: false,
        });
        Ok(())
    }
    pub fn streaming_ready(&self) -> bool {
        self.streaming.as_ref().is_some_and(|s| s.ready())
    }
    pub fn sector_resident(&self, id: u32) -> bool {
        self.streaming
            .as_ref()
            .is_some_and(|s| s.resident.contains_key(&id))
    }
    pub fn enable_rockport(&mut self, root: &Path, scene: &mut Scene) -> Result<(), String> {
        let loader =
            rockport_assets::sector::SectorLoader::new(root).map_err(|error| error.to_string())?;
        self.enable_rockport_with_loader(root, scene, loader)
    }

    pub(crate) fn enable_rockport_with_loader(
        &mut self,
        root: &Path,
        scene: &mut Scene,
        loader: rockport_assets::sector::SectorLoader,
    ) -> Result<(), String> {
        let start = self.parts.first().ok_or("car has no parts")?.index;
        let car = scene.meshes.split_off(start);
        let initial = Scene {
            meshes: std::mem::replace(&mut scene.meshes, car),
        };
        for part in &mut self.parts {
            part.index -= start;
        }
        self.streaming = Some(crate::streaming::Streaming::from_loaded_sector(
            root,
            loader,
            initial,
            self.initial_sector,
        )?);
        Ok(())
    }
    /// Headless regression consumes CPU-prepared sectors without GPU resources.
    pub fn headless_stream_poll(&mut self) {
        let updates = self.take_scene_updates();
        let ids: Vec<_> = updates
            .iter()
            .filter_map(|u| match u {
                nfsmw_render::SceneUpdate::Load { id, .. }
                | nfsmw_render::SceneUpdate::PreparedLoad { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        self.sectors_ready(&ids);
    }
    fn stream_tick(&mut self) {
        let _profile = nfsmw_render::profile::span("drive.stream_tick");
        let Some(stream) = &mut self.streaming else {
            return;
        };
        if stream.tick_with_view(
            self.vehicle.state.position,
            nfsmw_vehicle::forward(self.vehicle.state.yaw) * self.vehicle.state.speed,
            self.camera_eye,
        ) {
            let _rebuild_profile = nfsmw_render::profile::span("drive.collision_rebuild");
            match stream.collision_world() {
                Ok(world) => self.replace_collision_world(world),
                Err(error) => stream.error = Some(error),
            }
        }
    }
    /// Camera-only diagnostics may move the observed pose without stepping physics.
    pub(crate) fn diagnostic_camera_update(&mut self, dt: f32) {
        self.update_camera(dt);
    }

    /// Synthetic grade fixtures render their own plane; no native road claim.
    pub(crate) fn diagnostic_disable_camera_obstacles(&mut self) {
        self.camera_obstacles = false;
    }

    pub fn set_recording_projection(&mut self, enabled: bool) {
        self.camera_recording_fov = enabled;
    }

    pub(crate) fn select_chase_camera(
        &mut self,
        root: &Path,
        close: bool,
    ) -> Result<(), Box<dyn Error>> {
        let (profiles, _) =
            crate::camera_profile::read(&std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?)?;
        let profile = if close { profiles.close } else { profiles.far };
        let keys = crate::camera_profile::read_response_keys(
            &std::fs::read(root.join("speed.exe"))?,
            profile.index,
        )?;
        self.native_camera = crate::native_chase::NativeChase::new(profile, keys);
        self.update_camera(1.);
        Ok(())
    }

    fn update_camera(&mut self, dt: f32) {
        let _profile = nfsmw_render::profile::span("drive.camera");
        let s = &self.vehicle.state;
        let forward = (Quat::from_rotation_y(s.yaw) * Quat::from_rotation_x(s.pitch)) * -Vec3::Z;
        let reset = dt >= 1.;
        let dt = if reset { 0. } else { dt };
        let response_world = self
            .camera_vehicle_state
            .update(s.position, s.velocity, forward, dt, reset);
        let output = self.native_camera.update(crate::native_chase::ChaseInput {
            anchor: s.position,
            velocity: s.velocity,
            forward,
            response_world,
            speed: s.velocity.length(),
            stretch_speed: self.camera_stretch_speed,
            distance_scale: 1.,
            dt,
            reset,
        });
        let output = crate::camera_framing::apply(output, self.native_camera.profile_index());
        self.camera_eye = output.eye;
        self.camera_target = output.target;
        self.camera_up = output.up;
        self.camera_fov_turn_units = output.fov_turn_units;
        // Shorten the chase boom against actual mesh triangles, including roofs.
        let start = s.position + Vec3::Y * 1.1;
        let delta = self.camera_eye - start;
        let length = delta.length();
        if length > 0.1 {
            let direction = delta / length;
            let nearest = if !self.camera_obstacles {
                length
            } else {
                self.world
                    .segment_hit(start, self.camera_eye, 0.25)
                    .unwrap_or(length)
            };
            if nearest < length {
                self.camera_eye = start + direction * (nearest - 0.2).max(0.2);
            }
        }
    }
}
impl Driver for Drive {
    fn presentation_paused(&mut self, paused: bool) {
        self.audio_paused = paused;
        self.publish_audio();
    }
    fn presentation_started(&mut self) {
        self.presentation_camera = true;
    }
    fn update_visuals(&mut self, dt: f32) {
        // Original scheduler ctor6660ff uses0x3c888889 (1/60s);642e60
        // returns aggregate N*step and64a680 calls the camera once afterward.
        // Keep the established120Hz vehicle simulation independent of this clock.
        let quantum = f32::from_bits(0x3c88_8889);
        self.camera_pending_time += dt;
        let ticks = (self.camera_pending_time / quantum).trunc();
        if ticks >= 1. {
            let elapsed = ticks * quantum;
            self.camera_pending_time -= elapsed;
            self.update_camera(elapsed);
        }
    }
    fn hud_assets(&self) -> Option<nfsmw_render::hud::HudAssets> {
        Some(self.hud.clone())
    }
    fn hud_frame(&self) -> nfsmw_render::hud::HudState {
        nfsmw_render::hud::HudState {
            speed_mps: self.vehicle.state.speed,
            rpm: self
                .vehicle
                .native_display_rpm()
                .unwrap_or(self.vehicle.state.engine_rpm),
            gear: self.vehicle.state.gear,
            nitrous: None,
        }
    }
    fn sectors_ready(&mut self, ids: &[u32]) {
        self.props.mark_visual_ready(ids, self.elapsed);
        if ids.is_empty() {
            return;
        }
        if let Some(stream) = &mut self.streaming {
            stream.mark_visual_ready(ids);
            self.props
                .sync_stream(&stream.props, |id| stream.visually_ready(id), self.elapsed);
            match stream.collision_world() {
                Ok(world) => self.replace_collision_world(world),
                Err(error) => stream.error = Some(error),
            }
        }
    }
    fn rendered_props(&mut self, instances: &[(u32, usize)]) {
        self.props.rendered_props(instances);
    }
    fn take_scene_updates(&mut self) -> Vec<nfsmw_render::SceneUpdate> {
        self.stream_tick();
        if nfsmw_render::profile::enabled() {
            let snapshot = nfsmw_vehicle::profile::take_snapshot();
            nfsmw_render::profile::event("collision.snapshot", format!("{snapshot:?}"));
            nfsmw_render::profile::event(
                "drive.context",
                format!(
                    "position={:?},speed={},stream_resident_pending_active_bounds={:?}",
                    self.vehicle.state.position,
                    self.vehicle.state.speed,
                    self.streaming.as_ref().map(|s| (
                        s.resident.keys().copied().collect::<Vec<_>>(),
                        s.pending_id(),
                        s.active_sectors(self.vehicle.state.position)
                    ))
                ),
            );
        }
        if let Some(stream) = &self.streaming {
            self.props
                .sync_stream(&stream.props, |id| stream.visually_ready(id), self.elapsed);
        }
        let mut updates = self
            .streaming
            .as_mut()
            .map(|s| s.take_updates())
            .unwrap_or_default();
        updates.extend(self.props.take_render_updates());
        let forward = (self.camera_target - self.camera_eye).normalize_or_zero();
        let right = forward.cross(self.camera_up).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        updates.push(self.props.particle_render_updates(right, up));
        updates
    }

    fn residency_scene_updates(&self) -> Vec<nfsmw_render::SceneUpdate> {
        self.props.changed_render_updates()
    }

    fn status(&self) -> &'static str {
        if self.streaming.as_ref().is_some_and(|s| s.error.is_some()) {
            "Rockport asset error: see telemetry"
        } else if self.vehicle.telemetry.boundary_blocked
            && self.streaming.as_ref().is_some_and(|s| s.waiting())
        {
            "Loading adjoining Rockport sectors"
        } else if self.vehicle.telemetry.boundary_blocked {
            if self.streaming.is_some() {
                "Unloaded world boundary: reverse or R to reset"
            } else {
                "Sector edge: reverse or R to reset"
            }
        } else if self.vehicle.telemetry.collided {
            "Obstacle: reverse or R to reset"
        } else {
            ""
        }
    }
    fn reset(&mut self) {
        self.vehicle.reset();
        self.props.reset();
        if let Some(audio) = &mut self.audio {
            audio.reset_environment();
        }
        self.camera_pending_time = 0.;
        self.last_input = DrivingInput::default();
        self.last_shift_accepted = None;
        self.audio_throttle = 0.;
        self.audio_reset_serial = self.audio_reset_serial.wrapping_add(1);
        self.publish_audio();
        self.update_camera(1.0);
    }
    fn step(&mut self, input: DrivingInput, dt: f32) {
        let _profile = nfsmw_render::profile::span("drive.step");
        // Admissions are processed once per render frame, not once per catch-up
        // physics tick. The simulation reads an immutable resident collision set.
        // InputPlayer6a8870 runs69ce20 manual action before69cef0/69cd70 pedals.
        self.last_shift_accepted = (input.shift_delta != 0).then(|| {
            self.vehicle
                .request_manual_shift(i32::from(input.shift_delta))
        });
        // Original InputPlayer69cef0/69cd70 direction, pedal swap and idle
        // brake arithmetic. Its IVehicle speed cache is still an explicit
        // host signed-forward-speed adapter (see native_input).
        let prepared = self.vehicle.prepare_player_input(Input {
            throttle: input.throttle,
            brake: input.brake,
            steer: input.steering,
            handbrake: input.handbrake,
        });
        let physics_profile = nfsmw_render::profile::span("drive.vehicle_step");
        let gravity_y = self
            .props
            .originals
            .values()
            .next()
            .map_or(0., |p| p.gravity_y);
        let approach_speed = self.vehicle.state.velocity.length() * 3.6;
        let report = self.vehicle.step_with_props(
            prepared,
            dt,
            &self.world,
            &mut self.props.bodies,
            gravity_y,
        );
        if let Some(test) = &mut self.props.impact_test {
            for hit in report.impacts.iter().filter(|hit| hit.id == test.body_id) {
                test.speed.get_or_insert(approach_speed);
                test.vehicle_impulse =
                    (Vec3::from(test.vehicle_impulse) + hit.vehicle_linear_impulse).to_array();
                test.vehicle_angular_delta = (Vec3::from(test.vehicle_angular_delta)
                    + hit.vehicle_delta_angular_velocity)
                    .to_array();
            }
        }
        // Native source observer runs after contact resolution and before the
        // detach sequence can remove its owner. Severity uses the solved normal
        // impulse and the post-solver fixed state, not a guessed speed-to-gain.
        if !report.impacts.is_empty() {
            if let (Some(audio), Some(car)) =
                (&mut self.audio, self.vehicle.diagnostic_native_body())
            {
                for hit in &report.impacts {
                    let Some((attribute, mass)) = self.props.contact_attribute(hit.id) else {
                        continue;
                    };
                    let Some(body) = self.props.bodies.iter().find(|b| b.id == hit.id) else {
                        continue;
                    };
                    let result = audio.prop_impact(
                        attribute,
                        hit,
                        body.pin.is_some_and(|p| p.pinned),
                        [mass, car.inverse_mass.recip()],
                    );
                    if let Some(test) = &mut self.props.impact_test {
                        if test.body_id == hit.id {
                            match result {
                                Ok(true) => test.audio_requests += 1,
                                Ok(false) => {}
                                Err(error) if !test.errors.contains(&error) => {
                                    test.errors.push(error)
                                }
                                Err(_) => {}
                            }
                        }
                    }
                }
            }
        }
        if let Some(audio) = &mut self.audio {
            for (id, contact) in &report.world_contacts {
                if let Some((attribute, mass)) = self.props.contact_attribute(*id) {
                    let sent = audio.prop_world_impact(attribute, *id, mass, contact);
                    if let Some(test) = self
                        .props
                        .impact_test
                        .as_mut()
                        .filter(|test| test.body_id == *id)
                    {
                        match sent {
                            Ok(true) => test.audio_requests += 1,
                            Err(error) if !test.errors.contains(&error) => test.errors.push(error),
                            _ => {}
                        }
                    }
                }
            }
        }
        self.props.record(report);
        self.props.update_impact_destruction();
        for effect in self.props.take_barrel_release_audio_requests() {
            let Some(audio) = &mut self.audio else {
                continue;
            };
            let (Some(pose), Some(vector)) = (effect.resolved_pose, effect.resolved_vector) else {
                continue;
            };
            let owner =
                crate::audio_environment::BodyPose::find(&self.props.bodies, effect.emitter_body);
            let result = audio.script_release_audio(
                &effect.resource_name,
                pose.w_axis.truncate().to_array(),
                vector.length(),
                owner,
            );
            if let Some(test) = &mut self.props.impact_test {
                if test.body_id == effect.owner {
                    match result {
                        Ok(true) => test.audio_requests += 1,
                        Ok(false) => {}
                        Err(error) if !test.errors.contains(&error) => test.errors.push(error),
                        Err(_) => {}
                    }
                }
            }
        }
        for effect in self.props.take_sequence_sounds() {
            let result = if let Some(audio) = &mut self.audio {
                // Both named sounds use a single original intensity band.
                let owner = crate::audio_environment::BodyPose::find(
                    &self.props.bodies,
                    effect.emitter_body,
                );
                audio.named_impact(
                    &effect.resource_name,
                    owner,
                    effect
                        .resolved_pose
                        .unwrap_or(effect.source_body_pose)
                        .w_axis
                        .truncate()
                        .to_array(),
                    f32::from_bits(effect.raw_words[3]).clamp(0., 1.),
                )
            } else {
                Err("Audio device unavailable".into())
            };
            if let Some(test) = &mut self.props.impact_test {
                if test.body_id == effect.owner {
                    match &result {
                        Ok(true) => test.audio_requests += 1,
                        Ok(false) => {}
                        Err(error) if !test.errors.contains(error) => {
                            test.errors.push(error.clone())
                        }
                        Err(_) => {}
                    }
                }
            }
            if let Err(error) = result {
                if self.audio.is_some() {
                    eprintln!(
                        "Original {} audio request rejected: {error}",
                        effect.resource_name
                    );
                }
            }
        }
        self.audio_throttle = prepared.throttle;
        self.publish_audio();
        drop(physics_profile);
        self.elapsed += dt;
        self.last_input = input;
        self.collision_steps += usize::from(self.vehicle.telemetry.collided);
        self.boundary_steps += usize::from(self.vehicle.telemetry.boundary_blocked);
        if !self.presentation_camera {
            self.update_camera(dt);
        }
    }
    fn frame(&self) -> DrivingFrame {
        let s = &self.vehicle.state;
        let rotation = Quat::from_rotation_y(s.yaw)
            * Quat::from_rotation_x(s.pitch)
            * Quat::from_rotation_z(s.roll);
        let body = Mat4::from_rotation_translation(
            rotation,
            self.vehicle.render_body_translation(self.lift),
        );
        let suspension = self.vehicle.suspension_displacements();
        let transforms = self
            .parts
            .iter()
            .map(|p| {
                let local = if let Some((center, front, tire)) = p.wheel {
                    let steer = if front {
                        s.front_steering[usize::from(center.x >= 0.)]
                    } else {
                        0.
                    };
                    let wheel_index = if front { 0 } else { 2 } + usize::from(center.x >= 0.);
                    let spin = if tire {
                        -s.wheel_rotations[wheel_index]
                    } else {
                        0.
                    };
                    Mat4::from_translation(center + Vec3::Y * suspension[wheel_index])
                        * Mat4::from_rotation_y(steer)
                        * Mat4::from_rotation_x(spin)
                        * Mat4::from_translation(-center)
                } else {
                    Mat4::IDENTITY
                };
                MeshTransform {
                    mesh_index: p.index,
                    matrix: (body * local).to_cols_array_2d(),
                }
            })
            .collect();
        DrivingFrame {
            mesh_transforms: transforms,
            camera_eye: self.camera_eye.to_array(),
            camera_target: self.camera_target.to_array(),
            camera_vertical_fov_degrees: if self.camera_recording_fov {
                nfsmw_render::chase_projection::recording_vertical_fov_degrees(
                    self.camera_fov_turn_units,
                    1280. / 720.,
                )
            } else {
                nfsmw_render::chase_projection::vertical_fov_degrees(
                    self.camera_fov_turn_units,
                    1280. / 720.,
                )
            },
            camera_up: self.camera_up.to_array(),
            camera_native_fov_turns: Some(self.camera_fov_turn_units),
            camera_recording_fov: self.camera_recording_fov,
            speed_kmh: s.speed * 3.6,
        }
    }
    fn telemetry(&self) -> String {
        let s = &self.vehicle.state;
        let t = &self.vehicle.telemetry;
        let base = format!("t={:.3},position={:.4}/{:.4}/{:.4},yaw={:.5},speed_kmh={:.3},gear={},rpm={:.1},steer={:.4},pitch={:.5},roll={:.5},grounded={},wall={},boundary={},throttle={},brake={},handbrake={},collision_steps={},boundary_steps={}",self.elapsed,s.position.x,s.position.y,s.position.z,s.yaw,s.speed*3.6,s.gear,s.engine_rpm,s.steering_angle,s.pitch,s.roll,t.grounded,t.collided,t.boundary_blocked,self.last_input.throttle,self.last_input.brake,self.last_input.handbrake,self.collision_steps,self.boundary_steps);
        let base = format!(
            "{base},native_forces={},velocity={:?},angular_velocity={:?},wheel_loads={:?},transmission_mode={:?},shift_delta={},shift_accepted={:?},hud_rpm={:?},camera_eye={:?},camera_target={:?},camera_up={:?},camera_native_fov_turns={},camera_projection=native-primary-view,camera_recording_fov={}",
            self.vehicle.native_forces_active(),
            s.velocity.to_array(),
            s.angular_velocity.to_array(),
            self.vehicle.native_wheel_loads(),
            self.vehicle.native_transmission_mode(),
            self.last_input.shift_delta,
            self.last_shift_accepted,
            self.vehicle.native_display_rpm(),
            self.camera_eye,
            self.camera_target,
            self.camera_up,
            self.camera_fov_turn_units,
            self.camera_recording_fov,
        );
        let base = if let Some(body) = self.vehicle.native_body_diagnostics() {
            let delta: [f32; 3] = std::array::from_fn(|i| {
                body.integrated_position[i] - body.integration_position_before[i]
            });
            format!("{base},hud_speed_unrounded_kmh={:.9},hud_speed_rounded={:.0},integration_displacement_m={delta:?},native_body={body:?},native_crank={:?},native_wheels={:?},native_automatic={:?}", s.speed * 3.6, s.speed * 3.6, self.vehicle.native_crank_diagnostics(), self.vehicle.native_wheel_diagnostics(), self.vehicle.native_automatic_diagnostics())
        } else {
            base
        };
        if let Some(stream) = &self.streaming {
            format!(
                "{base},resident={},loads={},unloads={},stream_error={:?},bytes={},wanted={},pending={:?}",
                stream.resident.len(),
                stream.loads,
                stream.unloads,
                stream.error,stream.resident_bytes(),stream.wanted_count(),stream.pending_id()
            )
        } else {
            base
        }
    }
}

#[cfg(test)]
fn ray_triangle(origin: Vec3, direction: Vec3, t: Triangle) -> Option<f32> {
    let e1 = t.b - t.a;
    let e2 = t.c - t.a;
    let p = direction.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-6 {
        return None;
    }
    let inv = det.recip();
    let v = origin - t.a;
    let u = v.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = v.cross(e1);
    let w = direction.dot(q) * inv;
    if w < 0. || u + w > 1. {
        return None;
    }
    let distance = e2.dot(q) * inv;
    (distance > 0.).then_some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original installed assets"]
    fn moving_camera_stays_with_car_and_width_preserves_other_dimensions() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let (scene, mut drive, _) = load(Path::new(&root)).unwrap();
        let (original, _) =
            rockport_assets::bmw::load_with_car(Path::new(&root), "BMWM3GTRE46").unwrap();
        let bounds = |meshes: &[nfsmw_render::Mesh]| {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = Vec3::splat(f32::NEG_INFINITY);
            for v in meshes.iter().flat_map(|m| &m.vertices) {
                lo = lo.min(Vec3::from_array(v.position));
                hi = hi.max(Vec3::from_array(v.position));
            }
            hi - lo
        };
        let before = bounds(&original.meshes);
        let after = bounds(&scene.meshes[drive.parts[0].index..]);
        assert!((after.x - before.z * WIDTH_SCALE).abs() < 1e-4);
        assert!((after.y - before.y).abs() < 1e-4);
        assert!((after.z - before.x).abs() < 1e-4);
        println!(
            "Car dimensions: width {} -> {}, height {}, length {}",
            before.z, after.x, after.y, after.z
        );
        drive.camera_obstacles = false; // isolate follow behavior from boom collisions
        let attributes = std::fs::read(Path::new(&root).join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let (profiles, _) = crate::camera_profile::read(&attributes).unwrap();
        for speed in [0., 105. / 3.6, 170. / 3.6, 80., 0., -12.] {
            drive.vehicle.state.speed = speed;
            drive.vehicle.state.velocity = nfsmw_vehicle::forward(drive.vehicle.state.yaw) * speed;
            for _ in 0..600 {
                drive.vehicle.state.position += nfsmw_vehicle::forward(drive.vehicle.state.yaw)
                    * speed
                    * nfsmw_vehicle::FIXED_DT;
                drive.update_camera(nfsmw_vehicle::FIXED_DT);
            }
            let offset = drive.camera_eye - drive.vehicle.state.position;
            let distance = Vec3::new(offset.x, 0., offset.z).length();
            assert!(
                distance >= profiles.close.distance.abs() - 0.02
                    && distance <= profiles.close.distance.abs() * 1.2 + 0.02,
                "{speed}: {distance}"
            );
            println!(
                "Speed {} km/h: horizontal camera distance {distance}",
                speed * 3.6
            );
        }
        // A turn should ease the viewing offset, rather than snapping it.
        let before = drive.camera_eye - drive.vehicle.state.position;
        drive.vehicle.state.yaw += 0.5;
        drive.update_camera(nfsmw_vehicle::FIXED_DT);
        let after = drive.camera_eye - drive.vehicle.state.position;
        assert!(before.distance(after) < 0.2);
        // Visual scheduling must neither advance physics nor call the camera at
        // every120Hz host tick. The original scheduler quantum is1/60s.
        drive.presentation_started();
        let eye = drive.camera_eye;
        drive.vehicle.state.position += Vec3::X;
        let state = format!("{:?}", drive.vehicle.state);
        drive.update_visuals(nfsmw_vehicle::FIXED_DT);
        assert_eq!(eye, drive.camera_eye);
        drive.update_visuals(nfsmw_vehicle::FIXED_DT);
        assert!(eye.distance(drive.camera_eye) > 0.5);
        assert_eq!(state, format!("{:?}", drive.vehicle.state));
    }
    #[test]
    #[ignore = "requires original installed assets"]
    fn road_to_sidewalk_crossing_on_original_sector() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let (scene, drive, _) = load(Path::new(&root)).unwrap();
        let mut sidewalks = Vec::new();
        let mut road = Vec::new();
        for m in &scene.meshes {
            if !m.name.contains(":TRN_CT_ROAD_") {
                continue;
            }
            for ids in m.indices.chunks_exact(3) {
                let p = |i: u32| Vec3::from_array(m.vertices[i as usize].position);
                let t = Triangle::new(p(ids[0]), p(ids[1]), p(ids[2]));
                if m.name.contains("Sidewalk") {
                    sidewalks.push(t);
                } else {
                    road.push(t);
                }
            }
        }
        let on = |p: Vec3, ts: &[Triangle]| {
            ts.iter()
                .any(|t| ray_triangle(p + Vec3::Y * 0.4, -Vec3::Y, *t).is_some_and(|d| d < 0.8))
        };
        for t in &sidewalks {
            let center = (t.a + t.b + t.c) / 3.;
            for angle in 0..16 {
                let yaw = angle as f32 * std::f32::consts::TAU / 16.;
                let start = center - nfsmw_vehicle::forward(yaw) * 8.;
                let Ok(mut v) =
                    Vehicle::spawn_with_config(&drive.world, start, yaw, drive.vehicle.config)
                else {
                    continue;
                };
                if !on(v.state.position, &road) || on(v.state.position, &sidewalks) {
                    continue;
                }
                let start = v.state.position;
                v.state.speed = 5.;
                for _ in 0..240 {
                    v.step(Input::default(), nfsmw_vehicle::FIXED_DT, &drive.world);
                    if v.state.position.distance(start) > 7. && on(v.state.position, &sidewalks) {
                        println!(
                            "Verified asphalt -> sidewalk: {start:?} -> {:?}, yaw={yaw}",
                            v.state.position
                        );
                        return;
                    }
                }
            }
        }
        panic!("No asphalt-to-sidewalk route could be traversed");
    }
    #[test]
    fn chase_boom_hits_only_faces_ahead_inside_triangle() {
        let face = Triangle::new(
            Vec3::new(-2., 0., -3.),
            Vec3::new(2., 0., -3.),
            Vec3::new(0., 4., -3.),
        );
        assert!((ray_triangle(Vec3::Y, -Vec3::Z, face).unwrap() - 3.).abs() < 1e-6);
        assert!(ray_triangle(Vec3::Y, Vec3::Z, face).is_none());
        assert!(ray_triangle(Vec3::new(10., 1., 0.), -Vec3::Z, face).is_none());
        assert!(ray_triangle(Vec3::Y, Vec3::X, face).is_none());
    }
}
