//! Reduced-motion fifth wheel. The tractor steers, the trailer's tandem
//! rolls along its own heading. Contacts use the resulting compound pose.
use crate::{
    npc_motion::{CivilianDriver, TrafficBody},
    traffic_cargo::Cargo,
    traffic_grounds::CrashWheel,
};
use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
use nfsmw_render::{Mesh, MeshTransform};
use nfsmw_vehicle::{static_collision::Primitive, CollisionWorld, State};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct TrailerRig {
    /// Pin relative to the cab's tire plane, also the mesh pivot.
    pin: Vec3,
    limits: [f32; 2],
    drawbar: f32,
    first_mesh: usize,
    pub shapes: Arc<[Primitive]>,
    pub wheels: Arc<[CrashWheel]>,
    masses: [f32; 2],
    centers: [Vec3; 2],
    inertias: [Vec3; 2],
    bounds: (Vec3, Vec3),
    rotation: Quat,
    pub cargo: Option<Cargo>,
}

fn orientation(s: State) -> Quat {
    Quat::from_euler(EulerRot::YXZ, s.yaw, s.pitch, s.roll)
}

fn rotate_about(q: Quat, pin: Vec3) -> Mat4 {
    Mat4::from_rotation_translation(q, pin - q * pin)
}

impl TrailerRig {
    pub fn rear_extent(&self, heading: f32) -> f32 {
        let (center, half) = self.bounds;
        let axis = Quat::from_rotation_y(-heading) * Vec3::Z;
        axis.dot(center) + axis.abs().dot(half)
    }

    pub fn new(
        pin: Vec3,
        limits: [f32; 2],
        drawbar: f32,
        first_mesh: usize,
        meshes: &[Mesh],
        name: &str,
        shapes: Vec<Primitive>,
        wheels: Vec<CrashWheel>,
        masses: [f32; 2],
        centers: [Vec3; 2],
        inertias: [Vec3; 2],
    ) -> Result<Self, &'static str> {
        if !drawbar.is_finite() || drawbar <= 0. {
            return Err("trailer bogie must sit behind its kingpin");
        }
        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = -low;
        for mesh in &meshes[first_mesh..] {
            if mesh.name.ends_with("::CIVILIAN_OPTICS") {
                continue;
            }
            for vertex in &mesh.vertices {
                low = low.min(vertex.position.into());
                high = high.max(vertex.position.into());
            }
        }
        if !low.is_finite() || !high.is_finite() {
            return Err("missing trailer geometry");
        }
        Ok(Self {
            pin,
            limits,
            drawbar,
            first_mesh,
            shapes: shapes.into(),
            wheels: wheels.into(),
            masses,
            centers,
            inertias,
            bounds: ((low + high) * 0.5, (high - low) * 0.5),
            rotation: Quat::IDENTITY,
            cargo: Cargo::load(name, meshes, first_mesh),
        })
    }

    pub fn properties(&self, height: f32) -> (Vec3, Vec3) {
        let [a, b] = self.masses;
        let [cab, tow] = self.centers;
        let pin = self.pin - Vec3::Y * height;
        let d = pin + self.rotation * (tow - pin) - cab;
        let squared = d * d;
        // Diagonal of R I R^T, then shift both tensors to the shared COM.
        let r = Mat3::from_quat(self.rotation);
        let i = self.inertias[1];
        let rotated =
            r.x_axis * r.x_axis * i.x + r.y_axis * r.y_axis * i.y + r.z_axis * r.z_axis * i.z;
        let parallel = (Vec3::splat(squared.element_sum()) - squared) * (a * b / (a + b));
        (
            cab + d * (b / (a + b)),
            self.inertias[0] + rotated + parallel,
        )
    }

    fn follow(&mut self, old: State, new: State, height: f32, world: &CollisionWorld) {
        let pin = self.pin - Vec3::Y * height;
        let cab = orientation(new);
        let hitch = new.position + cab * pin;
        // The previous tandem must move along its rolling direction. Using
        // the actual hitch displacement handles backing up and cab overhang.
        let axle = orientation(old) * (pin + self.rotation * Vec3::Z * self.drawbar);
        let d = cab.conjugate() * ((old.position - new.position) + axle) - pin;
        let yaw = d.x.atan2(d.z).clamp(-self.limits[1], self.limits[1]);
        let swing = Quat::from_rotation_y(yaw);
        let flat = hitch + cab * swing * Vec3::new(0., -self.pin.y, self.drawbar);
        let reach = self.drawbar * self.limits[0].sin();
        // Only the current deck can support the tandem. Missing sectors
        // leave the trailer on the cab's plane.
        let pitch = world
            .ground_height_and_normal(flat, reach, reach)
            .filter(|(_, normal)| normal.y >= 0.707)
            .map_or(0., |(road, _)| {
                ((flat.y - road) / self.drawbar).clamp(-1., 1.).asin()
            })
            .clamp(-self.limits[0], self.limits[0]);
        self.rotation = swing * Quat::from_rotation_x(pitch);
    }

    pub fn obstacle(&self, driver: &CivilianDriver, state: State, blocked: bool) -> TrafficBody {
        let (center, half) = self.bounds;
        let matrix = driver.model_matrix(state) * rotate_about(self.rotation, self.pin);
        let rear = matrix.transform_vector3(Vec3::Z);
        TrafficBody {
            state: State {
                position: matrix.transform_point3(center.with_y(driver.height)),
                yaw: rear.x.atan2(rear.z),
                ..state
            },
            half_length: half.z,
            half_width: half.x,
            lane: Some(driver.route.lane()),
            blocked,
        }
    }
}

impl CivilianDriver {
    fn model_matrix(&self, state: State) -> Mat4 {
        let q = orientation(state);
        Mat4::from_rotation_translation(q, state.position - q * Vec3::Y * self.height)
    }

    pub fn strike_load(&mut self, state: State, point: Vec3, delta_speed: f32) {
        let cab = self.model_matrix(state);
        if let Some(rig) = &mut self.trailer {
            if let Some(cargo) = &mut rig.cargo {
                let tow = cab * rotate_about(rig.rotation, rig.pin);
                let com = state.position + orientation(state) * self.local_com;
                let arm = tow.transform_point3(Vec3::ZERO) - com;
                cargo.strike(
                    tow,
                    point,
                    delta_speed,
                    state.velocity + state.angular_velocity.cross(arm),
                    state.angular_velocity,
                );
            }
        }
    }

    pub fn reset_trailer(&mut self) {
        if let Some(rig) = &mut self.trailer {
            rig.rotation = Quat::IDENTITY;
            if let Some(cargo) = &mut rig.cargo {
                cargo.reset();
            }
            self.pose_trailer();
        }
    }

    pub fn follow_trailer(&mut self, old: State, new: State, world: &CollisionWorld) {
        if let Some(rig) = &mut self.trailer {
            rig.follow(old, new, self.height, world);
            self.pose_trailer();
        }
    }

    fn pose_trailer(&mut self) {
        let Some(rig) = &self.trailer else {
            return;
        };
        let pin = rig.pin - Vec3::Y * self.height;
        let q = rig.rotation;
        let pose = |p| pin + q * (p - pin);
        // Always pose from the authored data. Pooled vehicles share the
        // rest geometry but must not accumulate or share articulation.
        let shapes = Arc::make_mut(&mut self.collision_shapes);
        let start = shapes.len() - rig.shapes.len();
        for (dst, &src) in shapes[start..].iter_mut().zip(&*rig.shapes) {
            *dst = match src {
                Primitive::Box {
                    center,
                    rotation,
                    half,
                } => Primitive::Box {
                    center: pose(center),
                    rotation: q * rotation,
                    half,
                },
                Primitive::Sphere { center, radius } => Primitive::Sphere {
                    center: pose(center),
                    radius,
                },
            };
        }
        let wheels = Arc::make_mut(&mut self.crash_wheels);
        let start = wheels.len() - rig.wheels.len();
        for (dst, src) in wheels[start..].iter_mut().zip(&*rig.wheels) {
            dst.center = pose(src.center);
            dst.orientation = q * src.orientation;
        }
        let (com, inertia) = rig.properties(self.height);
        self.local_com = com;
        self.inertia_per_kg = inertia / (rig.masses[0] + rig.masses[1]);
    }

    pub fn transforms<'a>(
        &'a self,
        state: State,
        meshes: std::ops::Range<usize>,
    ) -> impl Iterator<Item = MeshTransform> + 'a {
        let cab = self.model_matrix(state);
        let trailer = self
            .trailer
            .as_deref()
            .map(|rig| (rig, cab * rotate_about(rig.rotation, rig.pin)));
        let mut wheels = self.wheel_meshes.iter().peekable();
        meshes.enumerate().map(move |(i, mesh_index)| {
            let mut matrix = cab;
            if let Some((rig, tow)) = trailer.filter(|(rig, _)| i >= rig.first_mesh) {
                matrix = rig
                    .cargo
                    .as_ref()
                    .and_then(|c| c.transform(i))
                    .unwrap_or(tow);
            }
            if let Some(&(.., slot, center)) = wheels.next_if(|(mesh, _, _)| *mesh == i) {
                let steer = state.front_steering.get(slot).copied().unwrap_or(0.);
                let spin = state.wheel_rotations[slot % 4];
                matrix *= rotate_about(
                    Quat::from_rotation_y(steer) * Quat::from_rotation_x(-spin),
                    center.into(),
                );
            }
            MeshTransform {
                mesh_index,
                matrix: matrix.to_cols_array_2d(),
            }
        })
    }
}
