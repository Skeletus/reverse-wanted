//! Free-roam pursuit sites and world moment presentation.
use super::PoliceCar;
use crate::pursuit_director::{Director, Phase};
use glam::{Mat4, Vec2, Vec3};
use nfsmw_formats::{chunk::Chunks, event_barriers};
use nfsmw_render::{hud::MapState, InstanceTransform, MeshTransform, Scene, SceneUpdate};
use nfsmw_vehicle::{CollisionWorld, State};
use std::path::Path;

#[path = "pursuit_sites/beacon.rs"]
mod beacon;
#[path = "pursuit_sites/breaker.rs"]
mod breaker;
#[path = "pursuit_sites/moment.rs"]
mod moment;
use crate::breaker_catalog::Kind;
use breaker::Breaker;
use moment::Moment;

#[derive(Default)]
pub(super) struct Sites {
    pub(super) bridge: Option<crate::racing::BridgeDoor>,
    breakers: Vec<Breaker>,
    moment: Option<Moment>,
    pending_shift: i8,
    restore: Vec<usize>,
    pub effects: Vec<(String, Vec3, u32, f32)>,
    pub pulses: Vec<(Vec3, crate::breaker_sequence::Pulse)>,
    spots: Vec<Spot>,
    gates: Vec<(Vec3, f32)>,
    beacons: Vec<(usize, Vec3)>,
    show_shelters: bool,
    previous: Option<Vec3>,
    at_spot: bool,
    at_gate: bool,
    pub hiding: bool,
    pub safehouse: bool,
    pub triggered: u32,
    pub disabled: u32,
}

struct Spot {
    center: Vec3,
    outline: Vec<Vec2>,
}

// The renderer keeps only the newest list for each disk owner. Preserve
// other dynamic props and breakers when applying a scenery group change.
fn submit_instance(updates: &mut Vec<SceneUpdate>, disk: u32, t: InstanceTransform) {
    if let Some(list) = updates.iter_mut().rev().find_map(|u| match u {
        SceneUpdate::InstanceTransforms { id, transforms } if *id == disk => Some(transforms),
        _ => None,
    }) {
        if let Some(existing) = list
            .iter_mut()
            .find(|e| e.scene == t.scene && e.instance == t.instance)
        {
            *existing = t;
        } else {
            list.push(t);
        }
    } else {
        updates.push(SceneUpdate::InstanceTransforms {
            id: disk,
            transforms: vec![t],
        });
    }
}

impl Spot {
    fn contains(&self, position: Vec3) -> bool {
        if (self.center.y - position.y).abs() > 3.5 {
            return false;
        }
        let p = Vec2::new(position.x, position.z);
        let mut inside = false;
        let mut a = *self.outline.last().unwrap();
        for &b in &self.outline {
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
                inside = !inside;
            }
            a = b;
        }
        inside
    }
}

fn word(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
}

fn number(data: &[u8], offset: usize) -> Result<f32, String> {
    let value = f32::from_bits(word(data, offset));
    value
        .is_finite()
        .then_some(value)
        .ok_or_else(|| "Invalid pursuit location".to_string())
}

fn read_spots(mut records: &[u8]) -> Result<Vec<Spot>, String> {
    let mut spots = Vec::new();
    while !records.is_empty() {
        let header = records.get(..68).ok_or("Truncated track region")?;
        let packed = word(header, 64);
        let size = (packed >> 16) as usize;
        let count = (packed & 0xffff) as usize;
        if size != 68 + count * 8 || size > records.len() {
            return Err("Invalid track polygon".into());
        }
        if word(header, 0) == 8 {
            if count < 3 {
                return Err("Incomplete hiding spot".into());
            }
            let center = Vec3::new(number(header, 4)?, number(header, 20)?, -number(header, 8)?);
            let mut outline = Vec::with_capacity(count);
            for pair in records[68..size].chunks_exact(8) {
                outline.push(Vec2::new(number(pair, 0)?, -number(pair, 4)?));
            }
            spots.push(Spot { center, outline });
        }
        records = &records[size..];
    }
    Ok(spots)
}

impl Sites {
    pub(super) fn limit_safehouses(&mut self, sites: &[crate::career::Site]) {
        let unlocked = |p: Vec3| sites.iter().any(|s| s.kind == crate::career::SiteKind::Safehouse
            && crate::career::point(s.gate).distance_squared(p) < 1.);
        self.beacons.retain(|(_, p)| !self.gates.iter().any(|(g, _)| g == p) || unlocked(*p));
        self.gates.retain(|(p, _)| unlocked(*p));
    }
    pub fn load(root: &Path, scene: &mut Scene) -> Result<Self, String> {
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).map_err(|e| e.to_string())?;
        let gameplay =
            std::fs::read(root.join("GLOBAL/gameplay.bin")).map_err(|e| e.to_string())?;
        let mut sites = Self::default();
        for chunk in Chunks::new(&track) {
            let chunk = chunk.map_err(|e| e.to_string())?;
            match chunk.id {
                0x8003_4147 => {
                    for sub in Chunks::new(chunk.payload) {
                        let sub = sub.map_err(|e| e.to_string())?;
                        if sub.id == 0x0003_414a {
                            sites.spots.extend(read_spots(sub.payload)?);
                        }
                    }
                }
                0x0003_4146 => {
                    let skip = (16 - (chunk.offset + 8) % 16) % 16;
                    let rows = chunk
                        .payload
                        .get(skip..)
                        .ok_or("Missing track markers")?
                        .chunks_exact(48);
                    if !rows.remainder().is_empty() {
                        return Err("Incomplete track marker".into());
                    }
                    for row in rows.filter(|row| word(row, 8) == 0xec90_a22a) {
                        let pos = Vec3::new(number(row, 16)?, number(row, 24)?, -number(row, 20)?);
                        let heading =
                            (word(row, 32) & 0xffff) as f32 * std::f32::consts::TAU / 65536.;
                        let kind = Kind::from_marker(sites.breakers.len())
                            .ok_or("Unexpected breaker marker")?;
                        sites.breakers.push(Breaker::new(kind, pos, heading));
                    }
                }
                _ => {}
            }
        }
        Breaker::load(root, &track, &mut sites.breakers, scene).map_err(|e| e.to_string())?;
        sites.gates = event_barriers::safehouses(&gameplay)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|([x, y, z], radius)| (Vec3::new(x, z, -y), radius))
            .collect();
        // The renderer shares geometry for each named slot. Only nearby
        // beacons receive transforms while the player can actually hide.
        let hide = beacon::beacon(false);
        let home = beacon::beacon(true);
        for (position, mesh) in sites
            .spots
            .iter()
            .map(|p| (p.center, &hide))
            .chain(sites.gates.iter().map(|g| (g.0, &home)))
        {
            sites.beacons.push((scene.meshes.len(), position));
            scene.meshes.push(mesh.clone());
        }
        Ok(sites)
    }

    pub fn update(
        &mut self,
        dt: f32,
        player: State,
        cars: &mut [PoliceCar],
        world: &CollisionWorld,
    ) {
        let pos = player.position;
        let previous = self.previous.replace(pos).unwrap_or(pos);
        let speed = player.velocity.length().max(player.speed.abs());
        self.at_spot = speed < 2. && self.spots.iter().any(|spot| spot.contains(pos));
        self.at_gate = speed < 5.
            && self
                .gates
                .iter()
                .any(|(center, radius)| pos.distance_squared(*center) < radius * radius);
        for site in &mut self.breakers {
            if site.trigger(previous, player, world) {
                self.triggered += 1;
                if self.moment.is_none() {
                    if let Some(track) = site.camera {
                        let (origin, heading) = site.anchor;
                        self.moment = Some(Moment::new(
                            track.grounded(world, origin, heading),
                            origin,
                            heading,
                            site.shot_at(),
                        ));
                    }
                }
            }
            self.disabled += site.advance(dt, cars, world, &mut self.effects, &mut self.pulses);
        }
    }

    pub fn simulation_due(&mut self, dt: f32, shift: &mut i8) -> bool {
        let Some(moment) = self.moment.as_mut() else {
            return true;
        };
        let due = moment.advance(dt);
        // A gear press is delivered for exactly one input tick. Keep it
        // until the next full physics tick when playback skips a step.
        if *shift != 0 {
            self.pending_shift = *shift;
        }
        if due {
            *shift = std::mem::take(&mut self.pending_shift);
        }
        if moment.finished() {
            self.moment = None;
        }
        due
    }
    pub fn camera_weight(&self) -> f32 {
        self.moment.as_ref().map_or(0., Moment::weight)
    }
    pub fn view(&self, chase: crate::breaker_camera::Pose) -> crate::breaker_camera::Pose {
        self.moment
            .as_ref()
            .and_then(|m| m.blend(chase))
            .unwrap_or(chase)
    }
    pub fn camera(&self, frame: &mut nfsmw_render::DrivingFrame) {
        if let Some(moment) = &self.moment {
            moment.apply(frame);
        }
    }
    pub fn submit(&self, updates: &mut Vec<nfsmw_render::SceneUpdate>) {
        for (i, b) in self.breakers.iter().enumerate() {
            if b.active() || self.restore.contains(&i) {
                b.submit(updates);
            }
        }
        if let Some(door) = self.bridge.as_ref().filter(|door| door.open || door.dirty) {
            for (disk, transform) in door.transforms() {
                submit_instance(updates, disk, transform);
            }
        }
    }
    pub fn drain(&mut self, updates: &mut Vec<nfsmw_render::SceneUpdate>) {
        self.submit(updates);
        self.restore.clear();
        if let Some(door) = &mut self.bridge {
            door.dirty = false;
        }
    }
    pub fn shelter(&mut self, director: &mut Director, visible: bool, dt: f32) {
        let eligible = !visible && director.phase() == Phase::Cooldown;
        self.show_shelters = eligible;
        self.hiding = eligible && self.at_spot;
        self.safehouse = eligible && self.at_gate;
        if self.hiding || self.safehouse {
            director.shelter(self.safehouse, dt);
        }
    }

    pub fn clear(&mut self) {
        self.previous = None;
        self.show_shelters = false;
        self.at_spot = false;
        self.at_gate = false;
        self.hiding = false;
        self.safehouse = false;
        self.moment = None;
        self.pending_shift = 0;
        self.effects.clear();
        self.pulses.clear();
        for (i, site) in self.breakers.iter_mut().enumerate() {
            if site.active() && !self.restore.contains(&i) {
                self.restore.push(i);
            }
            site.clear();
        }
    }

    pub fn reset(&mut self) {
        self.clear();
        self.triggered = 0;
        self.disabled = 0;
    }

    pub fn markers(&self, map: &mut MapState, player: Vec3) {
        nearest(
            player,
            &mut map.breakers,
            self.breakers.iter().filter(|b| b.intact()).map(|b| b.pos),
        );
        nearest(
            player,
            &mut map.hiding_spots,
            self.spots.iter().map(|s| s.center),
        );
        nearest(player, &mut map.safehouses, self.gates.iter().map(|g| g.0));
    }

    pub fn frame(&self, out: &mut Vec<MeshTransform>, elapsed: f32) {
        let Some(player) = self.previous else { return };
        for site in &self.breakers {
            if site.pos.distance_squared(player) < 220. * 220. {
                site.frame(out);
            }
        }
        if self.show_shelters {
            for &(mesh_index, point) in &self.beacons {
                let delta = player - point;
                if !(4. * 4. ..=160. * 160.).contains(&delta.length_squared()) {
                    continue;
                }
                let lift = 2.4 + 0.16 * (elapsed * 3.4).sin();
                let matrix = Mat4::from_translation(point + Vec3::Y * lift)
                    * Mat4::from_rotation_y(delta.x.atan2(delta.z));
                out.push(MeshTransform {
                    mesh_index,
                    matrix: matrix.to_cols_array_2d(),
                });
            }
        }
    }
}

fn nearest<const N: usize>(
    player: Vec3,
    out: &mut [Option<[f32; 2]>; N],
    points: impl Iterator<Item = Vec3>,
) {
    let mut distances = [f32::INFINITY; N];
    out.fill(None);
    for point in points {
        let d = player.distance_squared(point);
        let Some(index) = distances.iter().position(|&v| d < v) else {
            continue;
        };
        distances[index..].rotate_right(1);
        out[index..].rotate_right(1);
        distances[index] = d;
        out[index] = Some([point.x, point.z]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_vehicle::{Triangle, Vehicle};

    fn flat() -> CollisionWorld {
        CollisionWorld::new(vec![Triangle::new(
            Vec3::new(-100., 0., -100.),
            Vec3::new(0., 0., 100.),
            Vec3::new(100., 0., -100.),
        )])
        .unwrap()
    }

    #[test]
    fn crossing_breaks_once_and_disables_only_nearby_cars() {
        let world = flat();
        let mut sites = Sites {
            breakers: vec![Breaker::new(Kind::GasStation, Vec3::ZERO, 0.)],
            ..Default::default()
        };
        let mut cars = [0., 10.].map(|x| PoliceCar {
            slot: x as usize,
            vehicle: Vehicle::spawn(&world, Vec3::new(x, 0., 3.), 0.).unwrap(),
            controller: crate::police_driving::Controller::staggered(0),
            patrol: crate::pursuit_grounds::Patrol::new(
                crate::pursuit_grounds::FLEET[0],
                vec![],
                vec![],
                vec![],
            ),
            previous: None,
            parts: vec![],
        });
        let mut player = cars[0].vehicle.state;
        player.speed = 30.;
        sites.update(0.01, player, &mut cars, &world);
        player.position.z = -2.;
        sites.update(0.01, player, &mut cars, &world);
        assert_eq!((sites.triggered, sites.disabled), (1, 0));
        for _ in 0..100 {
            sites.update(0.01, player, &mut cars, &world);
        }
        assert_eq!((sites.triggered, sites.disabled), (1, 1));
        assert_eq!(cars[0].patrol.status.damage, 1.);
        assert_eq!(cars[1].patrol.status.damage, 0.);
        let mut map = MapState::default();
        sites.markers(&mut map, player.position);
        assert!(map.breakers[0].is_none());
        sites.clear();
        sites.markers(&mut map, player.position);
        assert_eq!(map.breakers[0], Some([0., 0.]));
        assert_eq!(sites.triggered, 1);
        sites.reset();
        assert_eq!((sites.triggered, sites.disabled), (0, 0));
    }

    #[test]
    fn inconsistent_region_lengths_are_rejected() {
        let mut header = [0; 68];
        assert!(read_spots(&header).is_err());
        header[0] = 8;
        header[64] = 4;
        header[66] = 100;
        assert!(read_spots(&header).is_err());
    }

    #[test]
    fn shelter_requires_low_speed_and_correct_deck() {
        let world = flat();
        let mut sites = Sites {
            spots: vec![Spot {
                center: Vec3::ZERO,
                outline: vec![-Vec2::X, Vec2::Y, Vec2::X, -Vec2::Y],
            }],
            gates: vec![(Vec3::X * 9., 7.)],
            ..Default::default()
        };
        let mut player = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap().state;
        sites.update(0.01, player, &mut [], &world);
        assert!(sites.at_spot && !sites.at_gate);
        player.velocity = Vec3::Z * 4.;
        sites.update(0.01, player, &mut [], &world);
        assert!(!sites.at_spot);
        player.velocity = Vec3::ZERO;
        player.position = Vec3::Y * 5.;
        sites.update(0.01, player, &mut [], &world);
        assert!(!sites.at_spot);
        player.position = Vec3::X * 9.;
        sites.update(0.01, player, &mut [], &world);
        assert!(sites.at_gate && !sites.at_spot);
    }

    #[test]
    #[ignore = "requires installed game via NFS_MW_ROOT"]
    fn installed_free_roam_breaker_and_pursuit_credit() -> nfsmw_render::Result<()> {
        use crate::police_spawn::Phase as DispatchPhase;
        use nfsmw_render::{Driver, DrivingInput};
        use nfsmw_vehicle::{forward, FIXED_DT};

        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let (mut scene, mut drive, _) = crate::drive::load(&root)?;
        drive.enable_rockport(&root, &mut scene)?;
        drive.configure_ambient_police(&root, &mut scene)?;

        // Approach the gas pumps at marker 13 from the same lane in each run.
        let site = drive.sites.breakers[13].pos;
        let marker = Some([site.x, site.z]);
        let yaw = 4.92456;
        let start = site - forward(yaw) * 4.5 + Vec3::Y * 0.55;
        drive.vehicle.diagnostic_place_native(start, yaw)?;
        drive.update_camera(1.);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            drive.headless_stream_poll();
            if drive.streaming_ready() {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "gas station did not load"
            );
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        for phase in [
            Some(DispatchPhase::Waiting),
            Some(DispatchPhase::Patrolling),
            Some(DispatchPhase::Pursuing),
            None,
        ] {
            drive.reset();
            let pursuing = phase == Some(DispatchPhase::Pursuing);
            match phase {
                Some(DispatchPhase::Waiting) => {}
                Some(DispatchPhase::Patrolling) => {
                    drive.elapsed += 2.1;
                    drive.police_population_tick();
                }
                Some(DispatchPhase::Pursuing) => {
                    drive.diagnostic_breaker_approach()?;
                    assert_eq!(drive.hud_frame().map.unwrap().breakers[0], marker);
                }
                None => drive.police_scenario = None,
            }
            drive
                .vehicle
                .diagnostic_initial_motion(forward(yaw) * 18., Vec3::ZERO)?;
            let mut saw_shot = false;
            for _ in 0..600 {
                drive.step(DrivingInput::default(), FIXED_DT);
                let hud = drive.hud_frame();
                if !saw_shot && hud.cinematic > 0.99 {
                    assert_ne!(drive.frame().camera_eye, drive.camera_eye.to_array());
                    saw_shot = true;
                }
                assert_eq!(hud.pursuit.is_some(), pursuing);
            }
            assert_eq!(drive.ambient_police_status().map(|s| s.phase), phase);
            assert_eq!((drive.sites.triggered, drive.sites.disabled), (1, 0));
            assert!(saw_shot && drive.hud_frame().cinematic == 0.);
            assert!(!drive.sites.breakers[13].intact());
            if let Some(career) = drive.pursuit_career() {
                if pursuing {
                    assert!(career.cost_to_state > 0);
                } else {
                    assert_eq!(
                        (career.cost_to_state, career.infractions, career.bounty),
                        (0, 0, 0)
                    );
                }
            }
            if phase == Some(DispatchPhase::Waiting) {
                // Starting a pursuit must neither rebuild the site under the
                // player nor award credit for an earlier hit.
                drive.diagnostic_breaker_approach()?;
                drive.step(DrivingInput::default(), FIXED_DT);
                assert_eq!(drive.pursuit_career().unwrap().cost_to_state, 0);
            }
            if drive.hud_frame().pursuit.is_some() {
                assert!(!drive.hud_frame().map.unwrap().breakers.contains(&marker));
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires installed game via NFS_MW_ROOT"]
    fn installed_pursuit_landmarks_and_cooldown() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut scene = Scene { meshes: Vec::new() };
        let mut sites = Sites::load(&root, &mut scene)?;
        assert_eq!(
            (sites.breakers.len(), sites.spots.len(), sites.gates.len()),
            (37, 34, 4)
        );
        assert!(sites.spots.iter().all(|spot| spot.contains(spot.center)));
        assert!(sites.gates.iter().all(|g| g.1 == 7.));
        assert!(
            sites.gates[0]
                .0
                .distance(Vec3::new(1777.09, 147.79, -2503.47))
                < 0.1
        );
        let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
        let mut director = Director::free_roam(&attributes)?;
        let unseen = crate::pursuit_director::Observation {
            visible: false,
            nearest: f32::INFINITY,
            nearby: 0,
            speed: 0.,
        };
        let mut player = Vehicle::spawn(&flat(), Vec3::ZERO, 0.)?.state;
        player.position = sites.spots[0].center;
        sites.update(0.01, player, &mut [], &flat());
        for _ in 0..200 {
            director.tick(1. / 15., unseen, 0, 0);
        }
        assert_eq!(director.phase(), Phase::Cooldown);
        let before = director.status(0, 0).cooldown_progress;
        sites.shelter(&mut director, false, 1.);
        assert!(sites.hiding);
        director.tick(1. / 15., unseen, 0, 0);
        assert!(director.status(0, 0).cooldown_progress - before > 0.14);
        player.position = sites.gates[0].0;
        sites.update(0.01, player, &mut [], &flat());
        sites.shelter(&mut director, true, 0.01);
        assert_eq!(director.phase(), Phase::Cooldown);
        sites.shelter(&mut director, false, 0.01);
        assert!(sites.safehouse);
        assert_eq!(director.phase(), Phase::Escaped);
        Ok(())
    }
}
