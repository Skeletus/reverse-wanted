//! Evidence-informed host prop adapter; this is NOT the recovered RBSmackable solver.
//!
//! Original mass/inertia/shape/gravity come from the caller. Translation CCD uses
//! finite OBB SAT and an analytic sphere/OBB distance polynomial. Angular motion
//! uses <=0.025 rad slices and endpoint overlap checks (narrow enter-and-exit
//! rotational contacts remain approximate). Normal impulses are passive, with
//! zero restitution. World contacts reuse M6.2, explicitly a provisional policy
//! for props. BMW integration/forces and its already solved path are untouched;
//! coupled velocity changes take effect in its next integration step.
use crate::{
    native_rigidbody::{native_transform, NativeForceAccumulator, NativeRigidBody},
    static_collision::{self, Contact, Primitive},
    CollisionWorld,
};
use glam::{Quat, Vec3};

#[derive(Clone, Debug)]
pub struct DynamicBody {
    pub id: u64,
    pub body: NativeRigidBody,
    pub half: Vec3,
    /// Host sleep policy:120 low-motion ticks following a support contact.
    pub quiet_ticks: u16,
}
impl DynamicBody {
    pub fn new(id: u64, body: NativeRigidBody, half: Vec3) -> Self {
        Self {
            id,
            body,
            half,
            quiet_ticks: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PropImpact {
    pub id: u64,
    pub fraction: f32,
    pub point: Vec3,
    /// From the vehicle towards the prop.
    pub normal: Vec3,
    pub relative_normal_speed: f32,
    pub impulse: f32,
}

#[derive(Clone, Debug, Default)]
pub struct StepReport {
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
fn world_step(
    prop: &mut DynamicBody,
    previous: &NativeRigidBody,
    world: &CollisionWorld,
    dt: f32,
) -> Vec<Contact> {
    let start = Vec3::from(previous.position);
    let end = Vec3::from(prop.body.position);
    let reach = Vec3::from(prop.body.velocity).length() * dt + prop.half.length() + 0.02;
    let radius = Vec3::splat(reach);
    let triangles = world.static_triangles_near(start.min(end) - radius, start.max(end) + radius);
    static_collision::resolve_world(
        &mut prop.body,
        previous,
        &[Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: prop.half,
        }],
        prop.half,
        &triangles,
        dt,
    )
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
    let mut report = StepReport::default();
    if !dt.is_finite()
        || dt <= 0.
        || dt > 1. / 30.
        || !gravity_y.is_finite()
        || !valid(vehicle)
        || !valid(previous_vehicle)
        || primitives.is_empty()
        || primitives.iter().any(|p| !p.valid())
    {
        return report;
    }
    let mut order: Vec<_> = (0..props.len()).collect();
    order.sort_by_key(|&i| props[i].id);
    let mut previous = vec![None; props.len()];
    for (slot, &i) in order.iter().enumerate() {
        let duplicate = (slot > 0 && props[order[slot - 1]].id == props[i].id)
            || (slot + 1 < order.len() && props[order[slot + 1]].id == props[i].id);
        let prop = &mut props[i];
        if duplicate
            || !valid(&prop.body)
            || !prop.half.is_finite()
            || prop.half.min_element() <= 0.
        {
            report.rejected_ids.push(prop.id);
            continue;
        }
        let old = prop.body.clone();
        previous[i] = Some(old.clone());
        if prop.body.awake {
            prop.body.forces = NativeForceAccumulator {
                force: [0., gravity_y / prop.body.inverse_mass, 0.],
                torque: [0.; 3],
            };
            prop.body.integrate(dt);
            if !resident_sweep(
                world,
                old.position.into(),
                prop.body.position.into(),
                prop.half.length(),
            ) {
                prop.body = old;
                previous[i] = None;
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
    }
    let a0 = Pose::of(previous_vehicle);
    let a1 = Pose::of(vehicle);
    let mut hits = Vec::new();
    for &i in &order {
        let Some(old) = previous[i].as_ref() else {
            continue;
        };
        let prop = &props[i];
        // Bound candidate work before the compound narrow phase.
        let radius = primitives
            .iter()
            .map(|p| p.bounding_radius())
            .fold(0., f32::max)
            + prop.half.length();
        let min = a0.p.min(a1.p) - Vec3::splat(radius);
        let max = a0.p.max(a1.p) + Vec3::splat(radius);
        let b0 = Pose::of(old);
        let b1 = Pose::of(&prop.body);
        if b0.p.min(b1.p).cmpgt(max).any() || b0.p.max(b1.p).cmplt(min).any() {
            continue;
        }
        if let Some(hit) = vehicle_hit(a0, a1, primitives, b0, b1, prop.half) {
            hits.push((i, hit));
        }
    }
    hits.sort_by(|(i, a), (j, b)| a.t.total_cmp(&b.t).then(props[*i].id.cmp(&props[*j].id)));
    for (i, hit) in hits {
        let prop = &mut props[i];
        let old = previous[i].as_ref().expect("validated candidate");
        let ap = a0.lerp(a1, hit.t);
        let bp = Pose::of(old).lerp(Pose::of(&prop.body), hit.t);
        let ra = hit.point - ap.com(vehicle);
        let rb = hit.point - bp.com(&prop.body);
        let va = Vec3::from(vehicle.velocity) + Vec3::from(vehicle.angular_velocity).cross(ra);
        let vb = Vec3::from(prop.body.velocity) + Vec3::from(prop.body.angular_velocity).cross(rb);
        let speed = (vb - va).dot(hit.normal);
        if speed >= -1e-5 {
            continue;
        }
        let n = hit.normal;
        let denominator = vehicle.inverse_mass
            + prop.body.inverse_mass
            + n.dot(
                inverse_inertia(vehicle, ra.cross(n)).cross(ra)
                    + inverse_inertia(&prop.body, rb.cross(n)).cross(rb),
            );
        if !denominator.is_finite() || denominator <= 1e-9 {
            continue;
        }
        let impulse = -speed / denominator;
        if !impulse.is_finite() {
            continue;
        }
        let vehicle_before = vehicle.clone();
        let prop_before = prop.body.clone();
        let quiet_before = prop.quiet_ticks;
        apply(vehicle, -n * impulse, ra);
        apply(&mut prop.body, n * impulse, rb);
        prop.quiet_ticks = 0;
        // Consume only the post-impact portion of the prop's trajectory. Gravity
        // was consumed once above; force-free advance does not double it.
        prop.body.position = bp.p.to_array();
        prop.body.quaternion = bp.q.to_array();
        prop.body.refresh_orientation();
        let at_impact = prop.body.clone();
        let remaining = dt * (1. - hit.t);
        if remaining > 1e-8 {
            prop.body.integrate(remaining);
            prop.body.forces = NativeForceAccumulator::default();
            if !resident_sweep(
                world,
                at_impact.position.into(),
                prop.body.position.into(),
                prop.half.length(),
            ) {
                *vehicle = vehicle_before;
                prop.body = prop_before;
                prop.quiet_ticks = quiet_before;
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
            impulse,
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
    fn energy(b: &NativeRigidBody) -> f32 {
        let w = Quat::from_array(b.quaternion).conjugate() * Vec3::from(b.angular_velocity);
        0.5 * (Vec3::from(b.velocity).length_squared() / b.inverse_mass
            + (w * w).dot(b.local_inertia.into()))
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
    fn no_contact_preserves_every_vehicle_bit_and_unstruck_props() {
        let (old, mut car, mut props) = fixture(50., 30.);
        let car_bits = format!("{car:?}");
        let prop_bits = format!("{:?}", props[0]);
        let out = step(&mut props, &mut car, &old, &shape(), &empty(), DT, -9.81);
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
