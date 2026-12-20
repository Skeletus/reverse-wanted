//! Original glasstrail1 profiles on the host fixed-step scheduler.
//!
//! Native consumers: 509b30, 508c30, 4fe5e0, 4fef50 and 6c1160.
//! Host scheduling and per-event seed ownership are isolated here; they are not
//! a claim of synchronized original-frame or x87 numerical parity.
use glam::{EulerRot, Mat4, Quat, Vec3};
use rockport_assets::particles::{ParticleProfile, GLASS_EMITTERS};

const DT: f32 = 1. / 120.;
const LIMIT: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct ParticleSprite {
    pub center: Vec3,
    pub half_size: f32,
    pub rotation_radians: f32,
    pub color: [f32; 4],
    pub texture_key: u32,
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
}

#[derive(Clone)]
struct Emitter {
    owner: u64,
    profile: usize,
    pose: Mat4,
    vector: Vec3,
    remaining: f32,
    fraction: f32,
    seed: u32,
}
#[derive(Clone)]
struct Particle {
    owner: u64,
    profile: usize,
    position: Vec3,
    velocity: Vec3,
    acceleration: Vec3,
    remaining: u16,
    initial_rotation: u16,
    initial_rotation_byte: u8,
    rotation_variation_byte: u8,
    initial_lifetime: u16,
    tile: u32,
    atlas_phase: u16,
}

pub struct EnvironmentParticles {
    profiles: Vec<ParticleProfile>,
    emitters: Vec<Emitter>,
    particles: Vec<Particle>,
    /// Original nonpositive rate profiles are accounted for, not replaced.
    pub suppressed_nonpositive_rate: u64,
    pub capacity_drops: u64,
}

impl EnvironmentParticles {
    pub fn add_coin_profiles(&mut self, profiles: Vec<ParticleProfile>) -> Result<(), String> {
        self.add_shared_group(profiles, &rockport_assets::particles::COIN_EMITTERS)
    }
    pub fn add_wood_profiles(&mut self, profiles: Vec<ParticleProfile>) -> Result<(), String> {
        self.add_shared_group(profiles, &rockport_assets::particles::WOOD_DUST_EMITTERS)
    }
    pub(crate) fn add_shared_group(
        &mut self,
        profiles: Vec<ParticleProfile>,
        keys: &[u32],
    ) -> Result<(), String> {
        if !profiles.iter().map(|p| p.key).eq(keys.iter().copied()) {
            return Err("incorrect particle group members".into());
        }
        for p in profiles {
            if let Some(shared) = self.profiles.iter().find(|e| e.key == p.key) {
                if shared.raw != p.raw {
                    return Err("conflicting shared emitter".into());
                }
            } else {
                self.profiles.push(p);
            }
        }
        Ok(())
    }
    pub fn spawn_coin_owned(
        &mut self,
        owner: u64,
        pose: Mat4,
        vector: Vec3,
        seed: u32,
    ) -> Result<(), String> {
        self.spawn_group_owned(
            owner,
            pose,
            vector,
            seed,
            &rockport_assets::particles::COIN_EMITTERS,
        )
    }
    pub fn add_water_profiles(&mut self, profiles: Vec<ParticleProfile>) -> Result<(), String> {
        if profiles.iter().map(|p| p.key).collect::<Vec<_>>()
            != rockport_assets::particles::WATER_EMITTERS
            || self
                .profiles
                .iter()
                .any(|p| rockport_assets::particles::WATER_EMITTERS.contains(&p.key))
        {
            return Err("waterbarrel_sm1 requires its original ordered profiles once".into());
        }
        self.profiles.extend(profiles);
        Ok(())
    }
    pub fn new(profiles: Vec<ParticleProfile>) -> Result<Self, String> {
        if profiles.iter().map(|p| p.key).collect::<Vec<_>>() != GLASS_EMITTERS {
            return Err("glasstrail1 requires its four original profiles in resource order".into());
        }
        Ok(Self {
            profiles,
            emitters: vec![],
            particles: vec![],
            suppressed_nonpositive_rate: 0,
            capacity_drops: 0,
        })
    }
    pub fn clear(&mut self) {
        self.emitters.clear();
        self.particles.clear();
    }
    pub(crate) fn has_owner_particles(&self, owner: u64) -> bool {
        self.particles
            .iter()
            .any(|particle| particle.owner == owner)
    }
    pub fn active_count(&self) -> usize {
        self.particles.len()
    }
    pub fn remove_owner(&mut self, owner: u64) {
        self.emitters.retain(|e| e.owner != owner);
        self.particles.retain(|p| p.owner != owner);
    }

    /// Pose/vector are already resolved by the original immediate-child marker
    /// guard. They are in engine world axes, not authored replacement positions.
    pub fn spawn_glass(
        &mut self,
        pose: Mat4,
        source_vector: Vec3,
        seed: u32,
    ) -> Result<(), String> {
        self.spawn_glass_owned(0, pose, source_vector, seed)
    }
    pub fn spawn_glass_owned(
        &mut self,
        owner: u64,
        pose: Mat4,
        source_vector: Vec3,
        seed: u32,
    ) -> Result<(), String> {
        self.spawn_group_owned(owner, pose, source_vector, seed, &GLASS_EMITTERS)
    }
    pub fn spawn_water_owned(
        &mut self,
        owner: u64,
        pose: Mat4,
        vector: Vec3,
        seed: u32,
    ) -> Result<(), String> {
        self.spawn_group_owned(
            owner,
            pose,
            vector,
            seed,
            &rockport_assets::particles::WATER_EMITTERS,
        )
    }
    pub(crate) fn spawn_group_owned(
        &mut self,
        owner: u64,
        pose: Mat4,
        source_vector: Vec3,
        seed: u32,
        keys: &[u32],
    ) -> Result<(), String> {
        self.spawn_group_until(owner, pose, source_vector, seed, keys, 0.)
    }

    /// Some object effects have zero authored emitter duration. Their owning
    /// action supplies the stop time separately via EStopObjectEffect.
    pub(crate) fn spawn_group_until(
        &mut self,
        owner: u64,
        pose: Mat4,
        source_vector: Vec3,
        mut seed: u32,
        keys: &[u32],
        stop_after: f32,
    ) -> Result<(), String> {
        if !(0. ..=60.).contains(&stop_after) {
            return Err("invalid object effect lifetime".into());
        }
        if !pose.is_finite() || !source_vector.is_finite() {
            return Err("nonfinite particle event".into());
        }
        // 786c40 sets group strength from the original a9402c33 curve. The
        // declared fragment actions supply scalar1 and evaluate to1. Other
        // magnitudes need that separate curve evaluator, not a default strength.
        if (source_vector.length_squared() - 1.).abs() > 0.002 {
            return Err("glasstrail1 adapter requires verified unit-strength script event".into());
        }
        let indices: Vec<_> = keys
            .iter()
            .map(|key| {
                self.profiles
                    .iter()
                    .position(|p| p.key == *key)
                    .ok_or_else(|| format!("original particle profile {key:08x} unavailable"))
            })
            .collect::<Result<_, _>>()?;
        if self.emitters.len() + indices.len() > 500 {
            self.capacity_drops += 1;
            return Ok(());
        }
        for i in indices {
            let p = &self.profiles[i];
            let rate = p.scalar(0xc4) * (1. - p.scalar(0xc0));
            if rate <= 0. {
                self.suppressed_nonpositive_rate += 1;
                continue;
            }
            random(&mut seed, 1.);
            self.emitters.push(Emitter {
                owner,
                profile: i,
                pose,
                vector: source_vector,
                remaining: if p.scalar(0xb8) == 0. {
                    stop_after
                } else {
                    p.scalar(0xb8)
                },
                fraction: 0.,
                seed,
            });
        }
        Ok(())
    }

    /// Call exactly once per simulation tick; Pause performs no calls.
    pub fn tick(&mut self) {
        // Native ushort lifetime decrement, explicitly evaluated at host120Hz.
        // This is eight native units per host tick, not claimed 60Hz parity.
        let decrement = (DT * 1024.) as u16;
        self.particles.retain_mut(|particle| {
            if particle.remaining <= decrement {
                return false;
            }
            let p = &self.profiles[particle.profile];
            let drag = p.scalar(0xa8);
            if drag > 0. {
                particle.velocity *= 1. + (-particle.velocity.length() * drag * DT).max(-1.);
            }
            if p.scalar(0x108) == 0. {
                particle.velocity += particle.acceleration * DT;
            } else {
                particle.velocity.y -= p.scalar(0x108) * DT;
            }
            particle.position += particle.velocity * DT;
            particle.remaining -= decrement;
            let grid = p.word(0x90);
            if grid > 1 && p.raw[0x94] != 0 {
                // 508dba..508e51: u16 phase, including the native lookahead wrap.
                let tiles = grid * grid;
                let step = (f32::from(p.raw[0x94]) * DT / tiles as f32 * 65535.) as u32;
                let next = u32::from(particle.atlas_phase) + step;
                particle.atlas_phase = if next + step > 65535 {
                    next.wrapping_sub(65535) as u16
                } else {
                    next as u16
                };
                particle.tile =
                    (f32::from(particle.atlas_phase) * (1. / 65535.) * (tiles - 1) as f32) as u32;
            }
            color(p, age(p, particle))[3] > p.raw[0x110] as f32 / 255. || p.raw[0x111] != 0
        });
        for emitter in &mut self.emitters {
            let p = &self.profiles[emitter.profile];
            let dt = DT.min(emitter.remaining.max(0.));
            emitter.remaining -= DT;
            let amount = p.scalar(0xc4) * (1. - p.scalar(0xc0)) * dt;
            let mut count = amount as usize;
            if count == 0 {
                emitter.fraction += amount;
                if emitter.fraction > 1. {
                    count = 1;
                    emitter.fraction -= 1.;
                }
            }
            for _ in 0..count {
                if self.particles.len() == LIMIT {
                    self.capacity_drops += 1;
                    break;
                }
                self.particles.push(spawn(p, emitter));
            }
        }
        self.emitters.retain(|e| e.remaining > 0.);
    }

    pub fn sprites(&self) -> Vec<ParticleSprite> {
        self.particles
            .iter()
            .map(|particle| {
                let p = &self.profiles[particle.profile];
                let age = age(p, particle);
                let size = curve(p.vector(0x40), p.vector(0x50), age) * 0.5;
                let rotation = curve(p.vector(0x20), p.vector(0x50), age);
                let base = if particle.remaining == particle.initial_lifetime {
                    particle.initial_rotation
                } else {
                    (particle.initial_rotation_byte as f32 / 255. * 65535.) as u16
                };
                let turn = (rotation
                    * (65536. / 360.)
                    * (1. + particle.rotation_variation_byte as f32 / 255.))
                    as i32 as u16;
                let angle = if base & 1 == 0 {
                    base.wrapping_add(turn)
                } else {
                    base.wrapping_sub(turn)
                };
                let degrees = angle as f32 * (360. / 65536.);
                let grid = p.word(0x90).max(1);
                let x = particle.tile % grid;
                let y = particle.tile / grid;
                ParticleSprite {
                    center: particle.position,
                    half_size: size,
                    rotation_radians: degrees.to_radians(),
                    color: color(p, age),
                    texture_key: p.texture_key(),
                    uv_min: [x as f32 / grid as f32, y as f32 / grid as f32],
                    uv_max: [(x + 1) as f32 / grid as f32, (y + 1) as f32 / grid as f32],
                }
            })
            .collect()
    }
}

fn age(p: &ParticleProfile, particle: &Particle) -> f32 {
    1. - particle.remaining as f32 / (p.scalar(0xbc) * 1024.)
}

/// 45d9e0 uses the old seed for the sample and updates its xor/shift state.
fn random(seed: &mut u32, range: f32) -> f32 {
    let old = *seed;
    let a = old ^ 0x1d87_2b41;
    let b = (a >> 5) ^ a;
    *seed = (b << 27) ^ b ^ a;
    (old % 0x7fff_ffff) as f32 * range * f32::from_bits(0x3000_0000)
}

fn vec(p: &ParticleProfile, offset: usize) -> Vec3 {
    let v = p.vector(offset);
    // Existing native-physics/world adapter: native vertical Z is world Y.
    Vec3::new(v[0], v[2], v[1])
}

fn spawn(p: &ParticleProfile, e: &mut Emitter) -> Particle {
    let speed_range = p.scalar(0x100) * p.scalar(0xf0);
    let speed_base = p.scalar(0xf0) - speed_range;
    let speed = speed_base + random(&mut e.seed, speed_range);
    let mut velocity;
    let mut acceleration = Vec3::ZERO;
    if speed_base != 0. {
        let spread = p.scalar(0xf8);
        let angles: [f32; 3] = std::array::from_fn(|_| {
            let degrees = random(&mut e.seed, spread) - spread * 0.5;
            // Native helper converts to signed 16-bit turns before rotations.
            ((degrees * 65536.) as i32 / 360) as f32 * (std::f32::consts::TAU / 65536.)
        });
        let rotation = Quat::from_euler(EulerRot::ZYX, angles[2], angles[1], angles[0]);
        velocity = rotation * e.pose.z_axis.truncate() * speed;
    } else {
        let base = vec(p, 0);
        let spread = vec(p, 0x30);
        let v = Vec3::new(
            base.x - spread.x + 2. * random(&mut e.seed, spread.x),
            base.y - spread.y + 2. * random(&mut e.seed, spread.y),
            base.z - spread.z + 2. * random(&mut e.seed, spread.z),
        );
        velocity = e.pose.transform_vector3(v);
        // 509b30 stores these world-axis acceleration samples without applying
        // the emitter basis. Signed ranges are original data, not abs/clamped.
        let base = p.vector(0x70);
        let range = p.vector(0x10);
        let a: [f32; 3] =
            std::array::from_fn(|i| base[i] - range[i] + 2. * random(&mut e.seed, range[i]));
        acceleration = Vec3::new(a[0], a[2], a[1]);
    }
    let extent = vec(p, 0x60);
    let local = Vec3::new(
        random(&mut e.seed, extent.x) - extent.x * 0.5,
        random(&mut e.seed, extent.y) - extent.y * 0.5,
        random(&mut e.seed, extent.z) - extent.z * 0.5,
    ) + vec(p, 0x80);
    let lifetime_range = p.scalar(0xbc) * p.scalar(0xe8);
    let lifetime = p.scalar(0xbc) - lifetime_range + random(&mut e.seed, lifetime_range);
    let rotation_range = p.scalar(0xa4) * (65536. / 360.);
    let rotation = random(&mut e.seed, rotation_range) - rotation_range * 0.5;
    let inherited_range = p.scalar(0xec) * p.scalar(0x104);
    let inherited_base = p.scalar(0xec) - inherited_range;
    if inherited_base != 0. {
        velocity +=
            e.vector * (inherited_base + random(&mut e.seed, inherited_range)).clamp(0., 1.);
    }
    let initial_rotation = (rotation as i32 as u16) & 0xfffe;
    let initial_rotation_byte = (initial_rotation as f32 / 65535. * 255.) as u8;
    let initial_rotation = initial_rotation | u16::from(p.word(0xfc) != 0 && e.seed & 1 != 0);
    let rotation_variation_byte = random(&mut e.seed, p.scalar(0xdc)) as u8;
    let grid = p.word(0x90);
    let initial_tile = if grid > 1 && p.raw[0x95] != 0 {
        random(&mut e.seed, (grid * grid - 1) as f32)
    } else {
        0.
    };
    let atlas_phase = if grid > 1 {
        (initial_tile / (grid * grid - 1) as f32 * 65535.) as u16
    } else {
        0
    };
    let initial_lifetime = (lifetime.min(60.) * 1024.) as u16;
    Particle {
        owner: e.owner,
        profile: e.profile,
        position: e.pose.transform_point3(local),
        velocity,
        acceleration,
        remaining: initial_lifetime,
        initial_lifetime,
        initial_rotation,
        initial_rotation_byte,
        rotation_variation_byte,
        tile: initial_tile as u32,
        atlas_phase,
    }
}

/// Polynomial through original four samples at native times /3. No easing.
fn curve(values: [f32; 4], times: [f32; 4], t: f32) -> f32 {
    (0..4)
        .map(|i| {
            let mut term = values[i];
            for j in 0..4 {
                if i != j {
                    term *= (t - times[j] / 3.) / ((times[i] - times[j]) / 3.);
                }
            }
            term
        })
        .sum()
}
fn color(p: &ParticleProfile, age: f32) -> [f32; 4] {
    let words = [p.word(0xac), p.word(0xe4), p.word(0xb0), p.word(0xb4)];
    std::array::from_fn(|channel| {
        curve(
            words.map(|w| ((w >> (24 - channel * 8)) & 255) as f32 / 255.),
            p.vector(0x50),
            age,
        )
        .clamp(0., 1.)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed original spark emitters"]
    fn thin_prop_effects_use_their_own_textures_and_expire() {
        use rockport_assets::particles::{
            self, LARGE_SPARK_EMITTERS, SPARK_EMITTERS,
        };
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut system = EnvironmentParticles::new(particles::load(&root).unwrap()).unwrap();
        for (profiles, keys, expected) in [
            (
                particles::load_light_sparks(&root).unwrap(),
                SPARK_EMITTERS.as_slice(),
                0xc55cfa87,
            ),
            (
                particles::load_large_sparks(&root).unwrap(),
                LARGE_SPARK_EMITTERS.as_slice(),
                0xea4db8eb,
            ),
        ] {
            system.add_shared_group(profiles, keys).unwrap();
            let textures =
                rockport_assets::destruction_particle_textures::load_selected(&root, &[expected])
                    .unwrap();
            assert_eq!(textures[&expected].key, expected);
            system
                .spawn_group_owned(1, Mat4::IDENTITY, Vec3::Y, 42, keys)
                .unwrap();
            let mut seen = false;
            for _ in 0..720 {
                system.tick();
                seen |= system.sprites().iter().any(|s| s.texture_key == expected);
            }
            assert!(seen, "missing original particle texture {expected:08x}");
            assert_eq!(system.active_count(), 0);
        }
    }

    #[test]
    #[ignore = "requires the installed bench dust emitter groups and texture atlas"]
    fn wood_dust_native_atlas_advances_and_particles_expire() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut system =
            EnvironmentParticles::new(rockport_assets::particles::load(&root).unwrap()).unwrap();
        system
            .add_wood_profiles(rockport_assets::particles::load_wood_dust(&root).unwrap())
            .unwrap();
        let textures =
            rockport_assets::destruction_particle_textures::load_wood_dust(&root).unwrap();
        assert_eq!(textures[&0xfbbc7865].raw_blend, 1);
        system
            .spawn_group_owned(
                1,
                Mat4::IDENTITY,
                Vec3::Y,
                1,
                &rockport_assets::particles::WOOD_DUST_EMITTERS,
            )
            .unwrap();
        system.tick();
        let chip_profile = system
            .profiles
            .iter()
            .position(|p| p.key == 0xd32a536a)
            .unwrap();
        let chip = |s: &EnvironmentParticles| {
            s.particles
                .iter()
                .find(|p| p.profile == chip_profile)
                .map(|p| (p.atlas_phase, p.tile))
                .unwrap()
        };
        let (initial, tile) = chip(&system);
        for _ in 0..15 {
            system.tick();
        }
        let (phase, advanced) = chip(&system);
        assert_ne!(phase, initial);
        assert_ne!(advanced, tile);
        assert!(system
            .sprites()
            .iter()
            .all(|s| s.center.is_finite() && s.uv_max.into_iter().all(|x| x <= 1.)));
        for _ in 0..240 {
            system.tick();
        }
        assert_eq!(system.active_count(), 0);
        assert_eq!(system.capacity_drops, 0);
    }
    #[test]
    #[ignore = "requires original hitcoin1 group and InGameB texture"]
    fn original_coin_group_emits_its_own_sprite_and_resets() {
        let path = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut system =
            EnvironmentParticles::new(rockport_assets::particles::load(&path).unwrap()).unwrap();
        system
            .add_coin_profiles(rockport_assets::particles::load_coin(&path).unwrap())
            .unwrap();
        assert_eq!(system.profiles.len(), 5);
        assert!(
            rockport_assets::destruction_particle_textures::load_coin(&path)
                .unwrap()
                .contains_key(&0x8d746d76)
        );
        system
            .spawn_coin_owned(1, Mat4::IDENTITY, Vec3::Y, 1)
            .unwrap();
        for _ in 0..8 {
            system.tick();
        }
        assert!(system
            .sprites()
            .iter()
            .any(|p| p.texture_key == 0x8d746d76 && p.center.is_finite()));
        system.remove_owner(1);
        assert!(system.sprites().is_empty());
    }
    #[test]
    fn original_polynomial_hits_each_sample() {
        let values = [0.2, 0.9, 0.3, 0.];
        for i in 0..4 {
            assert!((curve(values, [0., 1., 2., 3.], i as f32 / 3.) - values[i]).abs() < 1e-6);
        }
    }
    #[test]
    fn original_rng_uses_old_seed_and_advances_zero_ranges() {
        let mut seed = 1;
        assert_eq!(random(&mut seed, 0.), 0.);
        assert_ne!(seed, 1);
        let old = seed;
        assert_eq!(
            random(&mut seed, 1.),
            (old % 0x7fff_ffff) as f32 * f32::from_bits(0x30000000)
        );
    }
    #[test]
    #[ignore = "requires installed original game"]
    fn installed_burst_is_bounded_deterministic_and_expires() {
        let root = std::env::var_os("NFS_MW_ROOT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let profiles = rockport_assets::particles::load(&root).unwrap();
        let mut a = EnvironmentParticles::new(profiles.clone()).unwrap();
        let mut b = EnvironmentParticles::new(profiles).unwrap();
        a.spawn_glass(Mat4::IDENTITY, Vec3::Y, 123).unwrap();
        b.spawn_glass(Mat4::IDENTITY, Vec3::Y, 123).unwrap();
        for _ in 0..60 {
            a.tick();
            b.tick();
            assert_eq!(a.sprites(), b.sprites());
        }
        assert_eq!(a.suppressed_nonpositive_rate, 1);
        for _ in 0..240 {
            a.tick();
        }
        assert_eq!(a.active_count(), 0);
    }
    #[test]
    #[ignore = "requires NFS_MW_ROOT original water emitter profiles"]
    fn water_uses_original_acceleration_and_shared_particle_budget() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let water = rockport_assets::particles::load_water(&root).unwrap();
        let mut system =
            EnvironmentParticles::new(rockport_assets::particles::load(&root).unwrap()).unwrap();
        system.add_water_profiles(water.clone()).unwrap();
        assert!(system.add_water_profiles(water).is_err());
        system
            .spawn_water_owned(17, Mat4::IDENTITY, Vec3::Y, 123)
            .unwrap();
        for _ in 0..20 {
            system.tick();
        }
        let index = system
            .particles
            .iter()
            .position(|p| p.acceleration.length_squared() > 0.)
            .expect("original water acceleration");
        let particle = system.particles[index].clone();
        assert_eq!(system.profiles[particle.profile].scalar(0x108), 0.);
        let drag = system.profiles[particle.profile].scalar(0xa8);
        let expected = particle.velocity
            * (1. + (-particle.velocity.length() * drag * DT).max(-1.))
            + particle.acceleration * DT;
        system.emitters.clear();
        system.particles = vec![particle];
        system.tick();
        assert!(system.particles[0].velocity.abs_diff_eq(expected, 1e-6));
        assert_ne!(system.particles[0].acceleration, Vec3::ZERO);
        for seed in 0..200 {
            system
                .spawn_water_owned(17, Mat4::IDENTITY, Vec3::Y, seed)
                .unwrap();
            system
                .spawn_glass_owned(18, Mat4::IDENTITY, Vec3::Y, seed)
                .unwrap();
        }
        for _ in 0..600 {
            system.tick();
            assert!(system.active_count() <= 1024);
            assert!(system
                .sprites()
                .iter()
                .all(|s| s.center.is_finite() && s.half_size.is_finite()));
        }
        assert_eq!(system.active_count(), 0);
    }
}
