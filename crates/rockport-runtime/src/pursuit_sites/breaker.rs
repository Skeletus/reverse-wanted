//! Live assembly of a track marker, the original registered draws, CARP
//! controllers and the corresponding world moment camera.
use super::*;
use crate::{
    breaker_camera::{Cameras, Track},
    breaker_catalog::{self, Kind, Part},
    breaker_sequence::{Catalog, Fragment, Pulse, Shot},
};
use glam::Quat;
use nfsmw_formats::{props, scenery};
use nfsmw_render::{InstanceTransform, SceneUpdate, TRAFFIC_SLOT_PREFIX};
use nfsmw_formats::pack::Reader as File;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    io::{Read, Seek, SeekFrom},
    ops::Range,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const GRAVITY: f32 = 9.81;

pub(super) struct Breaker {
    pub pos: Vec3,
    pub anchor: (Vec3, f32),
    kind: Kind,
    objects: Vec<Object>,
    pub camera: Option<Track>,
    shot: Option<Shot>,
    fall: Option<Fall>,
}

struct Object {
    disk: u32,
    scene: u32,
    index: usize,
    part: Part,
    placement: Mat4,
    center: Vec3,
    half: Vec3,
    release: f32,
    split: Option<f32>,
    pieces: Vec<(Fragment, Range<usize>)>,
    effects: Vec<(f32, String, Vec3, f32)>,
    pulses: Vec<(f32, Vec3, Pulse)>,
}

struct Fall {
    age: f32,
    direction: Vec3,
    contact: Vec3,
}

fn point([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, z, -y)
}

fn placement(p: &scenery::Placement) -> Mat4 {
    let axis = |i: usize| {
        let n = p.matrix;
        point([n[i] as f32, n[i + 1] as f32, n[i + 2] as f32]) / 8192.
    };
    Mat4::from_cols(
        axis(0).extend(0.),
        axis(6).extend(0.),
        (-axis(3)).extend(0.),
        point(p.translation).extend(1.),
    )
}

impl Breaker {
    pub fn new(kind: Kind, pos: Vec3, heading: f32) -> Self {
        Self {
            kind,
            pos,
            anchor: (pos, heading),
            objects: Vec::new(),
            camera: None,
            shot: None,
            fall: None,
        }
    }

    pub fn load(root: &Path, track: &[u8], sites: &mut [Self], scene: &mut Scene) -> Result<()> {
        let catalog = Catalog::load(track, &std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?)?;
        let cameras = Cameras::load(root)?;
        let handles = props::parse_scenery_handles(track)?;
        let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
        let sections: Vec<_> = scenery::directory(track, file.logical_len() as usize)?
            .into_iter()
            .filter(|s| s.id == 2400 || breaker_catalog::SECTIONS.contains(&s.id))
            .collect();
        let mut wanted = BTreeSet::new();
        for disk in sections.iter().filter(|s| s.id != 2400) {
            if disk.stream_bytes > 64 * 1024 * 1024 {
                return Err("oversized breaker sector".into());
            }
            let mut bytes = vec![0; disk.stream_bytes];
            file.seek(SeekFrom::Start(disk.stream_offset as u64))?;
            file.read_exact(&mut bytes)?;
            let mut registrations = BTreeMap::new();
            for group in props::parse(&bytes, disk.stream_offset)? {
                for row in group.records {
                    if let Some(h) = handles.get(row.scenery_handle as usize) {
                        registrations.insert(
                            (h.scene_id as u32, h.placement_index as usize),
                            (row.attribute_key, row.collision_key),
                        );
                    }
                }
            }
            for section in scenery::parse(&bytes, disk.stream_offset)? {
                for (index, p) in section.placements.iter().enumerate() {
                    let model = &section.models[p.model_index];
                    if !breaker_catalog::is_breaker_model(&model.name) {
                        continue;
                    }
                    let Some(&(attribute, collision)) =
                        registrations.get(&(section.section_id, index))
                    else {
                        continue;
                    };
                    let origin = point(p.translation);
                    let Some((site, part)) = sites.iter_mut().find_map(|b| {
                        let part = b.kind.part(&model.name, b.pos, origin)?;
                        Some((b, part))
                    }) else {
                        continue;
                    };
                    let pose = placement(p);
                    if !pose.is_finite() || pose.determinant().abs() < 1e-6 {
                        return Err("invalid breaker placement".into());
                    }
                    let a = point(p.bounds_min);
                    let b = point(p.bounds_max);
                    let center = (a + b) * 0.5;
                    let mut object = Object {
                        disk: disk.id,
                        scene: section.section_id,
                        index,
                        part,
                        placement: pose,
                        center,
                        half: (b - a).abs() * 0.5,
                        release: 0.,
                        split: None,
                        pieces: Vec::new(),
                        effects: Vec::new(),
                        pulses: Vec::new(),
                    };
                    if let Some(program) = catalog.get(attribute) {
                        if !program.mass.is_finite() || !program.release_threshold.is_finite() {
                            return Err(format!("invalid body for {}", program.name).into());
                        }
                        let name = site.kind.camera();
                        if let Some(shot) = program.shot(name) {
                            if site.shot.is_none_or(|s| s.at > shot.at) {
                                site.shot = Some(shot);
                                site.camera = cameras.get(name);
                            }
                        }
                        let key = if model.raw_tail[2] != 0 {
                            model.raw_tail[2]
                        } else {
                            model.keys[0]
                        };
                        let fragments = catalog.parts(key, collision, program);
                        for f in fragments {
                            wanted.insert(f.solid);
                            object.pieces.push((f, 0..0));
                        }
                        object.release = program.release_at().unwrap_or(0.);
                        object.split = program.hide_at().or_else(|| {
                            object
                                .pieces
                                .iter()
                                .map(|(f, _)| f.at)
                                .min_by(f32::total_cmp)
                        });
                        for (at, marker, name) in program.effect_markers() {
                            if let Some(offset) = catalog.marker(collision, marker) {
                                object.effects.push((
                                    at,
                                    name.to_owned(),
                                    pose.transform_point3(offset),
                                    program
                                        .effect_stop(marker, at)
                                        .map_or(0., |stop| (stop - at).max(0.)),
                                ));
                            }
                        }
                        for (at, marker, pulse) in program.explosions() {
                            let Some(position) = catalog
                                .marker(collision, marker)
                                .map(|p| pose.transform_point3(p))
                            else {
                                continue;
                            };
                            object.pulses.push((at, position, pulse));
                        }
                    }
                    site.objects.push(object);
                }
            }
        }
        let parts =
            rockport_assets::destruction_visuals::breaker_fragments(root, &sections, &wanted)?;
        for site in sites {
            if site.objects.is_empty() {
                return Err(format!("empty breaker site {:?}", site.kind).into());
            }
            if site.camera.is_none() {
                site.camera = cameras.get(site.kind.camera());
            }
            site.anchor = cameras
                .anchor(site.kind.camera(), site.pos, site.anchor.1)
                .ok_or_else(|| format!("missing {:?} moment near {}", site.kind, site.pos))?;
            for o in &mut site.objects {
                if o.pieces.is_empty()
                    || o.pieces.iter().any(|(f, _)| !parts.contains_key(&f.solid))
                {
                    o.split = None;
                    o.pieces.clear();
                    continue;
                }
                for (fragment, slots) in &mut o.pieces {
                    let first = scene.meshes.len();
                    for mesh in &parts[&fragment.solid].meshes {
                        let mut piece = mesh.clone();
                        piece.name = format!("{TRAFFIC_SLOT_PREFIX}breaker/{first}/{}", mesh.name);
                        scene.meshes.push(piece);
                    }
                    *slots = first..scene.meshes.len();
                }
            }
        }
        Ok(())
    }

    pub fn clear(&mut self) {
        self.fall = None;
    }
    pub fn intact(&self) -> bool {
        self.fall.is_none()
    }
    pub fn active(&self) -> bool {
        self.fall.is_some()
    }
    pub fn shot_at(&self) -> f32 {
        self.shot.map_or(0., |s| s.at)
    }

    pub fn trigger(&mut self, previous: Vec3, player: State, world: &CollisionWorld) -> bool {
        let current = player.position;
        let step = current - previous;
        let distance = step.length_squared();
        if !self.intact()
            || player.velocity.length().max(player.speed.abs()) < 6.
            || !(1e-9..=144.).contains(&distance)
            || current.distance_squared(self.pos) > 32. * 32.
        {
            return false;
        }
        let closest =
            |p: Vec3| previous + step * ((p - previous).dot(step) / distance).clamp(0., 1.);
        let hit = |point: Vec3, radius: f32| {
            let target = point.with_y(self.pos.y);
            let delta = closest(target) - target;
            delta.y.abs() <= 2.6
                && delta.with_y(0.).length_squared() <= radius * radius
                && world
                    .wall_segment_hit(current + Vec3::Y, target + Vec3::Y)
                    .is_none()
        };
        // Sweep the car against the supports as well as the marker. The
        // gantry legs, pumps and mast bases can be several metres apart.
        let contact = self
            .objects
            .iter()
            .filter(|o| {
                matches!(
                    o.part,
                    Part::Support | Part::Pump | Part::Base | Part::Glass | Part::Tower
                )
            })
            .map(|o| o.placement.w_axis.truncate())
            .find(|&p| hit(p, 1.85));
        if contact.is_none() && !hit(self.pos, 2.5) {
            return false;
        }
        let direction = step.with_y(0.).try_normalize().unwrap_or(Vec3::Z);
        self.fall = Some(Fall {
            age: 0.,
            direction,
            contact: contact.unwrap_or(self.pos).with_y(self.pos.y),
        });
        true
    }

    pub fn advance(
        &mut self,
        dt: f32,
        cars: &mut [PoliceCar],
        world: &CollisionWorld,
        effects: &mut Vec<(String, Vec3, u32, f32)>,
        pulses: &mut Vec<(Vec3, Pulse)>,
    ) -> u32 {
        let Some(f) = &mut self.fall else { return 0 };
        let old = f.age;
        f.age += dt;
        let mut total = 0;
        let at = self.shot.map_or(0.15, |s| s.at);
        let seconds = self.shot.map_or(5., |s| s.seconds);
        let radius = self.shot.map_or(6., |s| s.radius);
        if old > (seconds + at).max(8.) {
            return 0;
        }
        for o in &self.objects {
            for &(t, p, pulse) in &o.pulses {
                if t >= old && t < f.age && pulses.len() < 64 {
                    pulses.push((o.motion(f, self.pos, t).transform_point3(p), pulse));
                }
            }
            for (i, (t, name, p, lifetime)) in o.effects.iter().enumerate() {
                if *t >= old && *t < f.age && effects.len() < 64 {
                    effects.push((
                        name.clone(),
                        o.motion(f, self.pos, *t).transform_point3(*p),
                        (o.scene << 16) ^ (o.index as u32 * 31) ^ i as u32,
                        *lifetime,
                    ));
                }
            }
        }
        if f.age < at || f.age > at + seconds {
            return 0;
        }
        for car in cars {
            let p = car.vehicle.state.position;
            let delta = p - self.pos;
            if car.patrol.status.damage < 1.
                && delta.y.abs() < 3.5
                && delta.with_y(0.).length_squared() <= radius * radius
                && world
                    .wall_segment_hit(p + Vec3::Y, self.pos + Vec3::Y)
                    .is_none()
            {
                car.patrol.status.damage = 1.;
                car.patrol.status.lights = false;
                total += 1;
            }
        }
        total
    }
}

// Streamed parent meshes already contain world-space vertices, so the
// submitted matrix is a delta. Detached solids stay in source-model space.
impl Breaker {
    pub fn submit(&self, updates: &mut Vec<SceneUpdate>) {
        for o in &self.objects {
            let (matrix, visible) = match &self.fall {
                None => (Mat4::IDENTITY, true),
                Some(f) => (
                    o.motion(f, self.pos, f.age.min(8.)),
                    o.split.is_none_or(|t| f.age < t),
                ),
            };
            let t = InstanceTransform {
                scene: o.scene,
                instance: o.index,
                matrix: matrix.to_cols_array_2d(),
                visible,
            };
            submit_instance(updates, o.disk, t);
        }
    }

    pub fn frame(&self, out: &mut Vec<MeshTransform>) {
        let Some(f) = &self.fall else { return };
        for o in &self.objects {
            let Some(split) = o.split.filter(|&t| f.age >= t) else {
                continue;
            };
            for (part, slots) in &o.pieces {
                let release = part.at.max(split);
                let age = f.age.min(8.);
                let pose = o.motion(f, self.pos, age.min(release)) * o.placement;
                let matrix = if age <= release {
                    pose
                } else {
                    let earlier = o.motion(f, self.pos, (release - 0.01).max(0.)) * o.placement;
                    debris(*part, pose, earlier, age - release, f, self.pos.y)
                };
                for mesh_index in slots.clone() {
                    out.push(MeshTransform {
                        mesh_index,
                        matrix: matrix.to_cols_array_2d(),
                    });
                }
            }
        }
    }
}

fn pivot(at: Vec3, q: Quat, translation: Vec3) -> Mat4 {
    Mat4::from_rotation_translation(q, at + translation - q * at)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Analytical free fall with a dissipative rebound. All positions are in
// metres. This remains deterministic across the presentation and physics clocks.
fn drop_distance(height: f32, upward: f32, age: f32) -> f32 {
    let h = height.max(0.);
    let speed = (upward * upward + 2. * GRAVITY * h).sqrt();
    let contact = (speed + upward) / GRAVITY;
    if age < contact {
        return (0.5 * GRAVITY * age - upward) * age;
    }
    let t = age - contact;
    h - ((speed * 0.19 - 0.5 * GRAVITY * t) * t).max(0.)
}

impl Object {
    fn motion(&self, f: &Fall, origin: Vec3, age: f32) -> Mat4 {
        use Part::*;
        let t = (age - self.release).max(0.);
        if t == 0. {
            return Mat4::IDENTITY;
        }
        let center = self.center;
        let ground = origin.y;
        let outward = (center - f.contact)
            .with_y(0.)
            .try_normalize()
            .unwrap_or(-f.direction);
        let away = (outward - f.direction * 0.65).normalize_or_zero();
        let axis = Vec3::Y.cross(away);
        let fall_height = (center.y - ground - self.half.y).max(0.);
        let down = Vec3::NEG_Y * drop_distance(fall_height, 0., t);
        let travel = 1. - (-t * 0.85).exp();
        match self.part {
            Rolling => {
                // A torus rolls on its rim. Use its placement axis and arc
                // length, keeping the angular and linear velocities coupled.
                let radius = self.half.y.max(0.5);
                // The hub runs along model X. Roll back towards the
                // pursuing cars, keeping the player's exit clear. For
                // a side impact use the open side of the awning.
                let mut dir = self
                    .placement
                    .z_axis
                    .truncate()
                    .with_y(0.)
                    .normalize_or_zero();
                let alignment = dir.dot(f.direction);
                if alignment > 0.2 || (alignment.abs() <= 0.2 && dir.dot(origin - center) < 0.) {
                    dir = -dir;
                }
                let distance = 17. * travel;
                pivot(
                    center,
                    Quat::from_axis_angle(Vec3::Y.cross(dir), distance / radius),
                    down + dir * distance,
                )
            }
            Base | Tower | Sign | Mast | Support | Pump => {
                // Connected tower stages share the ground pivot until they
                // separate. Short supports rotate faster than the mast.
                let tall = matches!(self.part, Base | Tower | Sign);
                let (base, dir) = if tall {
                    (origin, -f.direction)
                } else {
                    (center.with_y(ground), away)
                };
                let length = if tall {
                    12.
                } else {
                    (2. * self.half.y).clamp(1., 8.)
                };
                let time = (length / GRAVITY).sqrt() * 1.18;
                let phase = (t / time).min(1.);
                let rebound = (t - time).max(0.);
                let angle = phase * phase * 1.51
                    - 0.16 * (-rebound * 5.).exp() * (rebound * 14.).sin().abs();
                pivot(
                    base,
                    Quat::from_axis_angle(Vec3::Y.cross(dir), angle),
                    Vec3::ZERO,
                )
            }
            Hull => {
                let forward = self
                    .placement
                    .z_axis
                    .truncate()
                    .with_y(0.)
                    .normalize_or_zero();
                let lean = 0.7 * smooth(t / 1.3);
                pivot(
                    center,
                    Quat::from_axis_angle(forward, lean)
                        * Quat::from_axis_angle(axis, 0.15 * travel),
                    down + away * travel * 3.,
                )
            }
            Roof | Deck | Glass => {
                // Lose support nearest the point of impact first.
                let angle = if self.part == Glass { 0.6 } else { 0.19 };
                let tilt = angle * smooth(t / 0.55) * (1. - 0.84 * smooth((t - 0.7) / 0.65));
                pivot(
                    center,
                    Quat::from_axis_angle(-axis, tilt),
                    down + away * travel * 0.8,
                )
            }
        }
    }
}

fn debris(piece: Fragment, pose: Mat4, previous: Mat4, t: f32, f: &Fall, ground: f32) -> Mat4 {
    let center = pose.transform_point3(piece.local_center);
    let inherited =
        ((center - previous.transform_point3(piece.local_center)) * 100.).clamp_length_max(22.);
    let seed = (piece.marker ^ piece.attribute).wrapping_mul(0x9e37_79b9);
    let side = ((seed >> 16) as f32 / 65535. - 0.5) * 2.;
    let dir = (center - f.contact)
        .with_y(0.)
        .try_normalize()
        .unwrap_or(-f.direction);
    let tangent = Vec3::Y.cross(dir);
    let kick = (80. / piece.mass.max(1.)).sqrt().clamp(0.35, 2.5);
    let velocity = inherited + (dir * 3. + tangent * side * 2. + Vec3::Y * (1.8 + side)) * kick;
    let axis = (tangent + dir * side + Vec3::Y * 0.4).normalize();
    let spin = (2.3 + side) * kick;
    let settle = 1. - (-t * 1.4).exp();
    let rotation = Quat::from_axis_angle(axis, spin * settle);
    // Project the rotated oriented collision box onto the ground normal.
    let basis = glam::Mat3::from_quat(rotation)
        * glam::Mat3::from_mat4(pose)
        * glam::Mat3::from_quat(piece.rotation);
    let support = basis.row(1).abs().dot(piece.half_extents);
    let height = center.y - ground - support;
    let drop = drop_distance(height, velocity.y, t).min(height);
    let translation = velocity.with_y(0.) * ((1. - (-t * 0.78).exp()) / 0.78) - Vec3::Y * drop;
    pivot(center, rotation, translation) * pose
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_vehicle::{Triangle, Vehicle, FIXED_DT};

    #[test]
    fn swept_trigger_rejects_wrong_decks_and_teleports() {
        let world = CollisionWorld::new(vec![Triangle::new(
            Vec3::new(-100., 0., -100.),
            Vec3::new(0., 0., 100.),
            Vec3::new(100., 0., -100.),
        )])
        .unwrap();
        let mut site = Breaker::new(Kind::GasStation, Vec3::ZERO, 0.);
        let mut player = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap().state;
        player.speed = 30.;
        for (a, b) in [
            (Vec3::Z * 9., Vec3::NEG_Z * 9.),
            (Vec3::Y * 5., Vec3::Y * 5. + Vec3::X),
            (Vec3::X * 7., Vec3::X * 7. + Vec3::Z),
        ] {
            player.position = b;
            assert!(!site.trigger(a, player, &world));
        }
        player.position = Vec3::Z * 3.;
        assert!(site.trigger(Vec3::NEG_Z * 3., player, &world));
    }

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn installed_breaker_scene_transforms_and_return() -> Result<()> {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut scene = Scene { meshes: vec![] };
        let mut sites = Sites::load(&root, &mut scene)?;
        let mut owners = 0;
        let mut pieces = 0;
        let mut cues = 0;
        for (id, b) in sites.breakers.iter_mut().enumerate() {
            let track = b.camera.expect("installed WM shot");
            let (origin, heading) = b.anchor;
            let mut moment = super::super::Moment::new(track, origin, heading, b.shot_at());
            let mut elapsed = 0.;
            b.fall = Some(Fall {
                age: 0.,
                direction: Vec3::NEG_Z,
                contact: b.pos,
            });
            let mut frame = nfsmw_render::DrivingFrame {
                camera_eye: [3., 2., 4.],
                camera_target: [0., 1., 0.],
                camera_up: [0., 1., 0.],
                camera_native_fov_turns: Some(12345),
                camera_vertical_fov_degrees: 60.,
                camera_recording_fov: false,
                camera_motion: None,
                speed_kmh: 90.,
                mesh_transforms: Vec::new(),
                brakes: Vec::new(),
                civilian_lights: Vec::new(),
            };
            let chase = frame.camera_eye;
            let mut shots = 0;
            for i in 0..720 {
                if moment.advance(FIXED_DT) {
                    elapsed += FIXED_DT;
                }
                b.fall.as_mut().unwrap().age = elapsed;
                let mut sample = frame.clone();
                moment.apply(&mut sample);
                assert!(Vec3::from(sample.camera_eye).is_finite());
                assert!(
                    Vec3::from(sample.camera_target).distance(Vec3::from(sample.camera_eye)) > 0.01
                );
                if moment.weight() > 0.99 {
                    shots += 1;
                }
                if i % 12 == 0 {
                    let mut out = Vec::new();
                    b.frame(&mut out);
                    for mesh in out {
                        assert!(mesh.mesh_index < scene.meshes.len());
                        let m = Mat4::from_cols_array_2d(&mesh.matrix);
                        assert!(m.is_finite() && m.determinant().abs() > 1e-6);
                    }
                }
            }
            moment.apply(&mut frame);
            assert!(moment.finished() && shots > 340 && elapsed < 5. && elapsed > 3.);
            assert_eq!(frame.camera_eye, chase);
            let n = b.objects.iter().map(|o| o.pieces.len()).sum::<usize>();
            assert!(n > 0, "missing fragments for site {id} {:?}", b.kind);
            owners += b.objects.len();
            pieces += n;
            cues += usize::from(b.shot.is_some());
        }
        assert_eq!(owners, 162);
        assert_eq!(pieces, 682);
        assert_eq!(cues, 37);
        assert!(sites
            .breakers
            .iter()
            .flat_map(|s| &s.objects)
            .flat_map(|o| &o.pulses)
            .any(|(_, origin, p)| origin.is_finite() && p.speed > 0. && p.radius < p.end));
        // Queue a shift during the first skipped simulation tick. It must
        // reach the car exactly once, even with a fractional time budget.
        let b = &sites.breakers[5];
        sites.moment = Some(super::super::Moment::new(
            b.camera.unwrap(),
            b.anchor.0,
            b.anchor.1,
            0.,
        ));
        let mut shift = 1;
        assert!(!sites.simulation_due(FIXED_DT, &mut shift));
        let mut delivered = 0;
        for _ in 0..600 {
            let mut shift = 0;
            if sites.simulation_due(FIXED_DT, &mut shift) {
                delivered += i32::from(shift);
            }
        }
        assert_eq!(delivered, 1);
        assert!(sites.moment.is_none());
        sites.clear();
        let mut reset = Vec::new();
        sites.drain(&mut reset);
        let mut restored = 0;
        for update in reset {
            if let SceneUpdate::InstanceTransforms { transforms, .. } = update {
                restored += transforms.len();
                assert!(transforms
                    .iter()
                    .all(|e| e.visible && e.matrix == Mat4::IDENTITY.to_cols_array_2d()));
            }
        }
        assert_eq!(restored, owners);
        Ok(())
    }
}
