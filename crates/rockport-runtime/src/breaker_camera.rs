//! World-moment shots. The NIS bundle supplies the scene identity; its
//! ZPM_Car1 animation is not the camera. InGameB supplies the two camera
//! endpoints, lens, roll, tangents and shot duration.
use crate::native_chase::native_atan;
use glam::{Quat, Vec3};
use nfsmw_formats::chunk;
use nfsmw_vehicle::CollisionWorld;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(Default)]
pub(crate) struct Cameras {
    tracks: BTreeMap<String, Track>,
    anchors: BTreeMap<String, Vec<(Vec3, f32)>>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Track {
    pub duration: f32,
    eye: [Vec3; 2],
    target: [Vec3; 2],
    tangent: [f32; 2],
    roll: [f32; 2],
    fov: [f32; 2],
    fov_tangent: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_turn_units: u16,
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

// All callers first check the fixed-size enclosing record.
fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn cstr(bytes: &[u8]) -> Option<&str> {
    std::str::from_utf8(&bytes[..bytes.iter().position(|&b| b == 0)?]).ok()
}

fn scene_matches(bytes: &[u8], name: &str, key: u32) -> bool {
    let mut found = false;
    chunk::walk(bytes, 4, 64, |c, _| {
        if c.id == 0x37030 {
            if found
                || c.payload.len() < 64
                || word(c.payload, 0) != key
                || cstr(&c.payload[4..32]) != Some(name)
            {
                return Err(nfsmw_formats::Error("mismatched NIS scene"));
            }
            found = true;
        }
        Ok(())
    })
    .is_ok()
        && found
}

// speed.exe 0x4491e0 looks up the scene in 0x37070, then hashes
// its marker kind from the 28-byte records at 0x8930b0. No site
// coordinates are embedded in the host.
fn marker_key(class: u32) -> Option<u32> {
    let name = match class {
        1 => "GasStationMoment",
        2 => "FirehallMoment",
        4 => "WaterTowerMoment",
        5 => "PorchCollapseMoment",
        6 => "SignageCollapseMoment",
        7 => "ScaffoldingCollapseMoment",
        9 => "FishMarketMoment",
        10 => "BoatKnockdownMoment",
        15 => "PoliceStationGroundMoment",
        16 => "DriveInMoment",
        17 => "TrailerParkMoment",
        18 => "TorusRoofMoment",
        19 => "AmphitheatreMoment",
        20 => "StripMallMoment",
        _ => return None,
    };
    Some(name.bytes().fold(u32::MAX, |h, b| {
        h.wrapping_mul(33).wrapping_add(u32::from(b))
    }))
}

impl Cameras {
    pub fn load(root: &Path) -> io::Result<Self> {
        let bytes = fs::read(root.join("GLOBAL/InGameB.bun"))?;
        let mut directory = None;
        let mut moments = None;
        let mut shots = BTreeMap::new();
        // 0x4788e0 -> 0x4787c0 registers the 0x8003b200 family. Only
        // single-track, single-shot records are used by the WM scenes.
        chunk::walk(&bytes, 16, 100_000, |c, _| {
            match c.id {
                0x37060 => directory = Some(c.payload),
                0x37070 => moments = Some(c.payload),
                0x3b210 if c.payload.len() == 0xb4 => {
                    shots.insert(word(c.payload, 0), c.payload);
                }
                _ => {}
            }
            Ok(())
        })
        .map_err(io::Error::other)?;
        let d = directory
            .filter(|d| d.len() == 0x4808)
            .ok_or_else(|| invalid("missing NIS directory"))?;
        // Two fixed capacity arrays. The high byte of the flags selects
        // one 64-byte filename in the second table.
        let count = word(d, 0) as usize;
        let files = word(d, 0x804) as usize;
        if count > 256 || files > 256 {
            return Err(invalid("invalid NIS directory counts"));
        }
        let mut cameras = Self::default();
        let m = moments
            .filter(|m| m.len() == 0x1054)
            .ok_or_else(|| invalid("missing NIS moment table"))?;
        let rows = word(m, 0x14) as usize;
        if rows > (m.len() - 0xc9c) / 8 {
            return Err(invalid("invalid NIS moment count"));
        }
        let mut classes = BTreeMap::new();
        for row in d[4..4 + count * 8].chunks_exact(8) {
            let slot = row[7] as usize;
            if slot >= files {
                continue;
            }
            let offset = 0x808 + slot * 64;
            let Some(name) = cstr(&d[offset..offset + 64])
                .and_then(|s| s.strip_prefix("NIS\\Scene_"))
                .and_then(|s| s.strip_suffix("_BundleB.bun"))
                .filter(|s| s.starts_with("WM") && s.bytes().all(|c| c.is_ascii_alphanumeric()))
            else {
                continue;
            };
            let key = word(row, 0);
            let Some(track) = shots.get(&key).and_then(|p| Track::parse(p)) else {
                continue;
            };
            let path = root.join("NIS").join(format!("Scene_{name}_BundleB.bun"));
            // Other locations remain usable if a single bundle is absent.
            if fs::metadata(&path).is_ok_and(|m| m.len() <= 64 * 1024)
                && fs::read(path).is_ok_and(|b| scene_matches(&b, name, key))
            {
                if let Some(class) = m[0xc9c..]
                    .chunks_exact(8)
                    .take(rows)
                    .find(|c| word(c, 0) == key)
                    .and_then(|c| marker_key(word(c, 4)))
                {
                    classes.insert(class, name);
                }
                cameras.tracks.insert(name.to_owned(), track);
            }
        }
        let track = fs::read(root.join("TRACKS/L2RA.BUN"))?;
        for chunk in chunk::Chunks::new(&track) {
            let c = chunk.map_err(io::Error::other)?;
            if c.id != 0x34146 {
                continue;
            }
            let skip = (c.offset + 8).wrapping_neg() & 15;
            let data = c
                .payload
                .get(skip..)
                .ok_or_else(|| invalid("missing track markers"))?;
            if data.len() % 48 != 0 {
                return Err(invalid("incomplete track markers"));
            }
            for row in data.chunks_exact(48) {
                let Some(&name) = classes.get(&word(row, 8)) else {
                    continue;
                };
                let f = |i| f32::from_bits(word(row, i));
                let origin = Vec3::new(f(16), f(24), -f(20));
                if origin.is_finite() {
                    let angle = (word(row, 32) & 0xffff) as f32 * TAU / 65536.;
                    cameras
                        .anchors
                        .entry(name.to_owned())
                        .or_default()
                        .push((origin, angle));
                }
            }
        }
        Ok(cameras)
    }

    /// The trigger marker and film origin are distinct even when their
    /// headings agree. Use the wrapped turn penalty from 0x44928f and
    /// the acceptance limit at 0x6f54c2. 0x4470ad subtracts a quarter
    /// turn when building the local-to-world camera rotation.
    pub fn anchor(&self, name: &str, position: Vec3, heading: f32) -> Option<(Vec3, f32)> {
        self.anchors
            .get(name)?
            .iter()
            .filter_map(|&(point, angle)| {
                let turns = (angle - heading) / TAU;
                let score = point.distance(position) + 25. * (turns - turns.round()).abs();
                (score < 75.).then_some((score, point, angle - FRAC_PI_2))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, point, angle)| (point, angle))
    }

    pub fn get(&self, name: &str) -> Option<Track> {
        self.tracks.get(name).copied()
    }
}

// 0x482578 doubles the original integer half-angle. 0x46d620 obtains
// the two angular derivatives by nudging each focal length by 1% of
// its tangent before converting to the 16-bit angle domain.
fn lens_angle(mm: f32) -> f32 {
    2. * f32::from(native_atan(mm, f32::from_bits(0x417f_5c2a)))
}

impl Track {
    fn parse(p: &[u8]) -> Option<Self> {
        if p.len() != 0xb4
            || word(p, 4) != 1
            || word(p, 0x1c) & 0xffff != 1
            || !matches!(p[0x30], 13 | 14)
            || p[0x34..0x36] != [3, 3]
        {
            return None;
        }
        let f = |i| f32::from_bits(word(p, i));
        let point = |i| Vec3::new(f(i), f(i + 8), -f(i + 4));
        let duration = f(0x18);
        let eye = [point(0x4c), point(0x58)];
        let target = [point(0x64), point(0x70)];
        let tangent = [f(0x44), f(0x48)];
        let roll = [f(0x7c), f(0x80)];
        let lens = [f(0x84), f(0x88)];
        if !(0.1..=15.).contains(&duration)
            || !eye
                .into_iter()
                .chain(target)
                .all(|v| v.length_squared() <= 256. * 256.)
            || !roll.iter().all(|a| a.abs() <= 1.)
            || !tangent.iter().all(|s| (0.0..=2.).contains(s))
            || !lens.iter().all(|mm| (8.0..=250.).contains(mm))
        {
            return None;
        }
        // The interpolated sight line is linear in s. Reject a track
        // that would pass through zero between otherwise valid endpoints.
        let start = target[0] - eye[0];
        let delta = target[1] - eye[1] - start;
        let closest = (-start.dot(delta) / delta.length_squared().max(1e-12_f32)).clamp(0., 1.);
        if (start + closest * delta).length_squared() < 1e-4_f32 {
            return None;
        }
        let fov = lens.map(lens_angle);
        let fov_tangent = std::array::from_fn(|i| {
            let delta = (lens[1] - lens[0]) * tangent[i];
            (lens_angle(lens[i] + 0.01 * delta) - fov[i]) * 100.
        });
        Some(Self {
            duration,
            eye,
            target,
            tangent,
            roll,
            fov,
            fov_tangent,
        })
    }

    /// 0x47edb0/0x47ee00 call 0x47b300 for both mode-3 tracks. Adjust
    /// endpoints once, so changes to resident geometry cannot move a shot.
    pub fn grounded(mut self, world: &CollisionWorld, origin: Vec3, heading: f32) -> Self {
        let rotation = Quat::from_rotation_y(heading);
        let base = world.ground_height(origin, 4., 30.).unwrap_or(origin.y);
        for p in self.eye.iter_mut().chain(&mut self.target) {
            let point = origin + rotation * *p;
            if let Some(y) = world.ground_height(point, 4., 60.) {
                p.y += y - base;
            }
        }
        self
    }

    pub fn sample(&self, seconds: f32, origin: Vec3, heading: f32) -> Pose {
        let t = (seconds.max(0.) / self.duration).min(1.);
        // 0x47f82c..0x47f98f scales each endpoint difference by its
        // outgoing/incoming tangent when there are no adjacent shots.
        let end = t * t * (3. - 2. * t);
        let start_slope = t * (1. - t) * (1. - t);
        let end_slope = t * t * (t - 1.);
        let s = end + start_slope * self.tangent[0] + end_slope * self.tangent[1];
        let rotation = Quat::from_rotation_y(heading);
        let point = |[a, b]: [Vec3; 2]| origin + rotation * a.lerp(b, s);
        let eye = point(self.eye);
        let target = point(self.target);
        let forward = (target - eye)
            .try_normalize()
            .unwrap_or(rotation * Vec3::NEG_Z);
        let right = forward
            .cross(Vec3::Y)
            .try_normalize()
            .unwrap_or(rotation * Vec3::X);
        // 0x4835b4 samples roll in turns, then quantizes to 16 bits.
        let roll = self.roll[0] + s * (self.roll[1] - self.roll[0]);
        let radians = (roll * 65536.).trunc() * (TAU / 65536.);
        let up = Quat::from_axis_angle(forward, radians) * right.cross(forward);
        let fov = self.fov[0]
            + end * (self.fov[1] - self.fov[0])
            + start_slope * self.fov_tangent[0]
            + end_slope * self.fov_tangent[1];
        Pose {
            eye,
            target,
            up,
            fov_turn_units: fov.clamp(1., 32767.) as u16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_shapes_and_singular_shots() {
        let mut p = [0; 0xb4];
        p[4] = 1;
        p[0x1c] = 1;
        p[0x30] = 13;
        p[0x34..0x36].copy_from_slice(&[3, 3]);
        for (i, v) in [
            (0x18, 3_f32),
            (0x84, 24.),
            (0x88, 24.),
            (0x68, 4.),
            (0x74, 5.),
        ] {
            p[i..i + 4].copy_from_slice(&v.to_le_bytes());
        }
        assert!(Track::parse(&p).is_some());
        assert!(Track::parse(&p[..0xb3]).is_none());
        p[0x74..0x78].copy_from_slice(&(-5_f32).to_le_bytes());
        assert!(Track::parse(&p).is_none());
        p[0x74..0x78].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(Track::parse(&p).is_none());
        assert!(!scene_matches(&[], "WMBoat", 0));
    }

    #[test]
    #[ignore = "requires the installed World Moment scenes via NFS_MW_ROOT"]
    fn installed_world_moment_shots() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let c = Cameras::load(&root).unwrap();
        assert_eq!(c.tracks.len(), 14);
        assert_eq!(c.anchors.len(), 14);
        assert_eq!(c.anchors.values().map(Vec::len).sum::<usize>(), 36);
        let (origin, angle) = c
            .anchor("WMBoat", Vec3::new(4444.62, 7.10, -44.89), 0.)
            .unwrap();
        assert!(origin.distance(Vec3::new(4443.2, 7.2, -42.8)) < 0.1);
        assert!((angle + 70_f32.to_radians()).abs() < 0.001);
        assert!(c.anchor("WMBoat", Vec3::ZERO, 0.).is_none());
        let gas = c.get("WMGasStation").unwrap();
        assert_eq!(gas.duration, 3.);
        let origin = Vec3::new(20., 5., -30.);
        let first = gas.sample(-0.25, origin, 0.);
        assert!(first.eye.distance(origin + Vec3::new(-4.824, 5.223, 8.368)) < 0.002);
        assert_eq!(first.fov_turn_units, 12240);
        let last = gas.sample(5., origin, 0.);
        assert!(
            last.target
                .distance(origin + Vec3::new(0.195, 3.021, -2.583))
                < 0.002
        );
        let tower = c.get("WMWaterTower").unwrap();
        let shot = tower.sample(0., origin, std::f32::consts::FRAC_PI_2);
        assert!(
            shot.eye
                .distance(origin + Vec3::new(-29.193, 4.218, -24.838))
                < 0.002
        );
        assert_eq!(
            c.get("WMTorusRoofShop")
                .unwrap()
                .sample(0., origin, 0.)
                .fov_turn_units,
            4368
        );
        for (name, track) in &c.tracks {
            for frame in 0..=100 {
                let pose = track.sample(track.duration * frame as f32 / 100., origin, 1.);
                let look = (pose.target - pose.eye).normalize();
                assert!(look.dot(pose.up).abs() < 0.0001, "{name} frame {frame}");
                assert!(pose.up.is_normalized());
                assert!((4000..=12500).contains(&pose.fov_turn_units));
            }
        }
    }
}
