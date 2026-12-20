//! Simulation-owned environmental emitter poses. The callback takes a coherent
//! stereo gain snapshot per device buffer and never locks the simulation.
use glam::{Quat, Vec3};
use nfsmw_vehicle::dynamic_props::DynamicBody;
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc, LazyLock,
};

pub(super) const ADMISSION_RADIUS: f32 = 100.; // speed.exe 4ca920 -> 4ba050

#[derive(Clone, Copy, Default)]
pub(crate) struct Listener {
    pub position: Vec3,
    pub car_position: Vec3,
    /// Horizontal camera heading in the host's Y-up world.
    pub forward: Vec3,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum CollisionRoute {
    #[default]
    World,
    Wide,
    Crash(usize),
}

#[derive(Clone, Copy, Default)]
struct Control {
    gain: u16,
    azimuth: u16,
}

struct Rolloff {
    min: [f32; 4],
    max: [f32; 4],
    shape: [u8; 4],
}
struct MixTables {
    profiles: [Rolloff; 3],
    preset_db: [i32; 12],
    to_gain: [i32; 602],
    to_db: [i32; 512],
    cosine: [i32; 513],
    arcsine: [(u16, f32); 209],
}

impl MixTables {
    // PC lookup tables are contiguous in the supported speed.exe. Read just
    // these tables off the audio thread and reject unknown binary layouts.
    fn load(root: &std::path::Path) -> Result<Self, String> {
        let tables = crate::player_tables::read(root).map_err(|e| e.to_string())?;
        let read_table = |offset: u32, bytes: &mut [u8], fingerprint| -> Result<(), String> {
            let source = if tables.starts_with(b"RPT1") {
                crate::player_tables::get(&tables, offset, bytes.len())?
            } else {
                tables.get(offset as usize..offset as usize + bytes.len()).ok_or("short spatial table")?
            };
            bytes.copy_from_slice(source);
            let hash = bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
                (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
            });
            if hash != fingerprint {
                return Err("unverified PC spatial tables".into());
            }
            Ok(())
        };
        let mut angle_bytes = [0u8; 209 * 8];
        read_table(0x4ec4e8, &mut angle_bytes, 0x6d9d9160a0c4b1c1)?;
        let arcsine = std::array::from_fn(|i| {
            let at = i * 8;
            (
                u16::from_le_bytes(angle_bytes[at..at + 2].try_into().unwrap()),
                f32::from_le_bytes(angle_bytes[at + 4..at + 8].try_into().unwrap()),
            )
        });
        let mut bytes = [0u8; 6508];
        read_table(0x4f03e8, &mut bytes, 0x8374f777baf3318a)?;
        let mut words = bytes
            .chunks_exact(4)
            .map(|b| i32::from_le_bytes(b.try_into().unwrap()));
        let map =
            std::fs::read(root.join("SOUND/MIXMAPS/MAPOUTPUT.mxb")).map_err(|e| e.to_string())?;
        let word = |at: usize| -> Result<u32, String> {
            Ok(u32::from_le_bytes(
                map.get(at..at + 4)
                    .ok_or("truncated collision mixmap")?
                    .try_into()
                    .unwrap(),
            ))
        };
        let profile = |at: usize, id: u32| -> Result<Rolloff, String> {
            if word(at + 4)? != id {
                return Err("unverified collision mixmap state".into());
            }
            let packed = word(at + 8)?;
            let mut min = [0.; 4];
            let mut max = [0.; 4];
            let shape = [28, 16, 24, 20].map(|shift| ((packed >> shift) & 15u32) as u8);
            for i in 0..4 {
                let bounds = word(at + 12 + 4 * i)?;
                min[i] = (bounds & 0x7fff) as f32;
                max[i] = ((bounds >> 16) & 0x7fff) as f32;
                if max[i] <= min[i] || ![4, 6, 8].contains(&shape[i]) {
                    return Err("unsupported collision rolloff".into());
                }
            }
            Ok(Rolloff { min, max, shape })
        };
        let profiles = [
            profile(0x200c, 0x90071000)?,
            profile(0x2028, 0x90070001)?,
            profile(0x2060, 0x90070003)?,
        ];
        let mut preset_db = [0; 12];
        for (slot, at) in (3..=8)
            .zip((0x2154..=0x2168).step_by(4))
            .chain([(10, 0x2194), (11, 0x2190)])
        {
            let preset = word(at)?;
            if ((preset >> 26) & 31) as usize != slot {
                return Err("unsupported collision master slot".into());
            }
            preset_db[slot] = i32::from(preset as i16);
            if !(-10000..=0).contains(&preset_db[slot]) {
                return Err("unsupported collision volume preset".into());
            }
        }
        Ok(Self {
            arcsine,
            profiles,
            preset_db,
            to_gain: std::array::from_fn(|_| words.next().unwrap()),
            to_db: std::array::from_fn(|_| words.next().unwrap()),
            cosine: std::array::from_fn(|_| words.next().unwrap()),
        })
    }

    /// 45dd10, used as a quarter turn minus the signed arcsine at 4b5de1.
    fn acos(&self, dot: f32) -> u16 {
        let x = dot.abs();
        if x >= 1. {
            return if dot < 0. { 0x8000 } else { 0 };
        }
        let fixed = (x * 65536.) as u32;
        let mut region = 0;
        let mut span = 0x8000;
        let mut top = span;
        while fixed >= top && region < 11 {
            span >>= 1;
            region += 1;
            top += span;
        }
        let bottom = top - span;
        let cell = (fixed - bottom) >> (11 - region);
        let start = bottom + cell * (span >> 4);
        let (base, slope) = self.arcsine[(region * 16 + cell) as usize];
        let fraction = f64::from(x) * 65536. - f64::from(start);
        let angle = base + (fraction * f64::from(slope)) as u16;
        if dot < 0. {
            0x4000 + angle
        } else {
            0x4000 - angle
        }
    }

    fn preset_gain(&self, gain: i32, preset_db: i32) -> u16 {
        if gain <= 0 {
            return 0;
        }
        let octaves = gain.leading_zeros() as i32 - 17;
        let rem = gain - (0x4000 >> octaves);
        let index = if octaves <= 4 {
            rem >> (5 - octaves)
        } else {
            let shift = octaves - 5;
            (rem << shift) | ((1 << shift) - 1)
        };
        let db = (-(octaves + 1) * 602 + self.to_db[index as usize] + preset_db).max(-10000);
        if db == 0 {
            return 32767;
        }
        let gain = self.to_gain[(601 + db % 602) as usize] >> (db / -602);
        if gain < 50 {
            0
        } else {
            gain as u16
        }
    }
}
impl CollisionRoute {
    pub(super) fn from_flags(flags: u32) -> Self {
        if flags & 0x412 == 0x412 {
            return Self::Wide;
        }
        if flags & 2 != 0 {
            return Self::World;
        }
        let slot = if flags & 0x10 == 0 {
            7
        } else if flags & 4 != 0 {
            if flags & 0x80 != 0 {
                7
            } else {
                8
            }
        } else if flags & 0x40 != 0 {
            6
        } else if flags & 0x20 != 0 {
            5
        } else if flags & 0x100 != 0 {
            4
        } else if flags & 0x80 != 0 {
            3
        } else {
            7
        };
        Self::Crash(slot)
    }
    fn gain(self, tables: &MixTables, distance: f32, azimuth: u16) -> u16 {
        // MAPOUTPUT.mxb state 7: slot 10's wide profile at 0x2060, slot
        // 11's directional profile at 0x2028. Camera distance is truncated
        // to integer centimetres before DMIX evaluates both adjacent curves.
        let distance = (distance * 100.).trunc() * 0.01;
        let quadrant = usize::from(azimuth >> 14);
        let (profile, slot) = match self {
            Self::World => (&tables.profiles[1], 11),
            Self::Wide => (&tables.profiles[2], 10),
            Self::Crash(slot) => (&tables.profiles[0], slot),
        };
        let sample = |q: usize, shape: u8| {
            let (min, max) = (profile.min[q], profile.max[q]);
            let ratio = (((distance.clamp(min, max) - min) / (max - min)) * 32767.) as i32;
            if shape == 8 {
                return 32767 - ratio;
            }
            let i = 511 - (ratio >> 6) as usize;
            let rem = ((ratio & 31) << 9) | 1023;
            let y = 32767 - tables.cosine[i]
                + (((tables.cosine[i] - tables.cosine[i + 1]) * rem) >> 15);
            if shape == 6 {
                y * y >> 15
            } else {
                y
            }
        };
        let shape = profile.shape[quadrant];
        let blend = i32::from(azimuth & 0x3fff) * 2;
        let result = (sample(quadrant, shape) * (32767 - blend) >> 15)
            + (sample((quadrant + 1) % 4, shape) * blend >> 15);
        // State 7 volume master preset: slot 11 is -177 hundredths dB.
        tables.preset_gain(result, tables.preset_db[slot])
    }
}

impl Listener {
    fn control(self, tables: &MixTables, position: Vec3, route: CollisionRoute) -> Control {
        let offset = position - self.position;
        let horizontal = Vec3::new(offset.x, 0., offset.z);
        let dir = horizontal.normalize_or_zero();
        let forward = self.forward;
        let right = forward.cross(Vec3::Y);
        let half_angle = tables.acos(dir.dot(forward));
        let azimuth = if dir.dot(right) < 0. {
            !half_angle
        } else {
            half_angle
        };
        Control {
            gain: route.gain(
                tables,
                if matches!(route, CollisionRoute::Crash(_)) {
                    let offset = position - self.car_position;
                    offset.x.hypot(offset.z)
                } else {
                    horizontal.length()
                },
                azimuth,
            ),
            azimuth,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BodyPose {
    id: u64,
    center: Vec3,
    rotation: Quat,
}
impl BodyPose {
    pub(crate) fn find(bodies: &[DynamicBody], id: u64) -> Option<Self> {
        let i = bodies.binary_search_by_key(&id, |body| body.id).ok()?;
        Some(Self::of(&bodies[i]))
    }
    fn of(body: &DynamicBody) -> Self {
        Self {
            id: body.id,
            center: body.body.position.into(),
            rotation: Quat::from_array(body.body.quaternion),
        }
    }
}

// 81fed2 stereo speaker axes, 81fb87 table builder, 81fe64 high-byte lookup.
static STEREO: LazyLock<[[f32; 2]; 256]> = LazyLock::new(|| {
    std::array::from_fn(|index| {
        let folded = match index {
            0..=64 => index as i32,
            65..=192 => 128 - index as i32,
            _ => index as i32 - 256,
        };
        let phase = (folded + 64) as f64 * (std::f64::consts::FRAC_PI_2 / 128.);
        [phase.cos(), phase.sin()].map(|v| (v * 255.).round_ties_even() as f32 / 255.)
    })
});

#[derive(Default)]
pub(super) struct SpatialGain(AtomicU32);
impl SpatialGain {
    fn store(&self, control: Control) {
        self.0.store(
            (u32::from(control.gain) << 16) | u32::from(control.azimuth),
            Ordering::Relaxed,
        );
    }
    pub(super) fn stereo(&self, layer_azimuth: u16) -> [f32; 2] {
        let word = self.0.load(Ordering::Relaxed);
        let level = (word >> 16) as f32 / 32767.;
        if level == 0. {
            return [0.; 2];
        }
        let angle = (word as u16).wrapping_add(layer_azimuth);
        STEREO[usize::from(angle >> 8)].map(|speaker| level * speaker)
    }
}

#[derive(Default)]
struct Track {
    channel: Arc<SpatialGain>,
    position: Vec3,
    initial_azimuth: Option<u16>,
    route: CollisionRoute,
    attachment: Option<(u64, Vec3)>,
}

pub(crate) struct SpatialScene {
    tables: Option<MixTables>,
    listener: Listener,
    tracks: Vec<Track>,
    active: usize,
}
impl SpatialScene {
    pub(crate) fn load(root: &std::path::Path) -> Self {
        LazyLock::force(&STEREO);
        Self {
            tables: MixTables::load(root)
                .map_err(|e| eprintln!("Original environmental spatial mix unavailable: {e}"))
                .ok(),
            listener: Listener::default(),
            tracks: (0..super::QUEUE_CAPACITY + super::VOICE_CAPACITY)
                .map(|_| Track::default())
                .collect(),
            active: 0,
        }
    }
    pub(crate) fn update(
        &mut self,
        listener: Listener,
        mut pose: impl FnMut(u64) -> Option<BodyPose>,
    ) {
        self.listener = listener;
        let Some(tables) = &self.tables else { return };
        let mut i = 0;
        while i < self.active {
            if Arc::strong_count(&self.tracks[i].channel) == 1 {
                self.active -= 1;
                self.tracks.swap(i, self.active);
                continue;
            }
            let track = &mut self.tracks[i];
            if let Some((id, local)) = track.attachment {
                if let Some(body) = pose(id) {
                    track.position = body.center + body.rotation * local;
                } else {
                    // The detached owner can disappear before a delayed layer ends.
                    track.attachment = None;
                }
            }
            let mut control = listener.control(tables, track.position, track.route);
            if let Some(azimuth) = track.initial_azimuth {
                control.azimuth = azimuth;
            }
            track.channel.store(control);
            i += 1;
        }
    }
    pub(crate) fn world_gain(&self, position: Vec3) -> [f32; 2] {
        if !self.admits(position) {
            return [0.; 2];
        }
        let control = self.listener.control(
            self.tables.as_ref().unwrap(), position, CollisionRoute::World,
        );
        STEREO[usize::from(control.azimuth >> 8)]
            .map(|speaker| f32::from(control.gain) / 32767. * speaker)
    }

    pub(crate) fn admits(&self, position: Vec3) -> bool {
        self.tables.is_some()
            && position.distance_squared(self.listener.position)
                <= ADMISSION_RADIUS * ADMISSION_RADIUS
    }

    pub(super) fn start(
        &mut self,
        position: Vec3,
        owner: Option<BodyPose>,
        route: CollisionRoute,
    ) -> Option<Arc<SpatialGain>> {
        if !self.admits(position) {
            return None;
        }
        let tables = self.tables.as_ref()?;
        let track = self.tracks.get_mut(self.active)?;
        self.active += 1;
        track.position = position;
        track.attachment = owner.map(|body| {
            (
                body.id,
                body.rotation.conjugate() * (position - body.center),
            )
        });
        track.route = route;
        let control = self.listener.control(tables, position, route);
        track.initial_azimuth = owner.is_none().then_some(control.azimuth);
        track.channel.store(control);
        Some(track.channel.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pc_stereo_speaker_axes_and_per_layer_azimuth() {
        let control = SpatialGain::default();
        control.store(Control {
            gain: 32767,
            azimuth: 0,
        });
        assert_eq!(control.stereo(0), [180. / 255.; 2]);
        assert_eq!(control.stereo(0x4000), [0., 1.]);
        assert_eq!(control.stereo(0xc000), [1., 0.]);
        assert_eq!(control.stereo(0x8000), control.stereo(0));
        assert_eq!(control.stereo(0x407f), control.stereo(0x4000));
    }

    #[test]
    #[ignore = "requires original PC mixer and MAPOUTPUT.mxb"]
    fn original_profiles_listener_motion_and_fragment_attachment() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let mut scene = SpatialScene::load(std::path::Path::new(&root));
        let tables = scene.tables.as_ref().unwrap();
        for (dot, angle) in [
            (0., 16384),
            (0.5, 10923),
            (-0.5, 21845),
            (0.987654, 1641),
            (0.99998, 66),
            (1., 0),
            (-1., 32768),
        ] {
            assert_eq!(tables.acos(dot), angle);
        }
        for (distance, angle, gain) in [
            (0., 0, 26665),
            (10., 0, 26665),
            (20., 0, 18469),
            (20., 0x2000, 11026),
            (20., 0x4000, 3567),
            (25., 0x4000, 0),
            (35., 0, 7868),
            (60., 0, 0),
        ] {
            assert_eq!(CollisionRoute::World.gain(tables, distance, angle), gain);
        }
        assert!(matches!(
            CollisionRoute::from_flags(0x12),
            CollisionRoute::World
        ));
        assert!(matches!(
            CollisionRoute::from_flags(0x402),
            CollisionRoute::World
        ));
        assert!(matches!(
            CollisionRoute::from_flags(0x412),
            CollisionRoute::Wide
        ));
        assert!(matches!(
            CollisionRoute::from_flags(0x114),
            CollisionRoute::Crash(8)
        ));
        let mut listener = Listener {
            forward: Vec3::NEG_Z,
            ..Listener::default()
        };
        scene.update(listener, |_| None);
        let impact = scene
            .start(Vec3::X * 10., None, CollisionRoute::World)
            .unwrap();
        let mut body = BodyPose {
            id: 7,
            center: Vec3::X * 8.,
            rotation: Quat::IDENTITY,
        };
        let fragment = scene
            .start(Vec3::X * 10., Some(body), CollisionRoute::World)
            .unwrap();
        assert_eq!(impact.stereo(0), fragment.stereo(0));
        body.center = Vec3::NEG_X * 8.;
        body.rotation = Quat::from_rotation_y(std::f32::consts::PI);
        scene.update(listener, |id| (id == body.id).then_some(body));
        assert!(fragment.stereo(0)[0] > fragment.stereo(0)[1]);
        assert!(impact.stereo(0)[1] > impact.stereo(0)[0]);
        listener.position = Vec3::Z * 110.;
        scene.update(listener, |_| None);
        assert_eq!(impact.stereo(0), [0.; 2]);
        assert_eq!(fragment.stereo(0), [0.; 2]);
        assert!(!scene.admits(Vec3::ZERO));
        listener.position = Vec3::ZERO;
        scene.update(listener, |_| {
            panic!("retired fragment owner must remain detached")
        });
        assert!(fragment.stereo(0)[0] > 0.);
        drop(fragment);
        drop(impact);
        scene.update(listener, |_| None);
        assert_eq!(scene.active, 0);
    }
}
