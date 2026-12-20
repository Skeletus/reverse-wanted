//! The installed TrailerLog and TrailerB behaviors have separate KIT00 attachment
//! solids. Reuse those draws in place. The release rule, masses and impulses are
//! host estimates, independent of the original rigid-body and damage tables.
use glam::{Mat4, Quat, Vec3};
use nfsmw_render::Mesh;
use nfsmw_vehicle::{
    dynamic_props::{step_with_vehicle_response, DynamicBody},
    native_rigidbody::{native_racer_inertia, NativeRigidBody},
    CollisionWorld, Vehicle,
};

#[derive(Clone, Copy)]
enum Kind {
    Log,
    Stake,
    Car,
}

#[derive(Clone)]
struct Piece {
    kind: Kind,
    center: Vec3,
    half: Vec3,
}

#[derive(Clone)]
pub(crate) struct Cargo {
    pieces: Vec<Piece>,
    mesh_piece: Vec<Option<usize>>,
    bodies: Vec<DynamicBody>,
    shock: f32,
    shock_time: f32,
    // None while attached. At expiry the original draws stay hidden until reset.
    remaining: Option<f32>,
}

impl Cargo {
    pub(crate) fn load(name: &str, meshes: &[Mesh], first_trailer: usize) -> Option<Self> {
        use Kind::*;
        // Logs on the other side are baked into BODY_A. Each carried car has
        // several material draws, all of which must move with the same body.
        let (prefix, kinds): (_, &[Kind]) = match name {
            "SEMILOG" | "TRAILERLOG" => (
                "TRAILERLOG_KIT00_ATTACHMENT",
                &[Log, Log, Log, Log, Stake, Stake, Stake],
            ),
            "SEMIB" | "TRAILERB" => ("TRAILERB_KIT00_ATTACHMENT", &[Car; 3]),
            _ => return None,
        };
        let mut mesh_piece = vec![None; meshes.len()];
        let mut pieces = Vec::new();
        for (i, &kind) in kinds.iter().enumerate() {
            let solid = format!("{prefix}{}_A::", i + 1);
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            for (j, mesh) in meshes.iter().enumerate().skip(first_trailer) {
                if mesh.name.starts_with(&solid) {
                    mesh_piece[j] = Some(i);
                    for v in &mesh.vertices {
                        let p = Vec3::from(v.position);
                        lo = lo.min(p);
                        hi = hi.max(p);
                    }
                }
            }
            let half = (hi - lo) * 0.5;
            if !half.is_finite() || half.min_element() <= 0. {
                return None;
            }
            pieces.push(Piece {
                kind,
                center: (lo + hi) * 0.5,
                half,
            });
        }
        Some(Self {
            pieces,
            mesh_piece,
            bodies: Vec::new(),
            shock: 0.,
            shock_time: 0.,
            remaining: None,
        })
    }

    pub(crate) fn reset(&mut self) {
        self.remaining = None;
        self.shock = 0.;
        self.shock_time = 0.;
        self.bodies.clear();
    }

    pub(crate) fn strike(
        &mut self,
        trailer_to_world: Mat4,
        point: Vec3,
        delta_speed: f32,
        velocity: Vec3,
        angular_velocity: Vec3,
    ) {
        if self.remaining.is_some() || !delta_speed.is_finite() || delta_speed <= 0. {
            return;
        }
        let local = trailer_to_world.inverse().transform_point3(point);
        if !self
            .pieces
            .iter()
            .any(|p| (p.center.z - p.half.z..=p.center.z + p.half.z + 1.5).contains(&local.z))
        {
            return;
        }
        // A rear impact can resolve first against the angled end stop,
        // then against the deck. Sum that short pulse across contact passes
        // without letting repeated low-speed nudges accumulate indefinitely.
        if self.shock_time <= 0. {
            self.shock_time = 0.05;
            self.shock = 0.;
        }
        self.shock += delta_speed;
        if self.shock <= 1.5 {
            return;
        }
        let (_, rotation, _) = trailer_to_world.to_scale_rotation_translation();
        let kick = self.shock.min(5.);
        self.remaining = Some(12.);
        for (i, piece) in self.pieces.iter().enumerate() {
            let Piece { center, half, kind } = *piece;
            // Only the left log stakes are separate. Let the logs roll out on
            // that side, with the higher logs clearing the lower ones.
            let drop_speed = (9.81 * center.y.max(0.)).sqrt();
            let (mass, lateral, spin) = match kind {
                Kind::Log => {
                    let speed = kick + drop_speed * 0.6;
                    (850., -speed, speed / half.y)
                }
                Kind::Stake => (35., -kick - 4., 4.),
                Kind::Car => {
                    let side = if local.x > 0. { -1. } else { 1. };
                    (1300., side * (kick + drop_speed * 0.4), -side)
                }
            };
            let v = velocity
                + angular_velocity.cross(rotation * center)
                + rotation * Vec3::new(lateral, kick * 0.25, 0.);
            let mut body = NativeRigidBody {
                position: trailer_to_world.transform_point3(center).to_array(),
                velocity: v.to_array(),
                angular_velocity: (angular_velocity + rotation * Vec3::Z * spin).to_array(),
                quaternion: rotation.to_array(),
                orientation: [0.; 16],
                world_inverse_inertia: [0.; 16],
                local_inertia: native_racer_inertia(mass, half.to_array(), [1.; 3]),
                local_com_offset: [0.; 3],
                inverse_mass: mass.recip(),
                forces: Default::default(),
                awake: true,
            };
            body.refresh_orientation();
            let mut prop = DynamicBody::new(i as u64 + 1, body, half);
            if matches!(kind, Kind::Log) {
                // Round terrain support, with an enclosing box for vehicle CCD.
                let mut probes = Vec::with_capacity(24);
                for j in 0..12 {
                    let (s, c) = (j as f32 * std::f32::consts::TAU / 12.).sin_cos();
                    for z in [-half.z, half.z] {
                        probes.push(Vec3::new(c * half.x, s * half.y, z));
                    }
                }
                prop.ground_probes = Some(probes);
            }
            self.bodies.push(prop);
        }
    }

    pub(crate) fn step(
        &mut self,
        player: &mut Vehicle,
        previous: &NativeRigidBody,
        world: &CollisionWorld,
        dt: f32,
    ) {
        self.shock_time = (self.shock_time - dt).max(0.);
        let Some(remaining) = &mut self.remaining else {
            return;
        };
        if self.bodies.is_empty() {
            return;
        }
        *remaining -= dt;
        if *remaining <= 0. {
            self.bodies.clear();
            return;
        }
        let Some(mut body) = player.diagnostic_native_body() else {
            return;
        };
        let report = step_with_vehicle_response(
            &mut self.bodies,
            &mut body,
            previous,
            player.vehicle_contact_shapes(),
            world,
            dt,
            -9.81,
            player.vehicle_contact_response(),
        );
        if !report.impacts.is_empty() {
            player.publish_vehicle_contact(body);
        }
    }

    pub(crate) fn released(&mut self) -> &mut [DynamicBody] {
        &mut self.bodies
    }

    pub(crate) fn transform(&self, local_mesh_index: usize) -> Option<Mat4> {
        self.remaining?;
        let i = (*self.mesh_piece.get(local_mesh_index)?)?;
        let Some(prop) = self.bodies.get(i) else {
            return Some(Mat4::from_translation(Vec3::Y * -3000.));
        };
        let q = Quat::from_array(prop.body.quaternion);
        let translation = Vec3::from(prop.body.position) - q * self.pieces[i].center;
        Some(Mat4::from_rotation_translation(q, translation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_render::{Texture, Vertex};

    fn mesh(name: &str, center: Vec3, half: Vec3) -> Mesh {
        Mesh {
            name: name.into(),
            environment: None,
            vertices: [center - half, center + half]
                .map(|v| Vertex {
                    position: v.to_array(),
                    normal: Vec3::Y.to_array(),
                    uv: [0.; 2],
                    color: [1.; 4],
                })
                .to_vec(),
            indices: Vec::new(),
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: [1.; 4],
            transparent: false,
        }
    }

    #[test]
    fn car_draws_share_one_body_and_keep_their_pose_at_release() {
        let mut meshes = vec![mesh("TRAILERB_KIT00_BODY_A::FRAME", Vec3::ZERO, Vec3::ONE)];
        for i in 1..=3 {
            let p = Vec3::new(0., 3., i as f32 * 4.);
            for material in ["WINDOW_TOP", "BODY", "INTERIOR", "BODY_DULL_PLASTIC"] {
                meshes.push(mesh(
                    &format!("TRAILERB_KIT00_ATTACHMENT{i}_A::{material}"),
                    p,
                    Vec3::ONE,
                ));
            }
        }
        let mut cargo = Cargo::load("SEMIB", &meshes, 0).unwrap();
        let pose = Mat4::from_rotation_translation(Quat::from_rotation_y(1.), Vec3::X * 42.);
        let point = pose.transform_point3(Vec3::Z * 12.);
        cargo.strike(pose, point, 3., Vec3::ZERO, Vec3::ZERO);
        assert_eq!(cargo.bodies.len(), 3);
        assert!(cargo.transform(0).is_none());
        for i in 1..meshes.len() {
            assert!(cargo.transform(i).unwrap().abs_diff_eq(pose, 1e-5));
        }
        cargo.bodies[0].body.position[0] += 1.;
        assert_eq!(cargo.transform(1), cargo.transform(4));
        assert_ne!(cargo.transform(1), cargo.transform(5));
        cargo.reset();
        assert!(cargo.transform(1).is_none());
    }

    #[test]
    fn only_a_hard_deck_hit_releases_logs_and_stakes_once() {
        let mut meshes = Vec::new();
        for i in 1..=7 {
            let half = if i <= 4 {
                Vec3::new(0.4, 0.4, 6.)
            } else {
                Vec3::new(0.08, 1.2, 0.08)
            };
            meshes.push(mesh(
                &format!("TRAILERLOG_KIT00_ATTACHMENT{i}_A::BODY"),
                Vec3::new(-0.8, 2.5, 8.),
                half,
            ));
        }
        assert!(Cargo::load("SEMICRATE", &meshes, 0).is_none());
        assert!(Cargo::load("SEMILOG", &meshes, 1).is_none());
        let mut cargo = Cargo::load("SEMILOG", &meshes, 0).unwrap();
        let deck = Vec3::Z * 13.;
        cargo.strike(Mat4::IDENTITY, deck, 0.3, Vec3::ZERO, Vec3::ZERO);
        cargo.strike(Mat4::IDENTITY, -Vec3::Z * 3., 4., Vec3::ZERO, Vec3::ZERO);
        assert!(cargo.transform(0).is_none());
        cargo.reset();
        cargo.strike(Mat4::IDENTITY, deck, 1.2, Vec3::Z * 12., Vec3::ZERO);
        assert!(cargo.transform(0).is_none());
        cargo.strike(Mat4::IDENTITY, deck, 0.6, Vec3::Z * 12., Vec3::ZERO);
        cargo.strike(Mat4::IDENTITY, deck, 5., Vec3::ZERO, Vec3::ZERO);
        assert_eq!(cargo.bodies.len(), 7);
        assert_eq!(cargo.bodies[0].body.velocity[2], 12.);
        assert_eq!(
            cargo
                .bodies
                .iter()
                .filter(|p| p.ground_probes.is_some())
                .count(),
            4
        );
    }
}
