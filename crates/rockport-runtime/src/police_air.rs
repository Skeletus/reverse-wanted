//! Air support for the installed COPHELI pursuit slot. The VLT roster and
//! rendered carrier are installed data. Flight, search and relief timing are
//! Rust simulation choices, independent of ground-car physics.
use glam::{EulerRot, Mat4, Quat, Vec3};
use nfsmw_render::{hud::MapCar, Mesh, MeshTransform, Scene, TRAFFIC_SLOT_PREFIX};
use nfsmw_vehicle::{forward, CollisionWorld, State};
use rockport_assets::{
    pursuit_profiles::Profile,
    vehicles::{Source, COPHELI},
};
use std::f32::consts::TAU;

const ON_STATION: f32 = 90.;
const DEPARTURE: f32 = 7.;
const RELIEF: f32 = 28.;
const SAMPLE: f32 = 0.125;

pub(crate) struct AirSupport {
    parts: Vec<(usize, Part)>,
    flight: Option<Flight>,
    relief: f32,
}

#[derive(Clone, Copy)]
enum Part {
    Body,
    Beacon(usize),
    Main(Vec3),
    Tail(Vec3),
}

impl Part {
    fn transform(self, age: f32) -> Mat4 {
        let (hub, spin) = match self {
            Self::Body => return Mat4::IDENTITY,
            Self::Beacon(side) => {
                return if crate::pursuit_grounds::flash_bank(age / 0.84) == Some(side) {
                    Mat4::IDENTITY
                } else {
                    Mat4::from_translation(Vec3::NEG_Y * 3000.)
                };
            }
            Self::Main(p) => (p, Quat::from_rotation_y(age * TAU * 5.5)),
            Self::Tail(p) => (p, Quat::from_rotation_x(age * TAU * -17.)),
        };
        Mat4::from_rotation_translation(spin, hub - spin * hub)
    }
}

// The SFX_ROTOR draw contains two disjoint fans. The main rotor's lowest
// vertex is 2.89 m above the skids, the tail rotor's highest is 2.61 m.
// Compute the pivot from the indexed bounds of each fan in viewer space.
fn rotors(mut mesh: Mesh) -> Result<[(Mesh, Part); 2], String> {
    let mut main = Vec::new();
    let mut tail = Vec::new();
    for triangle in mesh.indices.chunks_exact(3) {
        let top = |&i: &u32| mesh.vertices[i as usize].position[1] > 2.75;
        if triangle.iter().all(top) {
            main.extend_from_slice(triangle);
        } else if triangle.iter().all(|i| !top(i)) {
            tail.extend_from_slice(triangle);
        } else {
            return Err("COPHELI contains an unsupported rotor layout".into());
        }
    }
    let pivot = |indices: &[u32]| -> Result<Vec3, String> {
        if indices.is_empty() {
            return Err("COPHELI rotor is missing".into());
        }
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for &i in indices {
            let v = Vec3::from(mesh.vertices[i as usize].position);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        Ok((lo + hi) * 0.5)
    };
    let main_hub = pivot(&main)?;
    let tail_hub = pivot(&tail)?;
    mesh.transparent = true;
    mesh.name = "COPHELI::ROTOR_MAIN".into();
    mesh.indices = main;
    let mut fin = mesh.clone();
    fin.indices = tail;
    fin.name = "COPHELI::ROTOR_TAIL".into();
    Ok([(mesh, Part::Main(main_hub)), (fin, Part::Tail(tail_hub))])
}

impl AirSupport {
    pub fn load(source: &Source, scene: &mut Scene) -> Result<Self, String> {
        let mut carrier = source.helicopter().map_err(|e| format!("COPHELI: {e}"))?;
        let i = carrier
            .meshes
            .iter()
            .position(|m| m.name.ends_with("::BODY_REAR"))
            .ok_or("Missing COPHELI rotor material")?;
        let blades = rotors(carrier.meshes.remove(i))?;
        let mut parts = Vec::new();
        let body = carrier.meshes.into_iter().map(|mesh| (mesh, Part::Body));
        // Outboard ends of the two short pylons on COPHELI's BODY_LEFT
        // draw. Keep these on the airframe, independent of the rotor hubs.
        let beacons = [-1.724, 1.733].into_iter().enumerate().map(|(side, x)| {
            let lens = crate::pursuit_grounds::emergency_lens(
                &format!("COPHELI::{side}::flash"),
                Vec3::new(x, 0.717, 0.15),
                Vec3::new(0.049, 0.055, 0.17),
                side,
                2.,
            );
            (lens, Part::Beacon(side))
        });
        for (mut mesh, part) in body.chain(blades).chain(beacons) {
            parts.push((scene.meshes.len(), part));
            // The render host automatically hides inactive population slots.
            mesh.name.insert_str(0, TRAFFIC_SLOT_PREFIX);
            scene.meshes.push(mesh);
        }
        Ok(Self {
            parts,
            flight: None,
            relief: 0.,
        })
    }

    pub fn reset(&mut self) {
        self.flight = None;
        self.relief = 0.;
    }

    /// A positive return is a current aerial sighting. The aircraft can keep
    /// the chase alive but never counts as a ground unit for a bust.
    pub fn update(
        &mut self,
        dt: f32,
        world: &CollisionWorld,
        profile: &Profile,
        target: State,
        ground_sight: bool,
        forecast: Option<Vec3>,
    ) -> bool {
        if !profile
            .fleet
            .iter()
            .any(|unit| unit.model() == COPHELI.collection && unit.limit > 0)
        {
            self.reset();
            return false;
        }
        self.relief = (self.relief - dt).max(0.);
        if self.flight.is_none() && (!ground_sight || self.relief > 0.) {
            return false;
        }
        let flight = self.flight.get_or_insert_with(|| Flight::launch(target));
        if flight.age >= ON_STATION + DEPARTURE {
            self.flight = None;
            self.relief = RELIEF;
            return false;
        }
        flight.step(
            dt,
            world,
            profile.sight_range,
            target,
            ground_sight,
            forecast,
        );
        flight.visible
    }

    pub fn marker(&self) -> Option<MapCar> {
        let flight = self.flight.as_ref()?;
        Some(MapCar {
            xz: [flight.position.x, flight.position.z],
            yaw: flight.yaw,
            lights: flight.visible,
        })
    }

    /// The pursuit director may hold sight between samples, but must only
    /// refresh its last known position on an actual report.
    pub fn reported(&self) -> bool {
        self.flight.as_ref().is_some_and(|f| f.reported)
    }

    pub fn sound(
        &self,
        eye: Vec3,
        listener_velocity: Vec3,
        gain: impl FnOnce(Vec3) -> [f32; 2],
    ) -> Option<crate::traffic_audio::Rotor> {
        let flight = self.flight.as_ref()?;
        let offset = flight.position - eye;
        let bearing = offset.normalize_or_zero();
        let doppler = (343. + listener_velocity.dot(bearing))
            / (343. + flight.velocity.dot(bearing)).max(100.);
        // Stretch the ground-vehicle attenuation profile for the louder
        // helicopter while retaining listener-relative stereo placement.
        Some(crate::traffic_audio::Rotor {
            pitch: doppler.clamp(0.75, 1.3),
            gain: gain(eye + offset * 0.3),
        })
    }

    pub fn frame(&self, transforms: &mut Vec<MeshTransform>) {
        let Some(flight) = &self.flight else { return };
        let pose = Quat::from_euler(EulerRot::YXZ, flight.yaw, flight.pitch, flight.bank);
        let body = Mat4::from_rotation_translation(pose, flight.position);
        transforms.extend(self.parts.iter().map(|&(mesh_index, part)| MeshTransform {
            mesh_index,
            matrix: (body * part.transform(flight.age)).to_cols_array_2d(),
        }));
    }
}

struct Flight {
    position: Vec3,
    velocity: Vec3,
    yaw: f32,
    pitch: f32,
    bank: f32,
    age: f32,
    sample_in: f32,
    visible: bool,
    reported: bool,
    last_fix: Vec3,
    predicted: Vec3,
    heading: Vec3,
    motion: Vec3,
    lost: f32,
    clearance: f32,
}

impl Flight {
    fn launch(target: State) -> Self {
        let direction = forward(target.yaw);
        let motion = target.velocity.with_y(0.);
        Self {
            position: target.position
                + direction * 142.
                + direction.cross(Vec3::Y) * 55.
                + Vec3::Y * 48.,
            velocity: -direction * 18.,
            yaw: target.yaw + std::f32::consts::PI,
            pitch: 0.,
            bank: 0.,
            age: 0.,
            sample_in: 0.,
            visible: false,
            reported: false,
            last_fix: target.position,
            predicted: target.position + motion,
            heading: direction,
            motion,
            lost: 0.,
            clearance: target.position.y + 18.,
        }
    }

    fn step(
        &mut self,
        dt: f32,
        world: &CollisionWorld,
        sight_range: f32,
        target: State,
        ground_sight: bool,
        forecast: Option<Vec3>,
    ) {
        self.age += dt;
        self.sample_in -= dt;
        self.lost += dt;
        let exiting = self.age >= ON_STATION;
        self.reported = false;
        if exiting {
            self.visible = false;
        } else if self.sample_in <= 0. {
            self.sample_in += SAMPLE;
            let eye = target.position + Vec3::Y * 1.2;
            self.visible = self.position.distance_squared(eye) < sight_range * sight_range
                && self.position.y > eye.y
                && crate::police_spawn::visible(world, self.position, eye);
            self.reported = self.visible;
            let ahead = self.position + self.velocity * 1.5;
            self.clearance = [self.position, self.position.lerp(ahead, 0.5), ahead]
                .into_iter()
                .filter_map(|p| world.ground_height(p, 60., 125.))
                .fold(self.last_fix.y, f32::max)
                + 15.;
            if world.segment_hit(self.position, ahead, 1.).is_some() {
                self.clearance = self.clearance.max(self.position.y + 14.);
            }
        }

        // A fresh ground report can arrive between air samples.
        if !exiting && (self.reported || ground_sight) {
            self.last_fix = target.position;
            self.motion = target.velocity.with_y(0.).clamp_length_max(92.);
            self.heading = forward(target.yaw);
            // The first forecast after reacquisition can predate the search.
            self.predicted = forecast
                .filter(|p| p.distance_squared(self.last_fix) <= 150. * 150.)
                .unwrap_or(self.last_fix + self.motion);
            self.lost = 0.;
        }

        let tracking = self.lost < 0.4;
        let focus = self.last_fix + self.motion * self.lost.min(2.);
        let waypoint = if tracking {
            // Cross the predicted road. When the car slows, hold ahead of
            // its last known heading instead of orbiting our own changing yaw.
            let offset = (self.predicted - self.last_fix).with_y(0.);
            let lead = offset.length();
            let direction = if lead > 5. {
                offset / lead
            } else {
                self.heading
            };
            let side = direction.cross(Vec3::Y);
            self.last_fix.with_y(self.predicted.y)
                + direction * lead.clamp(54., 115.)
                + side * (18. * (self.age * 0.33).cos())
        } else {
            let (x, z) = (self.lost * 0.52).sin_cos();
            focus + Vec3::new(x, 0., z) * (12. + self.lost * 3.).min(62.)
        };
        let desired = if exiting {
            forward(self.yaw) * 70. + Vec3::Y * 14.
        } else {
            let drift = if tracking { self.motion } else { Vec3::ZERO };
            let planar =
                (drift + (waypoint - self.position).with_y(0.) * 0.85).clamp_length_max(90.);
            let height = self
                .clearance
                .max(waypoint.y + if tracking { 19. } else { 35. });
            planar.with_y(((height - self.position.y) * 1.4).clamp(-10., 14.))
        };
        let acceleration = ((desired - self.velocity) * 1.8).clamp_length_max(19.);
        self.velocity += acceleration * dt;
        self.position += self.velocity * dt;

        let desired_heading = if exiting {
            forward(self.yaw)
        } else {
            (focus - self.position).with_y(0.)
        };
        let yaw_error = (-desired_heading.x).atan2(-desired_heading.z) - self.yaw;
        let turn = yaw_error
            .sin()
            .atan2(yaw_error.cos())
            .clamp(-1.6 * dt, 1.6 * dt);
        self.yaw = (self.yaw + turn).rem_euclid(TAU);
        let nose = forward(self.yaw);
        let damping = 1. - (-3. * dt).exp();
        let pitch = (-acceleration.dot(nose) * 0.017).clamp(-0.26, 0.23);
        let bank = (-acceleration.dot(nose.cross(Vec3::Y)) * 0.022).clamp(-0.41, 0.41);
        self.pitch += (pitch - self.pitch) * damping;
        self.bank += (bank - self.bank) * damping;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_vehicle::{Triangle, Vehicle};
    use rockport_assets::pursuit_profiles::{profiles, Unit};

    fn setup() -> (AirSupport, Profile, CollisionWorld, State) {
        let floor = Triangle::new(
            Vec3::new(-200., 0., -200.),
            Vec3::new(200., 0., -200.),
            Vec3::new(0., 0., 200.),
        );
        let world = CollisionWorld::new(vec![floor]).unwrap();
        let target = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap().state;
        let air = AirSupport {
            parts: vec![],
            flight: None,
            relief: 0.,
        };
        let profile = Profile {
            sight_range: 151.,
            fleet: vec![Unit {
                keys: [0, 0, COPHELI.collection],
                limit: 1,
                ..Default::default()
            }],
            ..Default::default()
        };
        (air, profile, world, target)
    }

    #[test]
    fn dispatch_requires_slot_and_sighting_and_observes_relief() {
        let (mut air, mut profile, world, target) = setup();
        let tick = |air: &mut AirSupport, row: &Profile, seen| {
            air.update(SAMPLE, &world, row, target, seen, None);
            air.marker().is_some()
        };
        assert!(!tick(&mut air, &Profile::default(), true));
        assert!(!tick(&mut air, &profile, false));
        assert!(tick(&mut air, &profile, true));
        air.flight.as_mut().unwrap().age = ON_STATION + DEPARTURE;
        assert!(!tick(&mut air, &profile, true));
        assert!(!tick(&mut air, &profile, true));
        air.relief = SAMPLE;
        assert!(tick(&mut air, &profile, true));
        profile.fleet[0].limit = 0;
        assert!(!tick(&mut air, &profile, true));
    }

    #[test]
    fn samples_and_ground_reports_have_independent_cadence() {
        let (mut air, profile, world, mut target) = setup();
        let mut flight = Flight::launch(target);
        flight.position = Vec3::Y * 25.;
        air.flight = Some(flight);
        let dt = SAMPLE * 0.2;
        assert!(air.update(dt, &world, &profile, target, false, None));
        assert!(air.reported());
        let fix = target.position;
        target.position.x += 5.;
        assert!(air.update(dt, &world, &profile, target, false, None));
        assert!(!air.reported());
        assert_eq!(air.flight.as_ref().unwrap().last_fix, fix);
        assert!(air.update(dt, &world, &profile, target, true, None));
        assert!(!air.reported());
        assert_eq!(air.flight.as_ref().unwrap().last_fix, target.position);
    }

    #[test]
    fn air_can_maintain_and_reacquire_sight_but_search_ignores_hidden_moves() {
        let (mut air, profile, world, mut target) = setup();
        let roof = Triangle::new(
            Vec3::new(-40., 10., -40.),
            Vec3::new(40., 10., -40.),
            Vec3::new(0., 10., 40.),
        );
        let covered = CollisionWorld::new(vec![roof]).unwrap();
        let mut flight = Flight::launch(target);
        flight.position = Vec3::Y * 30.;
        air.flight = Some(flight);
        let fix = target.position;
        let predicted = fix + Vec3::Z * 12.;
        assert!(air.update(SAMPLE, &world, &profile, target, false, Some(predicted)));
        target.position.x += 8.;
        for _ in 0..8 {
            assert!(!air.update(
                SAMPLE,
                &covered,
                &profile,
                target,
                false,
                Some(Vec3::X * 20.)
            ));
        }
        let flight = air.flight.as_ref().unwrap();
        assert_eq!(flight.last_fix, fix);
        assert_eq!(flight.predicted, predicted);
        assert!(flight.lost >= 1.);
        assert!(air.update(SAMPLE, &world, &profile, target, false, None));
        assert_eq!(air.flight.as_ref().unwrap().last_fix, target.position);
        target.position.x += 300.;
        assert!(!air.update(SAMPLE, &world, &profile, target, false, None));
    }

    #[test]
    fn aircraft_anticipates_terrain_and_rejects_stale_forecast() {
        let (mut air, profile, _, target) = setup();
        let rise = Triangle::new(
            Vec3::new(-20., 28., -48.),
            Vec3::new(20., 28., -48.),
            Vec3::new(0., 28., -20.),
        );
        let world = CollisionWorld::new(vec![rise]).unwrap();
        let mut flight = Flight::launch(target);
        flight.position = Vec3::Y * 20.;
        flight.velocity = -Vec3::Z * 25.;
        air.flight = Some(flight);
        let stale = target.position + Vec3::X * 480.;
        assert!(air.update(SAMPLE, &world, &profile, target, false, Some(stale)));
        let flight = air.flight.as_ref().unwrap();
        assert!(flight.velocity.y > 0.);
        assert!(flight.clearance >= 42.9);
        assert!(flight.predicted.distance(target.position) < 1.);
    }

    #[test]
    fn intercept_tracks_a_moving_car_with_bounded_acceleration() {
        let (mut air, profile, world, mut target) = setup();
        target.velocity = Vec3::NEG_Z * 30.;
        let dt = 1. / 60.;
        let mut last_velocity = Flight::launch(target).velocity;
        for _ in 0..900 {
            target.position += target.velocity * dt;
            let forecast = target.position + target.velocity * 1.25;
            air.update(dt, &world, &profile, target, true, Some(forecast));
            let flight = air.flight.as_ref().unwrap();
            assert!(flight.velocity.distance(last_velocity) <= 19. * dt + 1e-4);
            assert!(flight.yaw.is_finite() && flight.position.is_finite());
            assert!(flight.pitch.abs() < 0.27 && flight.bank.abs() < 0.42);
            last_velocity = flight.velocity;
        }
        let flight = air.flight.as_ref().unwrap();
        assert!(flight.visible);
        assert!(flight.position.y > 15.);
        assert!(flight.position.z < target.position.z);
    }

    #[test]
    #[ignore = "requires NFS_MW_ROOT with the installed PC data"]
    fn installed_aircraft_slots_and_animated_rotors() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let rows = profiles(&std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap()).unwrap();
        let source = Source::open(&root).unwrap();
        let mut scene = Scene { meshes: Vec::new() };
        let mut air = AirSupport::load(&source, &mut scene).unwrap();
        let (_, _, world, target) = setup();
        let mut frame = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            air.update(SAMPLE, &world, row, target, true, None);
            assert_eq!(air.marker().is_some(), (3..=5).contains(&index));
        }
        // Heat 7 recalled the aircraft. Re-enter Heat 6 for the rotor checks.
        air.update(SAMPLE, &world, &rows[5], target, true, None);
        air.frame(&mut frame);
        assert_eq!(frame.len(), 9);
        assert_eq!(frame.len(), scene.meshes.len());
        let mut names = std::collections::HashSet::new();
        let mut fans = 0;
        for (&(index, part), draw) in air.parts.iter().zip(&frame) {
            assert_eq!(index, draw.mesh_index);
            assert!(Mat4::from_cols_array_2d(&draw.matrix).is_finite());
            let mesh = &scene.meshes[index];
            assert!(mesh.name.starts_with(TRAFFIC_SLOT_PREFIX));
            assert!(names.insert(&mesh.name));
            if let Part::Main(hub) | Part::Tail(hub) = part {
                fans += 1;
                assert!(mesh.transparent && !mesh.indices.is_empty());
                assert_eq!((mesh.texture.width, mesh.texture.height), (256, 64));
                let spin = part.transform(0.03);
                assert!(spin.transform_point3(hub).abs_diff_eq(hub, 1e-4));
                assert!(!spin.transform_vector3(Vec3::Z).abs_diff_eq(Vec3::Z, 0.01));
            }
        }
        assert_eq!(fans, 2);
        for side in 0..2 {
            let part = air.parts[7 + side].1;
            assert!(matches!(part, Part::Beacon(bank) if bank == side));
            assert_eq!(part.transform(0.42 * side as f32), Mat4::IDENTITY);
            assert!(part.transform(0.42 * (1 - side) as f32).w_axis.y < -1000.);
        }
        let audio = air.sound(Vec3::ZERO, Vec3::ZERO, |_| [0.4, 0.6]).unwrap();
        assert!(audio.pitch > 1.0);
        assert_eq!(audio.gain, [0.4, 0.6]);
        air.reset();
        frame.clear();
        air.frame(&mut frame);
        assert!(frame.is_empty() && air.marker().is_none());
        assert!(air.sound(Vec3::ZERO, Vec3::ZERO, |_| [1.; 2]).is_none());
    }
}
