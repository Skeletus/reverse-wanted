//! Evidence-informed host prop adapter; this is NOT the recovered RBSmackable solver.
//!
//! Original mass/inertia/shape/gravity come from the caller. Translation CCD uses
//! finite OBB SAT and an analytic sphere/OBB distance polynomial. Angular motion
//! uses <=0.025 rad slices and endpoint overlap checks (narrow enter-and-exit
//! rotational contacts remain approximate). Normal impulses have zero restitution.
//! Two-way pairs use passive impulse exchange; verified unaffected-vehicle pairs
//! retain the vehicle as a moving kinematic driver (69abf0), not an energy-closed pair.
//! World contacts reuse M6.2, explicitly a provisional policy
//! for props. BMW integration/forces and its already solved path are untouched;
//! coupled velocity changes take effect in its next integration step.
use crate::{
    native_rigidbody::{
        native_transform, native_world_inverse_inertia, NativeForceAccumulator, NativeRigidBody,
    },
    static_collision::{self, Contact, Primitive},
    CollisionWorld,
};
use glam::{Quat, Vec3};

/// Native dynamic-pair contact tensor scaling (6982a0 -> 488f70).
/// This affects collision angular response only, never driving/integration inertia.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionResponse {
    pub inertia_scale: Vec3,
}
impl Default for CollisionResponse {
    fn default() -> Self {
        Self {
            inertia_scale: Vec3::ONE,
        }
    }
}
impl CollisionResponse {
    pub fn valid(self) -> bool {
        self.inertia_scale.is_finite() && self.inertia_scale.min_element() > 0.
    }
    pub fn valid_for_inertia(self, inertia: [f32; 3]) -> bool {
        let scaled = Vec3::from(inertia) * self.inertia_scale;
        self.valid() && scaled.is_finite() && scaled.min_element() > 0.
    }
    fn inverse_inertia(self, body: &NativeRigidBody) -> [f32; 16] {
        if self.inertia_scale == Vec3::ONE {
            body.world_inverse_inertia
        } else {
            native_world_inverse_inertia(
                (Vec3::from(body.local_inertia) * self.inertia_scale).to_array(),
                &body.orientation,
            )
        }
    }
}

#[derive(Clone, Debug)]
pub struct DynamicBody {
    pub id: u64,
    pub body: NativeRigidBody,
    pub half: Vec3,
    /// Host sleep policy:120 low-motion ticks following a support contact.
    pub quiet_ticks: u16,
    /// Explicit native per-archetype response, never inferred from mass or name.
    pub vehicle_feedback: VehicleFeedback,
    /// Native fixed-contact state, only for explicitly configured original props.
    pub pin: Option<crate::native_prop_release::PinState>,
    /// Explicit body-local original child boxes. None retains the established
    /// single-box path; Some(empty) means no admitted contacts for that mask.
    pub contact_shapes: Option<Vec<Primitive>>,
    pub world_shapes: Option<Vec<Primitive>>,
    pub ground_probes: Option<Vec<Vec3>>,
    /// Original SIMPLE smackable (684df0), flags 0x20b.
    pub simple_body: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VehicleFeedback {
    #[default]
    TwoWay,
    /// RBVehicle 69abf0: movable kind2 + attribute1f989f01 marks only the
    /// vehicle's temporary contact packet fixed, retaining its point velocity.
    Unaffected,
}
impl DynamicBody {
    fn radius(&self) -> f32 {
        self.contact_shapes
            .iter()
            .chain(self.world_shapes.iter())
            .flatten()
            .map(|p| p.bounding_radius())
            .chain(self.ground_probes.iter().flatten().map(|p| p.length()))
            .fold(self.half.length(), f32::max)
    }
    pub fn new(id: u64, body: NativeRigidBody, half: Vec3) -> Self {
        Self {
            id,
            body,
            half,
            quiet_ticks: 0,
            vehicle_feedback: VehicleFeedback::TwoWay,
            pin: None,
            contact_shapes: None,
            world_shapes: None,
            ground_probes: None,
            simple_body: false,
        }
    }
}

fn prop_hit(
    a0: Pose,
    a1: Pose,
    primitives: &[Primitive],
    b0: Pose,
    b1: Pose,
    prop: &DynamicBody,
) -> Option<Hit> {
    let Some(shapes) = &prop.contact_shapes else {
        return vehicle_hit(a0, a1, primitives, b0, b1, prop.half);
    };
    shapes
        .iter()
        .filter_map(|shape| {
            let Primitive::Box {
                center,
                rotation,
                half,
            } = *shape
            else {
                return None;
            };
            let local = |pose: Pose| Pose {
                p: pose.p + pose.q * center,
                q: pose.q * rotation,
            };
            vehicle_hit(a0, a1, primitives, local(b0), local(b1), half)
        })
        .min_by(|a, b| a.t.total_cmp(&b.t))
}

fn valid_prop_shapes(shapes: &Option<Vec<Primitive>>) -> bool {
    shapes.as_ref().is_none_or(|shapes| {
        shapes.len() <= 32
            && shapes
                .iter()
                .all(|s| matches!(s, Primitive::Box { .. }) && s.valid_with_planar(true))
    })
}

#[derive(Clone, Debug)]
pub struct PropImpact {
    pub id: u64,
    pub fraction: f32,
    pub point: Vec3,
    /// From the vehicle towards the prop.
    pub normal: Vec3,
    pub relative_normal_speed: f32,
    pub relative_velocity: Vec3,
    pub impulse: f32,
    pub vehicle_linear_impulse: Vec3,
    pub prop_linear_impulse: Vec3,
    pub vehicle_delta_angular_velocity: Vec3,
    pub prop_delta_angular_velocity: Vec3,
    pub solver_iterations: u32,
    /// True only on the pin-bit transition that dispatches WORLD_DETACHED.
    pub released: bool,
}

#[derive(Clone, Debug, Default)]
pub struct StepReport {
    pub broadphase_candidates: usize,
    pub narrowphase_hits: usize,
    pub impacts: Vec<PropImpact>,
    pub world_contacts: Vec<(u64, Contact)>,
    pub rejected_ids: Vec<u64>,
    pub residency_blocked_ids: Vec<u64>,
}

#[derive(Clone, Copy)]
struct Pose {
    p: Vec3,
    q: Quat,
}
impl Pose {
    fn of(b: &NativeRigidBody) -> Self {
        Self {
            p: b.position.into(),
            q: Quat::from_array(b.quaternion),
        }
    }
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            p: self.p.lerp(other.p, t),
            q: self.q.slerp(other.q, t),
        }
    }
    fn com(self, body: &NativeRigidBody) -> Vec3 {
        self.p + self.q * Vec3::from(body.local_com_offset)
    }
}
#[derive(Clone, Copy)]
struct BoxPose {
    p: Vec3,
    q: Quat,
    h: Vec3,
}
impl BoxPose {
    fn axes(self) -> [Vec3; 3] {
        [self.q * Vec3::X, self.q * Vec3::Y, self.q * Vec3::Z]
    }
    fn closest(self, p: Vec3) -> Vec3 {
        self.p + self.q * (self.q.conjugate() * (p - self.p)).clamp(-self.h, self.h)
    }
    fn radius(self, n: Vec3) -> f32 {
        let axes = self.axes();
        self.h.x * axes[0].dot(n).abs()
            + self.h.y * axes[1].dot(n).abs()
            + self.h.z * axes[2].dot(n).abs()
    }
}
#[derive(Clone, Copy)]
struct Hit {
    t: f32,
    normal: Vec3,
    point: Vec3,
}

fn valid(b: &NativeRigidBody) -> bool {
    b.inverse_mass.is_finite()
        && b.inverse_mass > 0.
        && b.position
            .iter()
            .chain(b.velocity.iter())
            .chain(b.angular_velocity.iter())
            .chain(b.quaternion.iter())
            .chain(b.local_inertia.iter())
            .chain(b.local_com_offset.iter())
            .chain(b.world_inverse_inertia.iter())
            .chain(b.forces.force.iter())
            .chain(b.forces.torque.iter())
            .all(|v| v.is_finite())
        && b.local_inertia.iter().all(|v| *v > 0.)
        && (Quat::from_array(b.quaternion).length_squared() - 1.).abs() < 0.001
}

/// Translational SAT: the15 finite-box separating axes are sufficient.
fn boxes(a: BoxPose, da: Vec3, b: BoxPose, db: Vec3) -> Option<Hit> {
    let aa = a.axes();
    let ba = b.axes();
    let mut axes = Vec::with_capacity(15);
    axes.extend(aa);
    axes.extend(ba);
    for x in aa {
        for y in ba {
            let n = x.cross(y);
            if n.length_squared() > 1e-10 {
                axes.push(n.normalize());
            }
        }
    }
    let relative = b.p - a.p;
    let motion = db - da;
    let mut enter = 0_f32;
    let mut exit = 1_f32;
    let mut normal = Vec3::ZERO;
    let mut overlap = true;
    let mut depth = f32::INFINITY;
    let mut overlap_normal = Vec3::ZERO;
    for axis in axes {
        let center = relative.dot(axis);
        let radius = a.radius(axis) + b.radius(axis);
        let distance = radius - center.abs();
        overlap &= distance >= 0.;
        if distance < depth {
            depth = distance;
            overlap_normal = if center >= 0. { axis } else { -axis };
        }
        let speed = motion.dot(axis);
        if speed.abs() < 1e-9 {
            if center.abs() > radius {
                return None;
            }
            continue;
        }
        let t0 = (-radius - center) / speed;
        let t1 = (radius - center) / speed;
        let lo = t0.min(t1);
        let hi = t0.max(t1);
        if lo > enter {
            enter = lo;
            normal = if speed < 0. { axis } else { -axis };
        }
        exit = exit.min(hi);
        if enter > exit {
            return None;
        }
    }
    if overlap {
        normal = overlap_normal;
        enter = 0.;
    }
    if !(0. ..=1.).contains(&enter) || exit < 0. || normal.length_squared() < 0.5 {
        return None;
    }
    let at = BoxPose {
        p: a.p + da * enter,
        ..a
    };
    let bt = BoxPose {
        p: b.p + db * enter,
        ..b
    };
    // Closest points give a centered contact for face-face symmetry and a
    // geometry-dependent lever for off-center contact; no fixed launch lever.
    let pa = at.closest(bt.p);
    let pb = bt.closest(pa);
    Some(Hit {
        t: enter,
        normal,
        point: (pa + pb) * 0.5,
    })
}

/// Exact ray distance to an OBB: closest-point regions change only at the six
/// coordinate/box-face crossings. In each interval the squared distance is a
/// quadratic, including finite edges/corners (no inflated AABB false positives).
fn sphere_box(p: Vec3, dp: Vec3, r: f32, b: BoxPose, db: Vec3) -> Option<Hit> {
    let origin = b.q.conjugate() * (p - b.p);
    let motion = b.q.conjugate() * (dp - db);
    let mut breaks = vec![0_f32, 1.];
    for i in 0..3 {
        if motion[i].abs() > 1e-9 {
            for edge in [-b.h[i], b.h[i]] {
                let t = (edge - origin[i]) / motion[i];
                if t > 0. && t < 1. {
                    breaks.push(t);
                }
            }
        }
    }
    breaks.sort_by(f32::total_cmp);
    breaks.dedup();
    for interval in breaks.windows(2) {
        let lo = interval[0];
        let hi = interval[1];
        let mid = (lo + hi) * 0.5;
        let mut c = 0_f64;
        let mut linear = 0_f64;
        let mut quadratic = 0_f64;
        for i in 0..3 {
            let x = origin[i] + motion[i] * mid;
            let edge = if x < -b.h[i] {
                -b.h[i]
            } else if x > b.h[i] {
                b.h[i]
            } else {
                continue;
            };
            let o = (origin[i] - edge) as f64;
            let d = motion[i] as f64;
            c += o * o;
            linear += 2. * o * d;
            quadratic += d * d;
        }
        c -= (r as f64).powi(2);
        let f = |t: f32| quadratic * (t as f64).powi(2) + linear * t as f64 + c;
        let t = if f(lo) <= 1e-10 {
            lo
        } else {
            if quadratic < 1e-20 {
                continue;
            }
            let discriminant = linear * linear - 4. * quadratic * c;
            if discriminant < 0. {
                continue;
            }
            let root = ((-linear - discriminant.sqrt()) / (2. * quadratic)) as f32;
            if root < lo - 1e-6 || root > hi + 1e-6 {
                continue;
            }
            root.clamp(lo, hi)
        };
        let local = origin + motion * t;
        let closest = local.clamp(-b.h, b.h);
        let delta = closest - local;
        let n = if delta.length_squared() > 1e-12 {
            delta.normalize()
        } else {
            let margin = b.h - local.abs();
            let axis = if margin.x <= margin.y && margin.x <= margin.z {
                0
            } else if margin.y <= margin.z {
                1
            } else {
                2
            };
            let mut n = Vec3::ZERO;
            n[axis] = if local[axis] >= 0. { -1. } else { 1. };
            n
        };
        return Some(Hit {
            t,
            normal: b.q * n,
            point: b.p + db * t + b.q * closest,
        });
    }
    None
}

fn vehicle_hit(
    a0: Pose,
    a1: Pose,
    primitives: &[Primitive],
    b0: Pose,
    b1: Pose,
    half: Vec3,
) -> Option<Hit> {
    let angle =
        a0.q.angle_between(a1.q)
            .abs()
            .max(b0.q.angle_between(b1.q).abs());
    let slices = (angle / 0.025).ceil().clamp(1., 128.) as usize;
    for slice in 0..slices {
        let t0 = slice as f32 / slices as f32;
        let t1 = (slice + 1) as f32 / slices as f32;
        let a = a0.lerp(a1, t0);
        let an = a0.lerp(a1, t1);
        let b = b0.lerp(b1, t0);
        let bn = b0.lerp(b1, t1);
        let box_b = BoxPose {
            p: b.p,
            q: b.q,
            h: half,
        };
        let mut best: Option<Hit> = None;
        for primitive in primitives {
            let mut hit = match *primitive {
                Primitive::Box {
                    center,
                    rotation,
                    half,
                } => {
                    let p = a.p + a.q * center;
                    let pn = an.p + an.q * center;
                    boxes(
                        BoxPose {
                            p,
                            q: a.q * rotation,
                            h: half,
                        },
                        pn - p,
                        box_b,
                        bn.p - b.p,
                    )
                }
                Primitive::Sphere { center, radius } => {
                    let p = a.p + a.q * center;
                    let pn = an.p + an.q * center;
                    sphere_box(p, pn - p, radius, box_b, bn.p - b.p)
                }
            };
            if hit.is_none() && slices > 1 {
                let box_end = BoxPose {
                    p: bn.p,
                    q: bn.q,
                    h: half,
                };
                hit = match *primitive {
                    Primitive::Box {
                        center,
                        rotation,
                        half,
                    } => boxes(
                        BoxPose {
                            p: an.p + an.q * center,
                            q: an.q * rotation,
                            h: half,
                        },
                        Vec3::ZERO,
                        box_end,
                        Vec3::ZERO,
                    ),
                    Primitive::Sphere { center, radius } => sphere_box(
                        an.p + an.q * center,
                        Vec3::ZERO,
                        radius,
                        box_end,
                        Vec3::ZERO,
                    ),
                }
                .map(|mut h| {
                    h.t = 1.;
                    h
                });
            }
            if let Some(mut h) = hit {
                h.t = t0 + (t1 - t0) * h.t;
                if best.is_none_or(|old| h.t < old.t) {
                    best = Some(h);
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

fn inverse_inertia(b: &NativeRigidBody, v: Vec3) -> Vec3 {
    native_transform(v.to_array(), &b.world_inverse_inertia).into()
}
fn apply(b: &mut NativeRigidBody, impulse: Vec3, lever: Vec3) {
    b.velocity = (Vec3::from(b.velocity) + impulse * b.inverse_mass).to_array();
    b.angular_velocity =
        (Vec3::from(b.angular_velocity) + inverse_inertia(b, lever.cross(impulse))).to_array();
    b.awake = true;
}

fn apply_vehicle(b: &mut NativeRigidBody, impulse: Vec3, lever: Vec3, contact_inverse: &[f32; 16]) {
    b.velocity = (Vec3::from(b.velocity) + impulse * b.inverse_mass).to_array();
    b.angular_velocity = (Vec3::from(b.angular_velocity)
        + Vec3::from(native_transform(
            lever.cross(impulse).to_array(),
            contact_inverse,
        )))
    .to_array();
    b.awake = true;
}
fn world_step(
    prop: &mut DynamicBody,
    previous: &NativeRigidBody,
    world: &CollisionWorld,
    dt: f32,
) -> Vec<Contact> {
    let start = Vec3::from(previous.position);
    let end = Vec3::from(prop.body.position);
    let reach = Vec3::from(prop.body.velocity).length() * dt + prop.radius() + 0.02;
    let radius = Vec3::splat(reach);
    let triangles = world.static_triangles_near(start.min(end) - radius, start.max(end) + radius);
    let fallback = [Primitive::Box {
        center: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        half: prop.half,
    }];
    let shapes = prop.world_shapes.as_deref().unwrap_or(&fallback);
    if let Some(probes) = &prop.ground_probes {
        let (terrain, obstacles): (Vec<_>, Vec<_>) = triangles
            .into_iter()
            .partition(|source| source.owner.is_none() && source.triangle_id & 0x8000_0000 == 0);
        let mut contacts = static_collision::resolve_world(
            &mut prop.body,
            previous,
            shapes,
            prop.half,
            &obstacles,
            dt,
        );
        contacts.extend(static_collision::resolve_ground(
            &mut prop.body,
            prop.half,
            probes,
            &terrain,
            dt,
        ));
        return contacts;
    }
    if shapes.iter().any(|shape| shape.planar_box()) {
        return static_collision::resolve_planar_prop(
            &mut prop.body,
            previous,
            shapes,
            &triangles,
            dt,
        );
    }
    static_collision::resolve_world(&mut prop.body, previous, shapes, prop.half, &triangles, dt)
}
fn resident_sweep(world: &CollisionWorld, start: Vec3, end: Vec3, radius: f32) -> bool {
    // Residency is XZ ownership, never a ground-height test: falling from a
    // bridge remains legal. Check intermediate positions across sector seams.
    let slices = (start.distance(end) / 1.).ceil().clamp(1., 256.) as usize;
    (0..=slices).all(|i| {
        let p = start.lerp(end, i as f32 / slices as f32);
        [
            Vec3::ZERO,
            Vec3::new(radius, 0., radius),
            Vec3::new(radius, 0., -radius),
            Vec3::new(-radius, 0., radius),
            Vec3::new(-radius, 0., -radius),
        ]
        .into_iter()
        .all(|offset| world.resident_at(p + offset))
    })
}

/// One120Hz host prop step. Caller owns streaming/activation and must only pass
/// resident supported bodies. Missing resident ground must be handled by freezing
/// the owner's props, not by substituting synthetic ground. Duplicate IDs and
/// invalid bodies are rejected without mutation. Prop-prop response is unsupported.
#[allow(clippy::too_many_arguments)]
pub fn step(
    props: &mut [DynamicBody],
    vehicle: &mut NativeRigidBody,
    previous_vehicle: &NativeRigidBody,
    primitives: &[Primitive],
    world: &CollisionWorld,
    dt: f32,
    gravity_y: f32,
) -> StepReport {
    step_with_vehicle_response(
        props,
        vehicle,
        previous_vehicle,
        primitives,
        world,
        dt,
        gravity_y,
        CollisionResponse::default(),
    )
}

/// Dynamic-pair response with an explicit, asset-derived vehicle contact tensor.
/// Supported cone/pylon contacts use unit prop response coefficients. This is
/// deliberately separate from M6.2 static-wall response and native driving forces.
#[allow(clippy::too_many_arguments)]
pub fn step_with_vehicle_response(
    props: &mut [DynamicBody],
    vehicle: &mut NativeRigidBody,
    previous_vehicle: &NativeRigidBody,
    primitives: &[Primitive],
    world: &CollisionWorld,
    dt: f32,
    gravity_y: f32,
    response: CollisionResponse,
) -> StepReport {
    step_or_contact(
        props,
        vehicle,
        previous_vehicle,
        primitives,
        world,
        dt,
        Some(gravity_y),
        response,
        None,
    )
}

/// Solve a second vehicle against props already integrated by the session.
pub fn contact_stepped_props(
    props: &mut [DynamicBody],
    vehicle: &mut NativeRigidBody,
    previous_vehicle: &NativeRigidBody,
    primitives: &[Primitive],
    world: &CollisionWorld,
    dt: f32,
) -> StepReport {
    step_or_contact(
        props,
        vehicle,
        previous_vehicle,
        primitives,
        world,
        dt,
        None,
        CollisionResponse::default(),
        None,
    )
}

/// Reuse shape bounds across a group of vehicles contacting the same props.
/// Each query still reads the current prop positions after earlier contacts.
pub struct SteppedProps<'a> {
    props: &'a mut [DynamicBody],
    radii: &'a [f32],
}

impl<'a> SteppedProps<'a> {
    pub fn new(props: &'a mut [DynamicBody], scratch: &'a mut Vec<f32>) -> Self {
        scratch.clear();
        scratch.extend(props.iter().map(DynamicBody::radius));
        Self { props, radii: scratch }
    }

    pub fn contact(
        &mut self,
        vehicle: &mut NativeRigidBody,
        previous_vehicle: &NativeRigidBody,
        primitives: &[Primitive],
        world: &CollisionWorld,
        dt: f32,
    ) -> StepReport {
        step_or_contact(
            self.props, vehicle, previous_vehicle, primitives, world, dt, None,
            CollisionResponse::default(), Some(self.radii),
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn step_or_contact(
    props: &mut [DynamicBody],
    vehicle: &mut NativeRigidBody,
    previous_vehicle: &NativeRigidBody,
    primitives: &[Primitive],
    world: &CollisionWorld,
    dt: f32,
    gravity_y: Option<f32>,
    response: CollisionResponse,
    prop_radii: Option<&[f32]>,
) -> StepReport {
    let mut report = StepReport::default();
    if !dt.is_finite()
        || dt <= 0.
        || dt > 1. / 30.
        || gravity_y.is_some_and(|g| !g.is_finite())
        || !response.valid_for_inertia(vehicle.local_inertia)
        || !valid(vehicle)
        || !valid(previous_vehicle)
        || primitives.is_empty()
        || primitives.iter().any(|p| !p.valid())
    {
        return report;
    }
    let a0 = Pose::of(previous_vehicle);
    let a1 = Pose::of(vehicle);
    let vehicle_radius = primitives
        .iter()
        .map(|p| p.bounding_radius())
        .fold(0., f32::max);
    let swept_min = a0.p.min(a1.p);
    let swept_max = a0.p.max(a1.p);
    let mut order: Vec<_> = (0..props.len())
        .filter(|&i| {
            if gravity_y.is_some() {
                return true;
            }
            let prop = &props[i];
            let position = Vec3::from(prop.body.position);
            let radius = Vec3::splat(vehicle_radius + prop_radii.map_or_else(|| prop.radius(), |r| r[i]));
            !position.cmpgt(swept_max + radius).any() && !position.cmplt(swept_min - radius).any()
        })
        .collect();
    order.sort_by_key(|&i| props[i].id);
    let mut hits = Vec::new();
    for (slot, &i) in order.iter().enumerate() {
        let duplicate = (slot > 0 && props[order[slot - 1]].id == props[i].id)
            || (slot + 1 < order.len() && props[order[slot + 1]].id == props[i].id);
        let prop = &mut props[i];
        if duplicate
            || !valid(&prop.body)
            || !prop.half.is_finite()
            || prop.half.min_element() <= 0.
            || !valid_prop_shapes(&prop.contact_shapes)
            || !valid_prop_shapes(&prop.world_shapes)
            || prop
                .ground_probes
                .as_ref()
                .is_some_and(|p| p.len() > 64 || p.iter().any(|v| !v.is_finite()))
            || prop
                .pin
                .is_some_and(|p| !p.threshold.is_finite() || p.threshold < 0.)
        {
            report.rejected_ids.push(prop.id);
            continue;
        }
        let b0 = Pose::of(&prop.body);
        if prop.simple_body {
            // 684f10 applies gravity. Flags 8 and 0x200 advance position and
            // orientation; flags 1 and 2 suppress both rigid-body pair maps.
            if let Some(gravity_y) = gravity_y.filter(|_| prop.body.awake) {
                let mut velocity = Vec3::from(prop.body.velocity);
                velocity.y += gravity_y * dt;
                let next = b0.p + velocity * dt;
                if !resident_sweep(world, b0.p, next, prop.radius()) {
                    report.residency_blocked_ids.push(prop.id);
                    continue;
                }
                prop.body.velocity = velocity.to_array();
                prop.body.position = next.to_array();
                let omega = Vec3::from(prop.body.angular_velocity) * dt;
                let dq = Quat::from_xyzw(omega.x, omega.y, omega.z, 0.) * b0.q;
                prop.body.quaternion = (b0.q + dq * 0.5).normalize().to_array();
                prop.body.refresh_orientation();
            }
            continue;
        }
        if let Some(gravity_y) =
            gravity_y.filter(|_| prop.body.awake && !prop.pin.is_some_and(|p| p.pinned))
        {
            let old = prop.body.clone();
            prop.body.forces = NativeForceAccumulator {
                force: [0., gravity_y / prop.body.inverse_mass, 0.],
                torque: [0.; 3],
            };
            prop.body.integrate(dt);
            if !resident_sweep(
                world,
                old.position.into(),
                prop.body.position.into(),
                prop.radius(),
            ) {
                prop.body = old;
                report.residency_blocked_ids.push(prop.id);
                continue;
            }
            prop.body.forces = NativeForceAccumulator::default();
            let contacts = world_step(prop, &old, world, dt);
            let supported = contacts.iter().any(|c| c.normal.y > 0.4);
            // The shared solver permits sub-skin gravity travel before the next
            // contact. Keep the quiet timer across that single gravity increment,
            // but only enter sleep on a fresh actual supporting contact.
            let quiet_speed = 0.05 + gravity_y.abs() * dt;
            if (supported || prop.quiet_ticks > 0)
                && Vec3::from(prop.body.velocity).length_squared() < quiet_speed * quiet_speed
                && Vec3::from(prop.body.angular_velocity).length_squared() < 0.0025
            {
                prop.quiet_ticks = prop.quiet_ticks.saturating_add(1);
                if prop.quiet_ticks >= 120 && supported {
                    prop.body.awake = false;
                    prop.body.velocity = [0.; 3];
                    prop.body.angular_velocity = [0.; 3];
                }
            } else {
                prop.quiet_ticks = 0;
            }
            report
                .world_contacts
                .extend(contacts.into_iter().map(|c| (prop.id, c)));
        }
        // Bound candidate work before the compound narrow phase.
        let radius = Vec3::splat(vehicle_radius + prop_radii.map_or_else(|| prop.radius(), |r| r[i]));
        let min = swept_min - radius;
        let max = swept_max + radius;
        let b1 = Pose::of(&prop.body);
        if b0.p.min(b1.p).cmpgt(max).any() || b0.p.max(b1.p).cmplt(min).any() {
            continue;
        }
        report.broadphase_candidates += 1;
        if let Some(hit) = prop_hit(a0, a1, primitives, b0, b1, prop) {
            hits.push((i, hit, b0));
        }
    }
    report.narrowphase_hits = hits.len();
    hits.sort_by(|(i, a, _), (j, b, _)| a.t.total_cmp(&b.t).then(props[*i].id.cmp(&props[*j].id)));
    for (i, hit, b0) in hits {
        let prop = &mut props[i];
        let ap = a0.lerp(a1, hit.t);
        let bp = b0.lerp(Pose::of(&prop.body), hit.t);
        let ra = hit.point - ap.com(vehicle);
        let rb = hit.point - bp.com(&prop.body);
        let va = Vec3::from(vehicle.velocity) + Vec3::from(vehicle.angular_velocity).cross(ra);
        let vb = Vec3::from(prop.body.velocity) + Vec3::from(prop.body.angular_velocity).cross(rb);
        let speed = (vb - va).dot(hit.normal);
        if speed >= -1e-5 {
            continue;
        }
        let n = hit.normal;
        let pin_before = prop.pin;
        let was_pinned = pin_before.is_some_and(|p| p.pinned);
        let released = if let Some(pin) = &mut prop.pin {
            let mut pins = [
                crate::native_prop_release::PinState {
                    pinned: false,
                    threshold: 0.,
                },
                *pin,
            ];
            let Some(release) = crate::native_prop_release::evaluate(
                [vehicle.inverse_mass.recip(), prop.body.inverse_mass.recip()],
                speed,
                &mut pins,
            ) else {
                continue;
            };
            *pin = pins[1];
            release.released[1]
        } else {
            false
        };
        let pinned = prop.pin.is_some_and(|p| p.pinned);
        let vehicle_unaffected =
            !was_pinned && prop.vehicle_feedback == VehicleFeedback::Unaffected;
        let contact_inverse = if vehicle_unaffected {
            [0.; 16]
        } else {
            response.inverse_inertia(vehicle)
        };
        if !contact_inverse.iter().all(|v| v.is_finite()) {
            prop.pin = pin_before;
            continue;
        }
        let denominator = if vehicle_unaffected {
            0.
        } else {
            vehicle.inverse_mass
        } + if pinned { 0. } else { prop.body.inverse_mass }
            + n.dot(
                Vec3::from(native_transform(ra.cross(n).to_array(), &contact_inverse)).cross(ra)
                    + if pinned {
                        Vec3::ZERO
                    } else {
                        inverse_inertia(&prop.body, rb.cross(n)).cross(rb)
                    },
            );
        if !denominator.is_finite() || denominator <= 1e-9 {
            prop.pin = pin_before;
            continue;
        }
        let impulse = -speed / denominator;
        if !impulse.is_finite() {
            prop.pin = pin_before;
            continue;
        }
        let vehicle_before = vehicle.clone();
        let prop_before = prop.body.clone();
        let quiet_before = prop.quiet_ticks;
        let vehicle_linear_impulse = if vehicle_unaffected {
            Vec3::ZERO
        } else {
            -n * impulse
        };
        let prop_linear_impulse = if pinned { Vec3::ZERO } else { n * impulse };
        if !vehicle_unaffected {
            apply_vehicle(vehicle, vehicle_linear_impulse, ra, &contact_inverse);
        }
        if !pinned {
            apply(&mut prop.body, prop_linear_impulse, rb);
        }
        let vehicle_delta_angular_velocity =
            Vec3::from(vehicle.angular_velocity) - Vec3::from(vehicle_before.angular_velocity);
        let prop_delta_angular_velocity =
            Vec3::from(prop.body.angular_velocity) - Vec3::from(prop_before.angular_velocity);
        prop.quiet_ticks = 0;
        // Consume only the post-impact portion of the prop's trajectory. Gravity
        // was consumed once above; force-free advance does not double it.
        prop.body.position = bp.p.to_array();
        prop.body.quaternion = bp.q.to_array();
        prop.body.refresh_orientation();
        let at_impact = prop.body.clone();
        let remaining = if gravity_y.is_some() {
            dt * (1. - hit.t)
        } else {
            0.
        };
        if remaining > 1e-8 && !pinned {
            prop.body.integrate(remaining);
            prop.body.forces = NativeForceAccumulator::default();
            if !resident_sweep(
                world,
                at_impact.position.into(),
                prop.body.position.into(),
                prop.radius(),
            ) {
                *vehicle = vehicle_before;
                prop.body = prop_before;
                prop.quiet_ticks = quiet_before;
                prop.pin = pin_before;
                report.residency_blocked_ids.push(prop.id);
                continue;
            }
            report.world_contacts.extend(
                world_step(prop, &at_impact, world, remaining)
                    .into_iter()
                    .map(|c| (prop.id, c)),
            );
        }
        report.impacts.push(PropImpact {
            id: prop.id,
            fraction: hit.t,
            point: hit.point,
            normal: n,
            relative_normal_speed: speed,
            relative_velocity: vb - va,
            impulse,
            vehicle_linear_impulse,
            prop_linear_impulse,
            vehicle_delta_angular_velocity,
            prop_delta_angular_velocity,
            solver_iterations: 1,
            released,
        });
    }
    report.rejected_ids.sort_unstable();
    report.rejected_ids.dedup();
    report.residency_blocked_ids.sort_unstable();
    report.residency_blocked_ids.dedup();
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_child_boxes_preserve_gaps_and_local_rotation() {
        let half = Vec3::new(3., 1., 1.);
        let mut prop = DynamicBody::new(99, body(Vec3::ZERO, Vec3::ZERO, 100., half), half);
        let b = Pose {
            p: Vec3::ZERO,
            q: Quat::IDENTITY,
        };
        let a0 = Pose {
            p: Vec3::new(0., 0., -4.),
            q: Quat::IDENTITY,
        };
        let a1 = Pose {
            p: Vec3::new(0., 0., 4.),
            q: Quat::IDENTITY,
        };
        let vehicle = [Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: Vec3::splat(0.2),
        }];
        assert!(prop_hit(a0, a1, &vehicle, b, b, &prop).is_some());
        prop.contact_shapes = Some(
            [-2., 2.]
                .into_iter()
                .map(|x| Primitive::Box {
                    center: Vec3::X * x,
                    rotation: Quat::from_rotation_y(0.4),
                    half: Vec3::splat(0.3),
                })
                .collect(),
        );
        assert!(
            prop_hit(a0, a1, &vehicle, b, b, &prop).is_none(),
            "aggregate bounds must not fill child gaps"
        );
        let offset = |p: Pose| Pose {
            p: p.p + Vec3::X * 2.,
            ..p
        };
        assert!(prop_hit(offset(a0), offset(a1), &vehicle, b, b, &prop).is_some());
        prop.contact_shapes = Some(vec![]);
        assert!(prop_hit(offset(a0), offset(a1), &vehicle, b, b, &prop).is_none());
    }
    #[test]
    fn planar_prop_contacts_keep_zero_thickness_for_bmw_and_terrain() {
        let native_half = Vec3::new(0.45, 0.025, 0.47);
        let sheet = Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: Vec3::new(native_half.x, 0., native_half.z),
        };
        assert!(!sheet.valid());
        assert!(sheet.valid_with_planar(true));
        assert!(!Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: Vec3::new(1., 0., 0.)
        }
        .valid_with_planar(true));
        let at = |y| Pose {
            p: Vec3::Y * y,
            q: Quat::IDENTITY,
        };
        let mut prop = DynamicBody::new(
            7,
            body(Vec3::ZERO, Vec3::ZERO, 100., native_half),
            native_half,
        );
        prop.contact_shapes = Some(vec![sheet]);
        prop.world_shapes = Some(vec![sheet]);
        for vehicle in [
            Primitive::Sphere {
                center: Vec3::ZERO,
                radius: 0.1,
            },
            Primitive::Box {
                center: Vec3::ZERO,
                rotation: Quat::IDENTITY,
                half: Vec3::splat(0.1),
            },
        ] {
            for side in [-1., 1.] {
                assert!(prop_hit(
                    at(side * 0.12),
                    at(side * 0.11),
                    &[vehicle],
                    at(0.),
                    at(0.),
                    &prop
                )
                .is_none());
                let hit = prop_hit(
                    at(side * 0.12),
                    at(side * 0.08),
                    &[vehicle],
                    at(0.),
                    at(0.),
                    &prop,
                )
                .unwrap();
                assert!((hit.t - 0.5).abs() < 1e-5);
                assert!(hit.point.is_finite() && hit.normal.is_finite());
            }
        }
        for triangle_id in [0, 0x8000_0000] {
            let mut world = empty();
            world
                .set_static_geometry(vec![CollisionTriangle {
                    owner: None,
                    triangle: Triangle::new(
                        Vec3::new(-10., 0., -10.),
                        Vec3::new(0., 0., 10.),
                        Vec3::new(10., 0., -10.),
                    ),
                    sector: 1,
                    resource: 1,
                    triangle_id,
                    material: 0,
                }])
                .unwrap();
            let previous = body(Vec3::Y * 0.03, -Vec3::Y * 3., 100., native_half);
            prop.body = previous.clone();
            prop.body.position[1] = 0.01;
            assert!(world_step(&mut prop, &previous, &world, DT).is_empty());
            prop.body.position[1] = -0.01;
            let contacts = world_step(&mut prop, &previous, &world, DT);
            assert!(contacts.iter().any(|c| c.normal_impulse > 0.));
            assert!(contacts
                .iter()
                .all(|c| c.point.is_finite() && c.normal.is_finite()));
            assert!(prop
                .body
                .position
                .iter()
                .chain(&prop.body.velocity)
                .all(|v| v.is_finite()));
        }
    }

    #[test]
    fn fragment_ground_points_select_terrain_without_filling_box_gaps() {
        let mut world = empty();
        world
            .set_static_geometry(vec![static_collision::CollisionTriangle {
                owner: None,
                triangle: crate::Triangle::new(
                    Vec3::new(-10., 0., -10.),
                    Vec3::new(10., 0., -10.),
                    Vec3::new(0., 0., 10.),
                ),
                sector: 1,
                resource: 1,
                triangle_id: 0,
                material: 0,
            }])
            .unwrap();
        let half = Vec3::splat(0.1);
        let native = body(Vec3::new(0., 0.2, 0.), -Vec3::Y, 100., half);
        let mut prop = DynamicBody::new(7, native.clone(), half);
        prop.world_shapes = Some(vec![]);
        prop.ground_probes = Some(vec![Vec3::new(0., -0.5, 0.)]);
        let contacts = world_step(&mut prop, &native, &world, 1. / 120.);
        assert_eq!(contacts.len(), 1);
        assert!(contacts[0].normal.abs_diff_eq(Vec3::Y, 1e-6));
        assert!((prop.body.position[1] - 0.5).abs() < 1e-6);
        assert!(contacts[0].normal_impulse > 0.);
    }
    use crate::{static_collision::CollisionTriangle, Triangle};
    const DT: f32 = 1. / 120.;
    fn body(p: Vec3, v: Vec3, mass: f32, half: Vec3) -> NativeRigidBody {
        let mut b = NativeRigidBody {
            position: p.to_array(),
            velocity: v.to_array(),
            angular_velocity: [0.; 3],
            quaternion: Quat::IDENTITY.to_array(),
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: [
                mass * (half.y * half.y + half.z * half.z),
                mass * (half.x * half.x + half.z * half.z),
                mass * (half.x * half.x + half.y * half.y),
            ],
            local_com_offset: [0.; 3],
            inverse_mass: 1. / mass,
            forces: NativeForceAccumulator::default(),
            awake: true,
        };
        b.refresh_orientation();
        b
    }
    fn shape() -> Vec<Primitive> {
        vec![Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: Vec3::new(1., 0.5, 2.),
        }]
    }
    fn empty() -> CollisionWorld {
        let mut world = CollisionWorld::unloaded();
        world
            .set_residency_bounds(Vec3::splat(-1000.), Vec3::splat(1000.))
            .unwrap();
        world
    }
    fn cone(id: u64, p: Vec3) -> DynamicBody {
        let half = Vec3::new(0.263, 0.370, 0.263);
        let mut b = body(p, Vec3::ZERO, 100., half);
        b.awake = false;
        DynamicBody::new(id, b, half)
    }
    fn fixture(speed: f32, x: f32) -> (NativeRigidBody, NativeRigidBody, Vec<DynamicBody>) {
        let old = body(
            Vec3::new(0., 0., -2.273),
            Vec3::Z * speed,
            1300.,
            Vec3::new(1., 0.5, 2.),
        );
        let mut car = old.clone();
        car.integrate(DT);
        (old, car, vec![cone(1, Vec3::new(x, 0., 0.))])
    }
    #[test]
    #[ignore = "release-mode timing benchmark"]
    fn sleeping_prop_tick_cost() {
        let (old, car, _) = fixture(0., 0.);
        let world = empty();
        let shapes = shape();
        for count in [100, 1000] {
            let mut props: Vec<_> = (0..count)
                .map(|i| cone(i, Vec3::new(10. + i as f32, 0., 0.)))
                .collect();
            let mut samples = Vec::new();
            let mut current = car.clone();
            for tick in 0..5200 {
                let start = std::time::Instant::now();
                let report = step(&mut props, &mut current, &old, &shapes, &world, DT, -9.81);
                let ns = start.elapsed().as_nanos();
                assert_eq!(report.broadphase_candidates, 0);
                assert!(report.rejected_ids.is_empty());
                if tick >= 200 {
                    samples.push(ns);
                }
            }
            samples.sort_unstable();
            eprintln!(
                "{count} sleeping props: p50={} p95={} p99={} ns/tick",
                samples[2500], samples[4750], samples[4950]
            );
        }
    }

    fn energy(b: &NativeRigidBody) -> f32 {
        let w = Quat::from_array(b.quaternion).conjugate() * Vec3::from(b.angular_velocity);
        0.5 * (Vec3::from(b.velocity).length_squared() / b.inverse_mass
            + (w * w).dot(b.local_inertia.into()))
    }
    #[test]
    fn pinned_prop_uses_native_release_gate_and_emits_one_transition() {
        for (speed, released) in [(0.1, false), (0.2, true), (250. / 3.6, true)] {
            let (mut old, _, mut props) = fixture(speed, 0.);
            old.position[2] += 0.0101;
            let mut car = old.clone();
            car.integrate(DT);
            props[0].pin = Some(crate::native_prop_release::PinState {
                pinned: true,
                threshold: 150.,
            });
            props[0].body.awake = true;
            let original_position = props[0].body.position;
            let out = step(&mut props, &mut car, &old, &shape(), &empty(), DT, -13.);
            assert_eq!(out.impacts.len(), 1, "speed {speed}");
            assert_eq!(out.impacts[0].released, released);
            assert_eq!(props[0].pin.unwrap().pinned, !released);
            if !released {
                assert_eq!(props[0].body.position, original_position);
                assert_eq!(props[0].body.velocity, [0.; 3]);
                assert_eq!(out.impacts[0].prop_linear_impulse, Vec3::ZERO);
                assert_ne!(out.impacts[0].vehicle_linear_impulse, Vec3::ZERO);
            } else {
                assert!(out.impacts[0].prop_linear_impulse.length() > 0.);
                // A second controlled contact does not recreate WORLD_DETACHED.
                props[0].body = cone(1, Vec3::ZERO).body;
                car = old.clone();
                car.integrate(DT);
                let repeat = step(&mut props, &mut car, &old, &shape(), &empty(), DT, 0.);
                assert_eq!(repeat.impacts.len(), 1);
                assert!(!repeat.impacts[0].released);
            }
        }
    }
    #[test]
    fn civilian_pass_releases_pinned_prop_without_second_gravity_step() {
        let (old, mut car, mut props) = fixture(20., 0.);
        props[0].pin = Some(crate::native_prop_release::PinState {
            pinned: true,
            threshold: 150.,
        });
        props.push(cone(2, Vec3::X * 25.));
        props[1].body.awake = true;
        let untouched = props[1].body.position;
        let mut cached_props = props.clone();
        let mut cached_car = car.clone();
        let report = contact_stepped_props(&mut props, &mut car, &old, &shape(), &empty(), DT);
        let cached_report = SteppedProps::new(&mut cached_props, &mut Vec::new())
            .contact(&mut cached_car, &old, &shape(), &empty(), DT);
        assert_eq!(cached_report.broadphase_candidates, report.broadphase_candidates);
        assert_eq!(cached_report.impacts.len(), report.impacts.len());
        assert_eq!(cached_car.velocity, car.velocity);
        assert_eq!(cached_car.angular_velocity, car.angular_velocity);
        assert_eq!(cached_props[0].body.velocity, props[0].body.velocity);
        assert_eq!(report.impacts.len(), 1);
        assert!(report.impacts[0].released);
        assert!(props[0].body.velocity[2] > 0.);
        assert_eq!(props[1].body.position, untouched);
        assert_eq!(props[1].body.velocity, [0.; 3]);
    }
    #[test]
    fn twenty_to_180_kmh_transfer_passive_momentum_without_wall_response() {
        for kmh in [20., 60., 120., 180.] {
            let (old, mut car, mut props) = fixture(kmh / 3.6, 0.);
            let before = Vec3::from(car.velocity) / car.inverse_mass;
            let e = energy(&car);
            let out = step(&mut props, &mut car, &old, &shape(), &empty(), DT, 0.);
            assert_eq!(out.impacts.len(), 1, "{kmh}");
            let p = &props[0].body;
            assert!(p.awake && p.velocity[2] > 0., "{kmh}");
            assert!(
                car.velocity[2] > (kmh / 3.6) * 0.9,
                "tiny object became a wall: {kmh}"
            );
            let after = Vec3::from(car.velocity) / car.inverse_mass
                + Vec3::from(p.velocity) / p.inverse_mass;
            assert!(
                (after - before).length() < 0.01,
                "{kmh}: {after:?} vs {before:?}"
            );
            assert!(
                energy(&car) + energy(p) <= e * 1.00001,
                "energy injected: {kmh}"
            );
            assert!(out.impacts[0].fraction >= 0. && out.impacts[0].fraction <= 1.);
        }
    }
    #[test]
    fn mirrored_off_center_contacts_reverse_yaw_and_tumble() {
        let run = |x| {
            let (old, mut car, mut props) = fixture(50., x);
            let out = step(&mut props, &mut car, &old, &shape(), &empty(), DT, 0.);
            assert_eq!(out.impacts.len(), 1);
            (car, props.remove(0).body)
        };
        let (left, lp) = run(-1.1);
        let (right, rp) = run(1.1);
        assert!(lp.angular_velocity[1].abs() > 0.01);
        assert!((left.angular_velocity[1] + right.angular_velocity[1]).abs() < 1e-4);
        assert!((lp.angular_velocity[1] + rp.angular_velocity[1]).abs() < 1e-4);
        assert!((lp.velocity[2] - rp.velocity[2]).abs() < 1e-4);
    }
    #[test]
    fn native_pair_tensor_reduces_yaw_without_reducing_prop_launch_or_changing_body_inertia() {
        let response = CollisionResponse {
            inertia_scale: Vec3::new(4., 15., 3.),
        };
        for kmh in [60., 120., 180., 220., 250.] {
            let mut mirrored_yaw = 0.;
            for offset in [-1.1, 0., 1.1] {
                let (old, mut car, mut props) = fixture(kmh / 3.6, offset);
                let mut legacy_car = car.clone();
                let mut legacy_props = props.clone();
                let legacy = step(
                    &mut legacy_props,
                    &mut legacy_car,
                    &old,
                    &shape(),
                    &empty(),
                    DT,
                    0.,
                );
                let result = step_with_vehicle_response(
                    &mut props,
                    &mut car,
                    &old,
                    &shape(),
                    &empty(),
                    DT,
                    0.,
                    response,
                );
                assert_eq!(result.impacts.len(), 1);
                let hit = &result.impacts[0];
                let torque =
                    (hit.point - Vec3::from(old.position)).cross(-hit.normal * hit.impulse);
                assert!(
                    (car.angular_velocity[1] - torque.y / (old.local_inertia[1] * 15.)).abs()
                        < 1e-6
                );
                assert_eq!(car.local_inertia, old.local_inertia);
                assert_eq!(car.world_inverse_inertia, old.world_inverse_inertia);
                assert_eq!(car.inverse_mass, old.inverse_mass);
                assert!(hit.impulse >= legacy.impacts[0].impulse * 0.9999);
                assert!(
                    Vec3::from(props[0].body.velocity).length()
                        >= Vec3::from(legacy_props[0].body.velocity).length() * 0.9999
                );
                let momentum_error = (Vec3::from(car.velocity) - Vec3::from(old.velocity))
                    / car.inverse_mass
                    + Vec3::from(props[0].body.velocity) / props[0].body.inverse_mass;
                assert!(momentum_error.length() < 0.02);
                if offset == 0. {
                    assert_eq!(car.angular_velocity[1], 0.);
                } else {
                    assert!(
                        car.angular_velocity[1].abs() < legacy_car.angular_velocity[1].abs() / 10.
                    );
                    assert!(Vec3::from(props[0].body.angular_velocity).length() > 0.01);
                    mirrored_yaw += car.angular_velocity[1];
                }
            }
            assert!(mirrored_yaw.abs() < 1e-6);
        }
    }
    #[test]
    fn invalid_contact_response_is_rejected_without_mutating_either_body() {
        for scale in [
            Vec3::ZERO,
            Vec3::splat(-1.),
            Vec3::splat(f32::NAN),
            Vec3::splat(f32::INFINITY),
            Vec3::splat(f32::MAX),
        ] {
            let (old, mut car, mut props) = fixture(250. / 3.6, 1.1);
            let before = format!("{car:?}{props:?}");
            let result = step_with_vehicle_response(
                &mut props,
                &mut car,
                &old,
                &shape(),
                &empty(),
                DT,
                0.,
                CollisionResponse {
                    inertia_scale: scale,
                },
            );
            assert!(result.impacts.is_empty());
            assert_eq!(format!("{car:?}{props:?}"), before);
        }
    }
    #[test]
    fn flagged_movable_props_keep_vehicle_state_exact_and_use_its_contact_velocity() {
        let response = CollisionResponse {
            inertia_scale: Vec3::new(4., 15., 3.),
        };
        for kmh in [60., 120., 180., 220., 250.] {
            for offset in [-1.1, 0., 1.1] {
                let (old, mut car, mut props) = fixture(kmh / 3.6, offset);
                props[0].vehicle_feedback = VehicleFeedback::Unaffected;
                let before = format!("{car:?}");
                let result = step_with_vehicle_response(
                    &mut props,
                    &mut car,
                    &old,
                    &shape(),
                    &empty(),
                    DT,
                    0.,
                    response,
                );
                assert_eq!(result.impacts.len(), 1);
                let hit = &result.impacts[0];
                assert_eq!(format!("{car:?}"), before);
                assert_eq!(hit.vehicle_linear_impulse, Vec3::ZERO);
                assert_eq!(hit.vehicle_delta_angular_velocity, Vec3::ZERO);
                assert!(hit.relative_normal_speed < -1.);
                assert!(hit.prop_linear_impulse.length() > 0.);
                assert!(Vec3::from(props[0].body.velocity).length() > kmh / 3.6 * 0.5);
                if offset != 0. {
                    assert!(hit.prop_delta_angular_velocity.length() > 0.01);
                }
                // The responding degrees of freedom are only those of the prop.
                let rb = hit.point - Vec3::new(offset, 0., 0.);
                let initial_prop = cone(1, Vec3::new(offset, 0., 0.));
                let k = initial_prop.body.inverse_mass
                    + hit
                        .normal
                        .dot(inverse_inertia(&initial_prop.body, rb.cross(hit.normal)).cross(rb));
                assert!((hit.impulse * k + hit.relative_normal_speed).abs() < 0.0001);
            }
        }
        // A moving/rotating vehicle is kinematic for this pair, not stationary.
        let (mut old, _, mut props) = fixture(0., 1.1);
        old.position[2] += 0.02;
        old.angular_velocity[1] = -1.;
        let mut car = old.clone();
        props[0].vehicle_feedback = VehicleFeedback::Unaffected;
        let before = format!("{car:?}");
        let result = step_with_vehicle_response(
            &mut props,
            &mut car,
            &old,
            &shape(),
            &empty(),
            DT,
            0.,
            response,
        );
        assert!(
            !result.impacts.is_empty(),
            "angular point motion must transfer to the prop"
        );
        assert_eq!(format!("{car:?}"), before);
    }
    #[test]
    fn no_contact_preserves_every_vehicle_bit_and_unstruck_props() {
        let (old, mut car, mut props) = fixture(50., 30.);
        let car_bits = format!("{car:?}");
        let prop_bits = format!("{:?}", props[0]);
        let out = step_with_vehicle_response(
            &mut props,
            &mut car,
            &old,
            &shape(),
            &empty(),
            DT,
            -9.81,
            CollisionResponse {
                inertia_scale: Vec3::new(4., 15., 3.),
            },
        );
        assert!(out.impacts.is_empty());
        assert_eq!(format!("{car:?}"), car_bits);
        assert_eq!(format!("{:?}", props[0]), prop_bits);
    }
    #[test]
    fn sphere_ccd_hits_thin_prop_and_rejects_rounded_corner_near_miss() {
        let b = BoxPose {
            p: Vec3::ZERO,
            q: Quat::IDENTITY,
            h: Vec3::splat(0.05),
        };
        let hit = sphere_box(Vec3::new(0., 0., -1.), Vec3::Z * 2., 0.1, b, Vec3::ZERO).unwrap();
        assert!((hit.t - 0.425).abs() < 1e-5);
        assert!(sphere_box(Vec3::new(0.13, 0.13, -1.), Vec3::Z * 2., 0.1, b, Vec3::ZERO).is_none());
        let old = body(Vec3::new(0., 0., -1.), Vec3::Z * 300., 1300., Vec3::ONE);
        let mut car = old.clone();
        car.integrate(DT);
        let mut props = vec![DynamicBody::new(
            3,
            body(Vec3::ZERO, Vec3::ZERO, 100., b.h),
            b.h,
        )];
        let out = step(
            &mut props,
            &mut car,
            &old,
            &[Primitive::Sphere {
                center: Vec3::ZERO,
                radius: 0.1,
            }],
            &empty(),
            DT,
            0.,
        );
        assert_eq!(out.impacts.len(), 1);
        assert!(props[0].body.velocity[2] > 0.);
    }
    #[test]
    fn ordering_is_deterministic_and_duplicates_fail_closed() {
        let (old, car, _) = fixture(30., 0.);
        let initial = vec![
            cone(20, Vec3::new(-0.5, 0., 0.)),
            cone(10, Vec3::new(0.5, 0., 0.)),
        ];
        let mut a = initial.clone();
        let mut b = initial;
        b.reverse();
        let mut ca = car.clone();
        let mut cb = car;
        let ra = step(&mut a, &mut ca, &old, &shape(), &empty(), DT, 0.);
        let rb = step(&mut b, &mut cb, &old, &shape(), &empty(), DT, 0.);
        assert_eq!(format!("{ca:?}"), format!("{cb:?}"));
        assert_eq!(format!("{:?}", ra.impacts), format!("{:?}", rb.impacts));
        a.sort_by_key(|p| p.id);
        b.sort_by_key(|p| p.id);
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        let mut duplicates = vec![cone(3, Vec3::ZERO), cone(3, Vec3::ZERO)];
        let before = format!("{duplicates:?}");
        let out = step(&mut duplicates, &mut ca, &old, &shape(), &empty(), DT, 0.);
        assert_eq!(out.rejected_ids, vec![3]);
        assert_eq!(format!("{duplicates:?}"), before);
    }
    fn scene(wall: bool) -> CollisionWorld {
        let mut world = empty();
        let s = 50.;
        let points = if wall {
            [
                Vec3::new(2., -s, -s),
                Vec3::new(2., s, -s),
                Vec3::new(2., s, s),
                Vec3::new(2., -s, s),
            ]
        } else {
            [
                Vec3::new(-s, 0., -s),
                Vec3::new(-s, 0., s),
                Vec3::new(s, 0., s),
                Vec3::new(s, 0., -s),
            ]
        };
        world
            .set_static_geometry(
                [[0, 1, 2], [0, 2, 3]]
                    .into_iter()
                    .enumerate()
                    .map(|(i, t)| CollisionTriangle {
                        owner: None,
                        triangle: Triangle::new(points[t[0]], points[t[1]], points[t[2]]),
                        sector: 1,
                        resource: 7,
                        triangle_id: i as u32,
                        material: 4,
                    })
                    .collect(),
            )
            .unwrap();
        world
    }
    fn distant_car() -> NativeRigidBody {
        body(Vec3::splat(-100.), Vec3::ZERO, 1300., Vec3::ONE)
    }
    #[test]
    fn falling_tumbling_prop_lands_slides_and_sleeps_on_original_solver() {
        let mut props = vec![cone(1, Vec3::new(0., 3., 0.))];
        props[0].body.awake = true;
        props[0].body.velocity = [3., 0., 0.];
        props[0].body.angular_velocity = [0.5, 1., 0.3];
        let old = distant_car();
        let mut car = old.clone();
        let world = scene(false);
        let mut contacts = 0;
        for _ in 0..1200 {
            let out = step(&mut props, &mut car, &old, &shape(), &world, DT, -9.81);
            contacts += out.world_contacts.len();
            assert!(valid(&props[0].body));
            assert!(props[0].body.position[1] > 0.2);
        }
        assert!(contacts > 0);
        assert!(
            props[0].body.velocity.iter().all(|v| v.abs() < 0.05),
            "{:?}",
            props[0]
        );
        assert!(!props[0].body.awake, "did not settle: {:?}", props[0]);
    }
    #[test]
    fn prop_ccd_stops_at_wall() {
        let mut props = vec![cone(1, Vec3::ZERO)];
        props[0].body.awake = true;
        props[0].body.velocity = [100., 0., 0.];
        let old = distant_car();
        let mut car = old.clone();
        let world = scene(true);
        let mut count = 0;
        for _ in 0..10 {
            count += step(&mut props, &mut car, &old, &shape(), &world, DT, 0.)
                .world_contacts
                .len();
        }
        assert!(count > 0);
        assert!(props[0].body.position[0] <= 1.738);
        assert!(props[0].body.velocity[0].abs() < 0.1);
    }
    #[test]
    fn separating_contacts_do_not_duplicate_impulses_and_invalid_input_is_untouched() {
        let (old, mut car, mut props) = fixture(50., 0.);
        assert_eq!(
            step(&mut props, &mut car, &old, &shape(), &empty(), DT, 0.)
                .impacts
                .len(),
            1
        );
        let previous = car.clone();
        let out = step(&mut props, &mut car, &previous, &shape(), &empty(), DT, 0.);
        assert!(out.impacts.is_empty());
        props[0].body.velocity[0] = f32::NAN;
        let before = format!("{:?}", props[0]);
        let out = step(&mut props, &mut car, &previous, &shape(), &empty(), DT, 0.);
        assert_eq!(out.rejected_ids, vec![1]);
        assert_eq!(format!("{:?}", props[0]), before);
    }
    #[test]
    fn missing_residency_freezes_without_erasing_velocity_or_inventing_ground() {
        let mut props = vec![cone(1, Vec3::new(0., 10., 0.))];
        props[0].body.awake = true;
        props[0].body.velocity = [5., -2., 0.];
        let before = format!("{:?}", props[0]);
        let old = distant_car();
        let mut car = old.clone();
        let missing = CollisionWorld::unloaded();
        let out = step(&mut props, &mut car, &old, &shape(), &missing, DT, -9.81);
        assert_eq!(out.residency_blocked_ids, vec![1]);
        assert_eq!(format!("{:?}", props[0]), before);
        let out = step(&mut props, &mut car, &old, &shape(), &empty(), DT, -9.81);
        assert!(out.residency_blocked_ids.is_empty());
        assert!(props[0].body.position[1] < 10.);
    }
}

#[path = "vehicle_contact.rs"]
pub mod vehicle_contact;
