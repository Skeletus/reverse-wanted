//! EndingNis04. All overrides apply only to presentation copies of a paused
//! frame. No physics actor, saved pose, camera preference or stream is changed.
use super::decoder::bounded;
use glam::{Mat4, Quat, Vec3};
use nfsmw_formats::chunk;
use nfsmw_render::DrivingFrame;
use std::{collections::BTreeMap, fs::File, path::Path, time::Instant};

type Result<T> = std::result::Result<T, String>;
fn field(d: &[u8], p: usize, n: usize) -> Result<&[u8]> {
    d.get(p..p.saturating_add(n))
        .ok_or_else(|| "Truncated ending asset".into())
}
fn word(d: &[u8], p: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(field(d, p, 4)?.try_into().unwrap()) as usize)
}
fn half(d: &[u8], p: usize) -> Result<usize> {
    Ok(u16::from_le_bytes(field(d, p, 2)?.try_into().unwrap()) as usize)
}
fn float(d: &[u8], p: usize) -> Result<f32> {
    let f = f32::from_bits(word(d, p)? as u32);
    if !f.is_finite() || f.abs() > 1e5 {
        return Err("Invalid ending sample".into());
    }
    Ok(f)
}
fn load(root: &Path, name: &str) -> Result<Vec<u8>> {
    bounded(
        File::open(root.join(name)).map_err(|e| e.to_string())?,
        4 * 1024 * 1024,
    )
}

struct Shot {
    at: f32,
    relative: bool,
    eye: [Vec3; 2],
    target: [Vec3; 2],
    lens: [f32; 2],
    roll: [f32; 2],
}
impl Shot {
    fn read(p: &[u8]) -> Result<Self> {
        let vec = |i: usize| -> Result<Vec3> {
            Ok(Vec3::new(float(p, i)?, float(p, i + 8)?, -float(p, i + 4)?))
        };
        let at = float(p, 16)?;
        let lens = [float(p, 84)?, float(p, 88)?];
        if p[0] != 13
            || p[4] != p[5]
            || p[4] > 1
            || !(0.0..1.0).contains(&at)
            || lens.iter().any(|x| !(8.0..=250.).contains(x))
        {
            return Err("Unsupported ending camera".into());
        }
        Ok(Self {
            at,
            relative: p[4] == 0,
            eye: [vec(28)?, vec(40)?],
            target: [vec(52)?, vec(64)?],
            roll: [float(p, 76)?, float(p, 80)?],
            lens,
        })
    }
}

struct Actor {
    meshes: Vec<usize>,
    positions: Vec<Vec3>,
    rotations: Vec<Quat>,
}
impl Actor {
    fn pose(&self, elapsed: f32, frames: usize) -> (Vec3, Quat) {
        let sample = (elapsed * frames as f32 - frames.saturating_sub(self.positions.len()) as f32)
            .clamp(0., (self.positions.len() - 1) as f32);
        let i = sample as usize;
        let j = (i + 1).min(self.positions.len() - 1);
        let pos = self.positions[i].lerp(self.positions[j], sample.fract());
        let dir = self.rotations[i].slerp(self.rotations[j], sample.fract());
        (pos, dir)
    }
}

// Offsets in the ELF relocation table are section-relative. Read the motion
// channel directory in .data without mapping or executing any embedded code.
fn actors(elf: &[u8], meshes: Vec<Vec<usize>>) -> Result<Vec<Actor>> {
    if !elf.starts_with(b"\x7fELF\x01\x01") || half(elf, 46)? != 40 {
        return Err("Unsupported motion container".into());
    }
    let section = field(elf, word(elf, 32)? + 40, 40)?;
    let data = field(elf, word(section, 16)?, word(section, 20)?)?;
    let index = field(data, data.len().saturating_sub(32), 32)?;
    let n = word(index, 4)?;
    if !(1..=128).contains(&n) {
        return Err("Invalid motion table".into());
    }
    let offsets = field(data, word(index, 16)?, 4 * n)?;
    let names = field(data, word(index, 20)?, 4 * n)?;
    let mut map = BTreeMap::new();
    for i in 0..n {
        let at = word(names, i * 4)?;
        let name = field(data, at, 64)?.split(|&b| b == 0).next().unwrap();
        let name = std::str::from_utf8(name).map_err(|e| e.to_string())?;
        let head = field(data, word(offsets, i * 4)?, 12)?;
        let keys = half(head, 10)?;
        let offset = word(head, 4)?;
        let dim = half(data, offset + 12)?;
        if !(3..=4).contains(&dim) || !(1..=512).contains(&keys) || half(data, offset + 14)? != 16 {
            return Err("Invalid motion channel".into());
        }
        let tracks = field(data, offset + 16, dim * 12)?;
        let values = field(data, offset + 16 + dim * 12, keys * dim * 2)?;
        let mut state = [0.; 4];
        for (j, col) in tracks.chunks_exact(12).enumerate() {
            state[j] = float(col, 8)?;
        }
        let mut rows = Vec::with_capacity(keys);
        for row in values.chunks_exact(dim * 2) {
            for (j, col) in tracks.chunks_exact(12).enumerate() {
                state[j] += float(col, 0)? + half(row, 2 * j)? as f32 * float(col, 4)?;
                if !state[j].is_finite() || state[j].abs() > 10000. {
                    return Err("Motion outside map bounds".into());
                }
            }
            rows.push(state);
        }
        map.insert(name, rows);
    }
    let mut result = Vec::new();
    for (index, meshes) in meshes.into_iter().take(9).enumerate() {
        let actor = if index == 0 {
            "Car1".into()
        } else {
            format!("Cop{index}")
        };
        let name = format!("EndingNis04ZPM_{actor}");
        let translations = map
            .get(format!("{name}_t").as_str())
            .ok_or("Missing actor translation")?;
        let rotations = map.get(format!("{name}_q").as_str());
        let positions = translations
            .iter()
            .map(|[x, y, z, _]| Vec3::new(*x, *z, -*y))
            .collect::<Vec<_>>();
        let mut poses = Vec::new();
        for i in 0..positions.len() {
            let q = match rotations.and_then(|qs| qs.get(i)) {
                Some(&[x, y, z, w]) => {
                    let q = Quat::from_xyzw(x, z, -y, w);
                    if q.length_squared() < 1e-5 {
                        return Err("Invalid actor quaternion".into());
                    }
                    q.normalize() * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)
                }
                None => {
                    // One patrol has translation only.
                    let d = positions[(i + 1).min(positions.len() - 1)] - positions[i];
                    if d.length_squared() > 1e-4 {
                        Quat::from_rotation_y((-d.x).atan2(-d.z))
                    } else {
                        poses.last().copied().unwrap_or(Quat::IDENTITY)
                    }
                }
            };
            poses.push(q);
        }
        result.push(Actor {
            meshes,
            positions,
            rotations: poses,
        });
    }
    if result.is_empty() {
        return Err("No live player for ending".into());
    }
    Ok(result)
}
pub struct Ending {
    sound: Option<super::decoder::Call>,
    actors: Vec<Actor>,
    shots: Vec<Shot>,
    frames: usize,
    duration: f32,
    start: Instant,
}
impl Ending {
    pub fn load_assets(root: &Path, meshes: Vec<Vec<usize>>) -> Result<Self> {
        let bundle = load(root, "NIS/Scene_EndingNis04_BundleB.bun")?;
        let mut scene = None;
        let mut elf = None;
        chunk::walk(&bundle, 8, 512, |c, _| {
            match c.id {
                0x37030 => scene = Some(c.payload),
                0xe34010 => elf = c.payload.get(8..),
                _ => {}
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        let scene = scene.ok_or("Missing ending scene")?;
        let key = word(scene, 0)?;
        let frames = word(scene, 44)?;
        if scene.get(4..16) != Some(b"EndingNis04\0") || !(1..=1024).contains(&frames) {
            return Err("Invalid ending identity".into());
        }
        let actors = actors(elf.ok_or("Missing actor animations")?, meshes)?;
        let global = load(root, "GLOBAL/InGameB.bun")?;
        let mut track = None;
        chunk::walk(&global, 16, 100000, |c, _| {
            if c.id == 0x3b210 && word(c.payload, 0) == Ok(key) {
                track = Some(c.payload)
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        let p = track.ok_or("No matching ending camera")?;
        let duration = float(p, 24)?;
        let count = half(p, 28)?;
        if !(0.1..=60.).contains(&duration) || !(1..=128).contains(&count) {
            return Err("Invalid ending duration".into());
        }
        let shots = field(p, 48, 132 * count)?
            .chunks_exact(132)
            .map(Shot::read)
            .collect::<Result<Vec<_>>>()?;
        if shots[0].at != 0. || shots.windows(2).any(|s| s[0].at >= s[1].at) {
            return Err("Invalid camera timeline".into());
        }
        Ok(Self {
            sound: None,
            actors,
            shots,
            frames,
            duration,
            start: Instant::now(),
        })
    }
    pub fn score(&mut self, root: &Path, master: rockport_runtime::MasterGain) -> Result<()> {
        let (sound, seconds) = super::decoder::Call::ending(root, master)?;
        self.duration = seconds;
        self.start = Instant::now();
        self.sound = Some(sound);
        Ok(())
    }
    pub fn finished(&mut self) -> bool {
        if let Some(audio) = &mut self.sound {
            if let Err(e) = audio.active() {
                eprintln!("Ending audio unavailable ({e})");
                self.sound = None;
            }
        }
        self.start.elapsed().as_secs_f32() >= self.duration
    }
    pub fn present(&self, frame: &mut DrivingFrame) {
        self.present_at(
            frame,
            (self.start.elapsed().as_secs_f32() / self.duration).min(1.),
        )
    }
    fn present_at(&self, frame: &mut DrivingFrame, t: f32) {
        let i = self.shots.partition_point(|s| s.at <= t).saturating_sub(1);
        let shot = &self.shots[i];
        let end = self.shots.get(i + 1).map_or(1., |s| s.at);
        let factor = (t - shot.at) / (end - shot.at);
        let origin = if shot.relative {
            self.actors[0].pose(t, self.frames).0
        } else {
            Vec3::ZERO
        };
        let eye = origin + shot.eye[0].lerp(shot.eye[1], factor);
        let target = origin + shot.target[0].lerp(shot.target[1], factor);
        let mix = |[a, b]: [f32; 2]| a + (b - a) * factor;
        let up = Quat::from_axis_angle((target - eye).normalize(), mix(shot.roll)) * Vec3::Y;
        frame.camera_eye = eye.into();
        frame.camera_target = target.into();
        frame.camera_up = up.into();
        frame.camera_motion = None;
        let angle = 2. * (f32::from_bits(0x417f5c2a) / mix(shot.lens)).atan();
        let turns = (angle / std::f32::consts::TAU * 65536.) as u16;
        frame.camera_vertical_fov_degrees =
            nfsmw_render::chase_projection::vertical_fov_degrees(turns, 16. / 9.);
        frame.camera_recording_fov = false;
        frame.camera_native_fov_turns = Some(turns);
        for actor in &self.actors {
            let Some(first) = actor.meshes.first() else {
                continue;
            };
            let Some(base) = frame
                .mesh_transforms
                .iter()
                .find(|m| m.mesh_index == *first)
            else {
                continue;
            };
            let (p, r) = actor.pose(t, self.frames);
            let delta = Mat4::from_rotation_translation(r, p)
                * Mat4::from_cols_array_2d(&base.matrix).inverse();
            for mesh in &mut frame.mesh_transforms {
                if actor.meshes.contains(&mesh.mesh_index) {
                    let mut m = delta * Mat4::from_cols_array_2d(&mesh.matrix);
                    m.w_axis.w = 1.;
                    mesh.matrix = m.to_cols_array_2d();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_elf_rejected() {
        assert!(actors(&[], vec![]).is_err());
        assert!(actors(b"\x7fELF\x01\x01", vec![vec![0]]).is_err());
    }
    #[test]
    #[ignore = "requires supplied NIS, cameras and voice decoder"]
    fn installed_ending_all_frames() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut scene = Ending::load_assets(&root, (0..9).map(|i| vec![i]).collect()).unwrap();
        assert_eq!(scene.shots.len(), 17);
        assert_eq!(scene.actors.len(), 9);
        assert_eq!(scene.duration, 5.);
        assert_eq!(scene.frames, 150);
        let frame = DrivingFrame {
            camera_motion: None,
            camera_native_fov_turns: None,
            camera_recording_fov: false,
            speed_kmh: 0.,
            camera_eye: [0.; 3],
            camera_up: [0.; 3],
            camera_vertical_fov_degrees: 0.,
            camera_target: [0.; 3],
            brakes: vec![],
            civilian_lights: vec![],
            mesh_transforms: (0..9)
                .map(|mesh_index| nfsmw_render::MeshTransform {
                    mesh_index,
                    matrix: Mat4::IDENTITY.to_cols_array_2d(),
                })
                .collect(),
        };
        for i in 0..=scene.frames {
            let mut copy = frame.clone();
            scene.present_at(&mut copy, i as f32 / scene.frames as f32);
            assert_ne!(
                frame.mesh_transforms[0].matrix,
                copy.mesh_transforms[0].matrix
            );
            nfsmw_render::validate_driving_frame(&copy, 9).unwrap();
        }
        scene
            .score(&root, rockport_runtime::MasterGain::new(0.))
            .unwrap();
        assert!((scene.duration - 17.28).abs() < 0.01);
        scene.start -= std::time::Duration::from_secs(18);
        assert!(scene.finished());
    }
}
