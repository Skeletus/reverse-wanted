//! Provisional host-side static contact adapter, NOT a recovered native solver.
//!
//! The caller supplies verified geometry and asset-decoded child volumes.
//! Translation uses continuous box/triangle SAT and analytic sphere/triangle
//! face, edge and vertex sweeps; angular sweeps use
//! <= 0.025 rad subdivisions. Manifolds clip the finite triangle against the
//! oriented boxes, or use the sphere's closest triangle point. The batched
//! impulse policy uses zero restitution and 0.35
//! Coulomb friction. Those policy values are deliberately NOT original values.
//! No-contact calls preserve every body bit. Forces and torque accumulators are
//! never changed here: the existing integrator has already consumed this tick.
use crate::{
    native_rigidbody::{native_transform, NativeRigidBody},
    Triangle,
};
use glam::{Quat, Vec3};

const SKIN: f32 = 0.001;
const FRICTION: f32 = 0.35;
const ITERATIONS: usize = 128;

/// Asset-decoded child volumes, in the native body's local coordinate system.
#[derive(Clone, Copy, Debug)]
pub enum Primitive {
    Box {
        center: Vec3,
        rotation: Quat,
        half: Vec3,
    },
    Sphere {
        center: Vec3,
        radius: f32,
    },
}
impl Primitive {
    pub fn bounding_radius(self) -> f32 {
        match self {
            Self::Box { center, half, .. } => center.length() + half.length(),
            Self::Sphere { center, radius } => center.length() + radius,
        }
    }
    pub(crate) fn valid(self) -> bool {
        self.valid_with_planar(false)
    }
    pub(crate) fn planar_box(self) -> bool {
        matches!(self, Self::Box { half, .. } if half.min_element() == 0.
            && half.to_array().into_iter().filter(|v| *v > 0.).count() == 2)
    }
    pub(crate) fn valid_with_planar(self, allow_planar: bool) -> bool {
        match self {
            Self::Box {
                center,
                rotation,
                half,
            } => {
                center.is_finite()
                    && rotation.is_finite()
                    && (rotation.length_squared() - 1.).abs() < 0.001
                    && half.is_finite()
                    && (half.min_element() > 0. || (allow_planar && self.planar_box()))
            }
            Self::Sphere { center, radius } => {
                center.is_finite() && radius.is_finite() && radius > 0.
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CollisionTriangle {
    pub owner: Option<[u8; 16]>,
    pub triangle: Triangle,
    pub sector: u32,
    pub resource: u32,
    pub triangle_id: u32,
    pub material: u32,
}

#[derive(Clone, Debug)]
pub struct Contact {
    pub owner: Option<[u8; 16]>,
    pub point: Vec3,
    /// Points out of the static surface towards the chassis.
    pub normal: Vec3,
    pub penetration: f32,
    /// Pre-solver chassis point velocity (the static body has zero velocity).
    pub relative_velocity: Vec3,
    pub normal_impulse: f32,
    pub tangent_impulse: Vec3,
    pub linear_impulse: Vec3,
    /// Positive gap at assembly for a future hit proved by the swept query.
    /// Such a contact is speculative, not a claim of current penetration.
    pub separation: f32,
    /// Allowed closing speed -separation / remaining horizon; zero at contact.
    pub normal_velocity_target: f32,
    /// World COM at the first solve represented by this telemetry record.
    pub center_of_mass: Vec3,
    /// Sum of actual lever-arm cross incremental impulses, including friction.
    pub angular_impulse: Vec3,
    pub position_correction: Vec3,
    pub solver_iterations: u32,
    pub sector: u32,
    pub resource: u32,
    pub triangle_id: u32,
    pub material: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Hit {
    pub(super) fraction: f32,
    normal: Vec3,
    depth: f32,
    rotated: bool,
}

/// Continuous SAT for a translating OBB, against a finite, two-sided triangle.
/// Rotation is held constant in this kernel; resolve subdivides angular motion.
fn sweep(center: Vec3, rotation: Quat, half: Vec3, delta: Vec3, t: Triangle) -> Option<Hit> {
    let inverse = rotation.conjugate();
    let vertices = [t.a, t.b, t.c].map(|v| inverse * (v - center));
    let motion = inverse * delta;
    let edges = [
        vertices[1] - vertices[0],
        vertices[2] - vertices[1],
        vertices[0] - vertices[2],
    ];
    let face = edges[0].cross(edges[1]);
    if face.length_squared() < 1e-12 {
        return None;
    }
    let axes = [Vec3::X, Vec3::Y, Vec3::Z, face.normalize()]
        .into_iter()
        .chain(edges.into_iter().flat_map(|edge| {
            [Vec3::X, Vec3::Y, Vec3::Z]
                .into_iter()
                .map(move |axis| edge.cross(axis))
                .filter(|cross| cross.length_squared() > 1e-12)
                .map(Vec3::normalize)
        }));
    let mut entry = f32::NEG_INFINITY;
    let mut exit: f32 = 1.;
    let mut entry_normal = Vec3::ZERO;
    let mut min_depth = f32::INFINITY;
    let mut overlap_normal = Vec3::ZERO;
    let mut overlaps = true;
    for axis in axes {
        let radius = half.dot(axis.abs());
        let projected = vertices.map(|v| axis.dot(v));
        let low = projected.into_iter().fold(f32::INFINITY, f32::min);
        let high = projected.into_iter().fold(f32::NEG_INFINITY, f32::max);
        let lower = low - radius;
        let upper = high + radius;
        overlaps &= lower <= 0. && upper >= 0.;
        let (depth, normal) = if upper < -lower {
            (upper, axis)
        } else {
            (-lower, -axis)
        };
        if depth < min_depth {
            min_depth = depth;
            overlap_normal = normal;
        }
        let speed = motion.dot(axis);
        if speed.abs() < 1e-9 {
            if lower > 0. || upper < 0. {
                return None;
            }
            continue;
        }
        let a = lower / speed;
        let b = upper / speed;
        let enter = a.min(b);
        if enter > entry {
            entry = enter;
            entry_normal = if speed > 0. { -axis } else { axis };
        }
        exit = exit.min(a.max(b));
        if entry > exit {
            return None;
        }
    }
    if overlaps {
        let normal = rotation * overlap_normal;
        // A touching body moving away or tangent must be allowed to leave/slide.
        // Permit sub-millimetre closing motion inside the solver's geometric
        // slop. Otherwise f32 residual velocities at kilometre-scale map
        // coordinates repeatedly consume the zero-time impact budget.
        if min_depth <= SKIN && delta.dot(normal) >= -SKIN {
            return None;
        }
        return Some(Hit {
            fraction: 0.,
            normal,
            depth: min_depth.max(0.),
            rotated: false,
        });
    }
    if !(0. ..=1.).contains(&entry) || exit < 0. {
        return None;
    }
    Some(Hit {
        fraction: entry,
        normal: rotation * entry_normal,
        depth: 0.,
        rotated: false,
    })
}

fn motion_hit(
    center: Vec3,
    rotation: Quat,
    destination: Vec3,
    destination_q: Quat,
    half: Vec3,
    t: Triangle,
) -> Option<Hit> {
    let translated = sweep(center, rotation, half, destination - center, t);
    if rotation.dot(destination_q).abs() > 0.9999999 {
        return translated;
    }
    // Angular endpoint containment complements continuous translation. Each
    // small angular interval is bisected to overlap. Very narrow enter-and-exit
    // angular events remain a stated approximation rather than native parity.
    let Some(mut hit) = sweep(destination, destination_q, half, Vec3::ZERO, t) else {
        return translated;
    };
    let mut lo = 0.;
    let mut hi = 1.;
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        if let Some(overlap) = sweep(
            center.lerp(destination, mid),
            rotation.slerp(destination_q, mid),
            half,
            Vec3::ZERO,
            t,
        ) {
            hi = mid;
            hit = overlap;
        } else {
            lo = mid;
        }
    }
    hit.fraction = hi;
    hit.rotated = true;
    if translated.is_some_and(|t| t.fraction <= hit.fraction) {
        translated
    } else {
        Some(hit)
    }
}

fn manifold(center: Vec3, rotation: Quat, half: Vec3, t: Triangle) -> Vec<Vec3> {
    let inverse = rotation.conjugate();
    let mut polygon = [t.a, t.b, t.c].map(|v| inverse * (v - center)).to_vec();
    for axis in 0..3 {
        for sign in [-1., 1.] {
            let mut clipped = Vec::new();
            for i in 0..polygon.len() {
                let a = polygon[i];
                let b = polygon[(i + 1) % polygon.len()];
                let da = sign * a[axis] - half[axis] - SKIN;
                let db = sign * b[axis] - half[axis] - SKIN;
                if da <= 0. {
                    clipped.push(a);
                }
                if (da <= 0.) != (db <= 0.) {
                    clipped.push(a + (b - a) * (da / (da - db)));
                }
            }
            polygon = clipped;
        }
    }
    polygon.into_iter().map(|v| center + rotation * v).collect()
}

fn roots(a: f32, b: f32, c: f32) -> Vec<f32> {
    let (a, b, c) = (a as f64, b as f64, c as f64);
    if a.abs() < 1e-16 {
        return Vec::new();
    }
    let discriminant = b * b - 4. * a * c;
    if discriminant < 0. {
        return Vec::new();
    }
    let s = discriminant.sqrt();
    [(-b - s) / (2. * a), (-b + s) / (2. * a)]
        .into_iter()
        .filter(|t| (0. ..=1.).contains(t))
        .map(|t| t as f32)
        .collect()
}

/// Analytic translation CCD against triangle faces, finite edge cylinders and
/// vertices. The union is the exact radius-offset of a finite triangle.
pub(super) fn sphere_sweep(center: Vec3, radius: f32, delta: Vec3, triangle: Triangle) -> Option<Hit> {
    // Work relative to one source vertex. Subtracting two contact positions at
    // kilometre-scale world coordinates needlessly perturbs a face's normal.
    let center = center - triangle.a;
    let triangle = Triangle::new(Vec3::ZERO, triangle.b - triangle.a, triangle.c - triangle.a);
    let face = (triangle.b - triangle.a)
        .cross(triangle.c - triangle.a)
        .normalize_or_zero();
    if face == Vec3::ZERO {
        return None;
    }
    let closest = crate::closest_point(triangle, center);
    let offset = center - closest;
    let distance = offset.length();
    if distance <= radius {
        let normal = if distance > 1e-8 {
            offset / distance
        } else if delta.dot(face) > 0. {
            -face
        } else {
            face
        };
        let depth = radius - distance;
        if depth <= SKIN && delta.dot(normal) >= -SKIN {
            return None;
        }
        return Some(Hit {
            fraction: 0.,
            normal,
            depth,
            rotated: false,
        });
    }
    let mut candidates = Vec::new();
    let speed = delta.dot(face);
    let signed = (center - triangle.a).dot(face);
    if speed.abs() > 1e-9 {
        for side in [-1., 1.] {
            let fraction = (side * radius - signed) / speed;
            if (0. ..=1.).contains(&fraction) {
                let at = center + delta * fraction;
                let point = at - face * (side * radius);
                if crate::closest_point(triangle, point).distance_squared(point) < 1e-6 {
                    candidates.push((fraction, Some(face * side)));
                }
            }
        }
    }
    let vertices = [triangle.a, triangle.b, triangle.c];
    for i in 0..3 {
        let a = vertices[i];
        let b = vertices[(i + 1) % 3];
        let edge = b - a;
        let length = edge.length();
        if length > 1e-8 {
            let axis = edge / length;
            let m = center - a;
            let perpendicular = m - axis * m.dot(axis);
            let motion = delta - axis * delta.dot(axis);
            for fraction in roots(
                motion.length_squared(),
                2. * perpendicular.dot(motion),
                perpendicular.length_squared() - radius * radius,
            ) {
                let along = (m + delta * fraction).dot(axis);
                if (0. ..=length).contains(&along) {
                    candidates.push((fraction, None));
                }
            }
        }
        let m = center - a;
        candidates.extend(
            roots(
                delta.length_squared(),
                2. * m.dot(delta),
                m.length_squared() - radius * radius,
            )
            .into_iter()
            .map(|fraction| (fraction, None)),
        );
    }
    candidates
        .into_iter()
        .filter_map(|(fraction, face_normal)| {
            let at = center + delta * fraction;
            let point = crate::closest_point(triangle, at);
            let offset = at - point;
            let distance = offset.length();
            if distance > radius + SKIN {
                return None;
            }
            let normal = face_normal.unwrap_or_else(|| {
                if distance > 1e-8 {
                    offset / distance
                } else {
                    face
                }
            });
            (delta.dot(normal) < 0.).then_some(Hit {
                fraction,
                normal,
                depth: (radius - distance).max(0.),
                rotated: false,
            })
        })
        .min_by(|a, b| a.fraction.total_cmp(&b.fraction))
}

fn primitive_hit(
    center: Vec3,
    rotation: Quat,
    destination: Vec3,
    destination_q: Quat,
    primitive: Primitive,
    triangle: Triangle,
) -> Option<Hit> {
    let (offset, radius) = match primitive {
        Primitive::Box { center, half, .. } => (center, half.length()),
        Primitive::Sphere { center, radius } => (center, radius),
    };
    // The narrow phase interpolates the child center between these endpoints.
    // Reject remote faces before SAT or the angular bisection tests.
    let start = center + rotation * offset;
    let end = destination + destination_q * offset;
    let extent = Vec3::splat(radius + SKIN);
    let low = triangle.a.min(triangle.b).min(triangle.c);
    let high = triangle.a.max(triangle.b).max(triangle.c);
    if low.cmpgt(start.max(end) + extent).any() || high.cmplt(start.min(end) - extent).any() {
        return None;
    }
    let mut hit = match primitive {
        Primitive::Box {
            center: _,
            rotation: local_q,
            half,
        } => motion_hit(
            start,
            rotation * local_q,
            end,
            destination_q * local_q,
            half,
            triangle,
        ),
        Primitive::Sphere { radius, .. } => sphere_sweep(start, radius, end - start, triangle),
    }?;
    // Child offsets rotate around the body origin. Interpolate body orientation
    // at the shared TOI, rather than treating each child as a separate body.
    hit.rotated |= rotation.dot(destination_q).abs() < 0.9999999;
    Some(hit)
}

fn primitive_manifold(
    center: Vec3,
    rotation: Quat,
    primitive: Primitive,
    triangle: Triangle,
) -> Vec<Vec3> {
    match primitive {
        Primitive::Box {
            center: local,
            rotation: local_q,
            half,
        } => manifold(
            center + rotation * local,
            rotation * local_q,
            half,
            triangle,
        ),
        Primitive::Sphere { center: local, .. } => {
            vec![crate::closest_point(triangle, center + rotation * local)]
        }
    }
}

fn com(body: &NativeRigidBody) -> Vec3 {
    Vec3::from_array(body.position)
        + Vec3::from_array(native_transform(body.local_com_offset, &body.orientation))
}
fn point_velocity(body: &NativeRigidBody, lever: Vec3) -> Vec3 {
    Vec3::from_array(body.velocity) + Vec3::from_array(body.angular_velocity).cross(lever)
}
fn inverse_inertia(body: &NativeRigidBody, vector: Vec3) -> Vec3 {
    Vec3::from_array(native_transform(
        vector.to_array(),
        &body.world_inverse_inertia,
    ))
}
fn effective_mass(body: &NativeRigidBody, lever: Vec3, direction: Vec3) -> f32 {
    body.inverse_mass + direction.dot(inverse_inertia(body, lever.cross(direction)).cross(lever))
}
fn apply_impulses(body: &mut NativeRigidBody, impulses: &[(Vec3, Vec3)]) {
    // Accumulate one simultaneous manifold update, using wider sums so reversing
    // source/primitive iteration does not choose the leading collision corner.
    let mut linear = [0f64; 3];
    let mut angular = [0f64; 3];
    for (lever, impulse) in impulses {
        let torque = lever.cross(*impulse);
        for axis in 0..3 {
            linear[axis] += f64::from(impulse[axis]);
            angular[axis] += f64::from(torque[axis]);
        }
    }
    body.velocity = (Vec3::from_array(body.velocity)
        + Vec3::from_array(linear.map(|v| v as f32)) * body.inverse_mass)
        .to_array();
    body.angular_velocity = (Vec3::from_array(body.angular_velocity)
        + inverse_inertia(body, Vec3::from_array(angular.map(|v| v as f32))))
    .to_array();
}

fn solve_velocities(body: &mut NativeRigidBody, contacts: &mut [Contact]) {
    let center_of_mass = com(body);
    for contact in contacts.iter_mut() {
        contact.center_of_mass = center_of_mass;
        contact.relative_velocity = point_velocity(body, contact.point - center_of_mass);
    }
    // Diagonally preconditioned projected Jacobi: the contact-count relaxation
    // bounds the normalized coupling matrix's spectral radius. Normal and
    // friction updates each see the same body state for every contact. This
    // removes finite-iteration left/right bias without imposing a yaw target.
    let relaxation = 1. / contacts.len().max(1) as f32;
    let mut impulses = Vec::with_capacity(contacts.len());
    for iteration in 0..ITERATIONS {
        let mut change: f32 = 0.;
        impulses.clear();
        for contact in contacts.iter_mut() {
            contact.solver_iterations += 1;
            let lever = contact.point - center_of_mass;
            let k = effective_mass(body, lever, contact.normal);
            if k <= 1e-12 {
                continue;
            }
            let speed = point_velocity(body, lever).dot(contact.normal);
            let accumulated = (contact.normal_impulse
                - relaxation * (speed - contact.normal_velocity_target) / k)
                .max(0.);
            let delta = contact.normal * (accumulated - contact.normal_impulse);
            contact.linear_impulse += delta;
            contact.angular_impulse += lever.cross(delta);
            change = change.max(
                delta.length() * body.inverse_mass
                    + inverse_inertia(body, lever.cross(delta)).length() * lever.length(),
            );
            impulses.push((lever, delta));
            contact.normal_impulse = accumulated;
        }
        apply_impulses(body, &impulses);
        impulses.clear();
        for contact in contacts.iter_mut() {
            let lever = contact.point - center_of_mass;
            let velocity = point_velocity(body, lever);
            let tangent = velocity - contact.normal * velocity.dot(contact.normal);
            // Speculative normal constraints prevent crossing this tick; they
            // must not create friction outside the quarter-skin contact tolerance.
            let mut unconstrained = contact.tangent_impulse;
            if contact.separation <= SKIN * 0.25 {
                if tangent.length_squared() > 1e-12 {
                    let kt = effective_mass(body, lever, tangent.normalize());
                    if kt > 1e-12 {
                        unconstrained -= relaxation * tangent / kt;
                    }
                }
                let limit = FRICTION * contact.normal_impulse;
                let accumulated = if unconstrained.length_squared() > limit * limit {
                    unconstrained.normalize_or_zero() * limit
                } else {
                    unconstrained
                };
                let delta = accumulated - contact.tangent_impulse;
                contact.linear_impulse += delta;
                contact.angular_impulse += lever.cross(delta);
                change = change.max(
                    delta.length() * body.inverse_mass
                        + inverse_inertia(body, lever.cross(delta)).length() * lever.length(),
                );
                impulses.push((lever, delta));
                contact.tangent_impulse = accumulated;
            }
        }
        apply_impulses(body, &impulses);
        if iteration >= 7 && change < 1e-6 {
            break;
        }
    }
}

fn solve(body: &mut NativeRigidBody, contacts: &mut [Contact], padding: f32) {
    solve_velocities(body, contacts);
    // Split position correction: geometric displacement introduces no velocity
    // or kinetic energy. Iterate constraints rather than summing duplicate faces.
    let mut correction = Vec3::ZERO;
    for _ in 0..4 {
        for contact in contacts.iter_mut() {
            if contact.separation > 0. {
                continue;
            }
            // Leave a positive representable separation. Correcting only to
            // penetration == SKIN can round back to the same kilometre-scale
            // f32 pose and repeatedly report a zero-time hit while separating.
            let deficit = (contact.penetration + padding - correction.dot(contact.normal)).max(0.);
            correction += contact.normal * deficit;
            contact.position_correction += contact.normal * deficit;
        }
    }
    body.position = (Vec3::from_array(body.position) + correction).to_array();
}

fn ballistic_pose(body: &NativeRigidBody, dt: f32) -> (Vec3, Quat) {
    let q = Quat::from_array(body.quaternion);
    let next_q =
        (Quat::from_scaled_axis(Vec3::from_array(body.angular_velocity) * dt) * q).normalize();
    let next_com = com(body) + Vec3::from_array(body.velocity) * dt;
    (
        next_com - next_q * Vec3::from_array(body.local_com_offset),
        next_q,
    )
}

fn record_contacts(output: &mut Vec<Contact>, contacts: Vec<Contact>) {
    for contact in contacts {
        if let Some(prior) = output.iter_mut().find(|prior| {
            prior.owner == contact.owner
                && prior.normal.dot(contact.normal) > 0.9999
                && prior.point.distance_squared(contact.point) < SKIN * SKIN * 4.
        }) {
            prior.normal_impulse += contact.normal_impulse;
            prior.tangent_impulse += contact.tangent_impulse;
            prior.linear_impulse += contact.linear_impulse;
            prior.separation = prior.separation.min(contact.separation);
            prior.angular_impulse += contact.angular_impulse;
            prior.position_correction += contact.position_correction;
            prior.solver_iterations += contact.solver_iterations;
            prior.penetration = prior.penetration.max(contact.penetration);
        } else {
            output.push(contact);
        }
    }
}

/// A resting or squeezed manifold must consume time even when repeated zero-TOI
/// events exhaust the continuous solver's event budget. Advance in increments
/// smaller than a quarter of the thinnest child extent and project *all* active
/// contact constraints after each increment. This retains tangential motion and
/// integrates gravity/rotation coherently, without a velocity clamp or frozen
/// pose with accumulating velocity. It is a provisional discrete fallback.
fn new_penetration(
    depth: f32,
    initial: Option<(Vec3, Quat)>,
    primitive: Primitive,
    triangle: Triangle,
) -> f32 {
    if depth <= SKIN {
        return depth;
    }
    let existing = initial.and_then(|(p, q)| primitive_hit(p, q, p, q, primitive, triangle));
    (depth - existing.map_or(0., |h| h.depth)).max(0.)
}
fn advance_contact_manifold(
    body: &mut NativeRigidBody,
    primitives: &[Primitive],
    strip_proxy: Option<Primitive>,
    triangles: &[CollisionTriangle],
    dt: f32,
    output: &mut Vec<Contact>,
    initial: Option<(Vec3, Quat)>,
) {
    let all = primitives.iter().copied().chain(strip_proxy);
    let mut minimum = f32::INFINITY;
    let mut radius: f32 = 0.;
    for p in all {
        minimum = minimum.min(match p {
            Primitive::Box { half, .. } => half.min_element(),
            Primitive::Sphere { radius, .. } => radius,
        });
        radius = radius.max(p.bounding_radius());
    }
    let speed = Vec3::from_array(body.velocity).length()
        + Vec3::from_array(body.angular_velocity).length()
            * (radius + Vec3::from_array(body.local_com_offset).length());
    let steps = (speed * dt / (minimum * 0.25).max(0.001))
        .ceil()
        .clamp(1., 512.) as usize;
    let step_dt = dt / steps as f32;
    for _ in 0..steps {
        let (position, rotation) = ballistic_pose(body, step_dt);
        body.position = position.to_array();
        body.quaternion = rotation.to_array();
        body.refresh_orientation();
        let mut contacts = Vec::<Contact>::new();
        for source in triangles {
            let selected = if source.triangle_id & 0x80000000 == 0 {
                strip_proxy
                    .as_ref()
                    .map(std::slice::from_ref)
                    .unwrap_or(primitives)
            } else {
                primitives
            };
            for primitive in selected {
                let Some(hit) = primitive_hit(
                    position,
                    rotation,
                    position,
                    rotation,
                    *primitive,
                    source.triangle,
                ) else {
                    continue;
                };
                let mut points =
                    primitive_manifold(position, rotation, *primitive, source.triangle);
                if points.is_empty() {
                    points.push(crate::closest_point(source.triangle, position));
                }
                for point in points {
                    if contacts.iter().any(|c| {
                        c.normal.dot(hit.normal) > 0.9999 && c.point.distance_squared(point) < 1e-6
                    }) {
                        continue;
                    }
                    contacts.push(Contact {
                        owner: source.owner,
                        point,
                        normal: hit.normal,
                        penetration: new_penetration(
                            hit.depth,
                            initial,
                            *primitive,
                            source.triangle,
                        ),
                        relative_velocity: Vec3::ZERO,
                        normal_impulse: 0.,
                        tangent_impulse: Vec3::ZERO,
                        linear_impulse: Vec3::ZERO,
                        separation: 0.,
                        normal_velocity_target: 0.,
                        center_of_mass: Vec3::ZERO,
                        angular_impulse: Vec3::ZERO,
                        position_correction: Vec3::ZERO,
                        solver_iterations: 0,
                        sector: source.sector,
                        resource: source.resource,
                        triangle_id: source.triangle_id,
                        material: source.material,
                    });
                }
            }
        }
        if !contacts.is_empty() {
            solve(body, &mut contacts, if initial.is_some() { 0. } else { SKIN });
            record_contacts(output, contacts);
        }
    }
}

/// Resolve a completed native integration step against nearby static triangles.
///
/// The caller must supply all geometry intersecting the swept chassis bounds.
/// Up to eight impacts per angular slice are processed; on event exhaustion a
/// bounded contact-projected advance consumes the remaining time. This is a
/// documented host time-of-impact budget, not native
/// collision parity. Initial deep penetration cannot identify the intended side.
pub fn resolve(
    body: &mut NativeRigidBody,
    previous: &NativeRigidBody,
    half_extents: Vec3,
    triangles: &[CollisionTriangle],
    dt: f32,
) -> Vec<Contact> {
    resolve_compound(
        body,
        previous,
        &[Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: half_extents,
        }],
        triangles,
        dt,
    )
}

/// One shared rigid body and manifold across all supplied child volumes.
pub fn resolve_compound(
    body: &mut NativeRigidBody,
    previous: &NativeRigidBody,
    primitives: &[Primitive],
    triangles: &[CollisionTriangle],
    dt: f32,
) -> Vec<Contact> {
    resolve_impl(
        body, previous, primitives, None, triangles, dt, false, false,
    )
}

/// A route-driven compound may already straddle a wall when physics takes
/// ownership. Constrain inward motion and correct penetration added by this
/// tick, without translating the rig by the pre-existing overlap.
pub fn resolve_traffic_obstacles(
    body: &mut NativeRigidBody,
    previous: &NativeRigidBody,
    primitives: &[Primitive],
    triangles: &[CollisionTriangle],
    dt: f32,
) -> Vec<Contact> {
    resolve_impl(body, previous, primitives, None, triangles, dt, false, true)
}
/// Swept obstacle pass. Wall triangles carry bit31 in triangle_id and use
/// the decoded compound. Explicitly authored strip colliders and dynamic prop
/// bodies still use the box adapter. BMW terrain probes run separately.
pub fn resolve_world(
    body: &mut NativeRigidBody,
    previous: &NativeRigidBody,
    primitives: &[Primitive],
    strip_half_extents: Vec3,
    triangles: &[CollisionTriangle],
    dt: f32,
) -> Vec<Contact> {
    resolve_impl(
        body,
        previous,
        primitives,
        Some(Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: strip_half_extents,
        }),
        triangles,
        dt,
        false,
        false,
    )
}

/// Original planar prop contact primitives carry their exact extents on both
/// terrain and obstacle faces. Rigid-body inertia bounds are independent.
pub(crate) fn resolve_planar_prop(
    body: &mut NativeRigidBody,
    previous: &NativeRigidBody,
    primitives: &[Primitive],
    triangles: &[CollisionTriangle],
    dt: f32,
) -> Vec<Contact> {
    resolve_impl(body, previous, primitives, None, triangles, dt, true, false)
}

/// BMW terrain pass modeled on 6ba510. Project each decoded chassis probe
/// into the original strip's XZ footprint and resolve the selected plane.
/// Terrain boundaries do not contribute lateral box/triangle separating axes.
pub fn resolve_ground(
    body: &mut NativeRigidBody,
    half_extents: Vec3,
    probes: &[Vec3],
    terrain: &[CollisionTriangle],
    dt: f32,
) -> Vec<Contact> {
    resolve_ground_inner(body, half_extents, probes, terrain, dt, None)
}

pub fn resolve_ground_from_previous(
    body: &mut NativeRigidBody,
    previous: &NativeRigidBody,
    previous_rotation: Quat,
    probes: &[Vec3],
    terrain: &[CollisionTriangle],
    dt: f32,
) -> Vec<Contact> {
    resolve_ground_inner(
        body,
        Vec3::ZERO,
        probes,
        terrain,
        dt,
        Some((Vec3::from(previous.position), previous_rotation)),
    )
}

fn resolve_ground_inner(
    body: &mut NativeRigidBody,
    half_extents: Vec3,
    probes: &[Vec3],
    terrain: &[CollisionTriangle],
    dt: f32,
    previous: Option<(Vec3, Quat)>,
) -> Vec<Contact> {
    if terrain.is_empty() {
        return Vec::new();
    }
    let position = Vec3::from_array(body.position);
    let rotation = Quat::from_array(body.quaternion);
    let velocity = Vec3::from_array(body.velocity);
    let center_of_mass = com(body);
    let vertical_extent = (rotation.conjugate() * Vec3::Y * half_extents).length();
    let horizontal_reach = velocity.x.hypot(velocity.z) * dt;
    let mut contacts = Vec::new();
    for local in probes {
        let point = position + rotation * *local;
        let downward_reach = (-point_velocity(body, point - center_of_mass).y * dt).max(0.);
        let search_height = (vertical_extent + horizontal_reach + downward_reach)
            .min(position.y + vertical_extent - point.y)
            .max(0.25); // speed.exe VA 8910f0
        let Some((height, source)) = terrain
            .iter()
            .filter_map(|source| source.triangle.height(point).map(|y| (y, source)))
            .filter(|(y, face)| {
                previous.map_or(*y < point.y + search_height + 1., |(p, q)| {
                    let before = p + q * *local;
                    let n = face.triangle.normal();
                    (before.max(Vec3::new(before.x, p.y, before.z)) - face.triangle.a).dot(n)
                        * n.y.signum()
                        >= -0.02
                })
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
        else {
            continue;
        };
        let normal = source.triangle.normal();
        let normal = if normal.y < 0. { -normal } else { normal };
        let mut penetration = (height - point.y) * normal.y;
        if let Some((p, q)) = previous {
            // An authored route may start with a child inside a bank or curb.
            // Enforce non-increasing depth, including its support impulse.
            let prior_depth = (source.triangle.a - (p + q * *local)).dot(normal);
            penetration -= (prior_depth - SKIN).max(0.);
        }
        if penetration <= 1e-6 || contacts.iter().any(|c: &Contact| c.point == point) {
            continue;
        }
        contacts.push(Contact {
            owner: source.owner,
            point,
            normal,
            penetration,
            relative_velocity: Vec3::ZERO,
            normal_impulse: 0.,
            tangent_impulse: Vec3::ZERO,
            linear_impulse: Vec3::ZERO,
            separation: 0.,
            normal_velocity_target: 0.,
            center_of_mass: Vec3::ZERO,
            angular_impulse: Vec3::ZERO,
            position_correction: Vec3::ZERO,
            solver_iterations: 0,
            sector: source.sector,
            resource: source.resource,
            triangle_id: source.triangle_id,
            material: source.material,
        });
    }
    if !contacts.is_empty() {
        solve_velocities(body, &mut contacts);
        // 6ba510 translates once, using the deepest probe rather than
        // accumulating positional corrections from neighboring planes.
        let deepest = contacts
            .iter_mut()
            .max_by(|a, b| a.penetration.total_cmp(&b.penetration))
            .unwrap();
        deepest.position_correction = deepest.normal * deepest.penetration;
        body.position = (position + deepest.position_correction).to_array();
    }
    contacts
}

fn resolve_impl(
    body: &mut NativeRigidBody,
    previous: &NativeRigidBody,
    primitives: &[Primitive],
    strip_proxy: Option<Primitive>,
    triangles: &[CollisionTriangle],
    dt: f32,
    allow_planar: bool,
    incremental_depth: bool,
) -> Vec<Contact> {
    if triangles.is_empty()
        || dt <= 0.
        || !dt.is_finite()
        || primitives.is_empty()
        || primitives
            .iter()
            .any(|p| !p.valid_with_planar(allow_planar))
        || strip_proxy.is_some_and(|p| !p.valid())
    {
        return Vec::new();
    }
    let initial = incremental_depth.then(|| {
        (
            Vec3::from(previous.position),
            Quat::from_array(previous.quaternion),
        )
    });
    let target = body.clone();
    let start_q = Quat::from_array(previous.quaternion);
    let end_q = Quat::from_array(target.quaternion);
    let angle = start_q.angle_between(end_q).abs();
    let slices = (angle / 0.025).ceil().clamp(1., 128.) as usize;
    let slice_dt = dt / slices as f32;
    let mut working = target.clone();
    working.position = previous.position;
    working.quaternion = previous.quaternion;
    working.refresh_orientation();
    let mut output = Vec::<Contact>::new();
    let mut touched = false;
    for slice in 0..slices {
        let mut remaining = slice_dt;
        let mut impacts = 0;
        for _advance in 0..128 {
            if impacts == 8 || remaining <= 1e-8 {
                break;
            }
            let center = Vec3::from_array(working.position);
            let rotation = Quat::from_array(working.quaternion);
            // An off-center impact can create angular velocity absent from the
            // incoming native step. Bound its new angular increments too.
            let horizon = if touched {
                remaining.min(
                    0.025
                        / Vec3::from_array(working.angular_velocity)
                            .length()
                            .max(1e-8),
                )
            } else {
                remaining
            };
            let (destination, destination_q) = if touched {
                ballistic_pose(&working, horizon)
            } else {
                let fraction = (slice + 1) as f32 / slices as f32;
                (
                    Vec3::from_array(previous.position)
                        .lerp(Vec3::from_array(target.position), fraction),
                    start_q.slerp(end_q, fraction),
                )
            };
            let delta = destination - center;
            let hits: Vec<_> = triangles
                .iter()
                .flat_map(|source| {
                    let selected = if source.triangle_id & 0x80000000 == 0 {
                        strip_proxy
                            .as_ref()
                            .map(std::slice::from_ref)
                            .unwrap_or(primitives)
                    } else {
                        primitives
                    };
                    selected.iter().filter_map(move |primitive| {
                        primitive_hit(
                            center,
                            rotation,
                            destination,
                            destination_q,
                            *primitive,
                            source.triangle,
                        )
                        .map(|hit| (source, *primitive, hit))
                    })
                })
                .collect();
            let Some(earliest) = hits
                .iter()
                .map(|(_, _, h)| h.fraction)
                .min_by(f32::total_cmp)
            else {
                working.position = destination.to_array();
                working.quaternion = destination_q.to_array();
                working.refresh_orientation();
                remaining -= horizon;
                continue;
            };
            touched = true;
            impacts += 1;
            working.position = (center + delta * earliest).to_array();
            // Use the swept kernel orientation at impact. The remaining angular
            // increment is integrated from the solved angular velocity.
            let impact_rotation = if hits
                .iter()
                .any(|(_, _, h)| h.rotated && (h.fraction - earliest).abs() <= 1e-5)
            {
                rotation.slerp(destination_q, earliest)
            } else {
                rotation
            };
            working.quaternion = impact_rotation.to_array();
            working.refresh_orientation();
            let impact_center = Vec3::from_array(working.position);
            let mut contacts = Vec::<Contact>::new();
            // Keep every finite-triangle hit already proved by CCD within the
            // remaining interval. Contacts separated by millimetres in the
            // decoded bumper must constrain the same rigid body together, not
            // receive irreversible isolated corner impulses one after another.
            // Positive gaps remain positive: the constraint permits closure at
            // -gap/time and applies no friction outside the contact tolerance.
            for (source, primitive, hit) in &hits {
                let future_center = center + delta * hit.fraction;
                let future_rotation = if hit.rotated {
                    rotation.slerp(destination_q, hit.fraction)
                } else {
                    rotation
                };
                let mut points =
                    primitive_manifold(future_center, future_rotation, *primitive, source.triangle);
                if points.is_empty() {
                    points.push(crate::closest_point(source.triangle, future_center));
                }
                for future_point in points {
                    let point = impact_center
                        + impact_rotation
                            * (future_rotation.conjugate() * (future_point - future_center));
                    let separation = if (hit.fraction - earliest).abs() <= 1e-5 {
                        0.
                    } else {
                        (point - future_point).dot(hit.normal).max(0.)
                    };
                    let normal_velocity_target =
                        -separation / (horizon * (1. - earliest)).max(1e-8);
                    if contacts.iter().any(|c| {
                        c.normal.dot(hit.normal) > 0.9999 && c.point.distance_squared(point) < 1e-6
                    }) {
                        continue;
                    }
                    contacts.push(Contact {
                        owner: source.owner,
                        point,
                        normal: hit.normal,
                        penetration: if separation > 0. {
                            0.
                        } else {
                            new_penetration(hit.depth, initial, *primitive, source.triangle)
                        },
                        relative_velocity: Vec3::ZERO,
                        normal_impulse: 0.,
                        tangent_impulse: Vec3::ZERO,
                        linear_impulse: Vec3::ZERO,
                        separation,
                        normal_velocity_target,
                        center_of_mass: Vec3::ZERO,
                        angular_impulse: Vec3::ZERO,
                        position_correction: Vec3::ZERO,
                        solver_iterations: 0,
                        sector: source.sector,
                        resource: source.resource,
                        triangle_id: source.triangle_id,
                        material: source.material,
                    });
                }
            }
            solve(&mut working, &mut contacts, if initial.is_some() { 0. } else { SKIN });
            record_contacts(&mut output, contacts);
            remaining -= horizon * earliest;
            if remaining <= 1e-8 {
                break;
            }
        }
        if remaining > 1e-8 {
            advance_contact_manifold(
                &mut working,
                primitives,
                strip_proxy,
                triangles,
                remaining,
                &mut output,
                initial,
            );
        }
    }
    if touched {
        *body = working;
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_rigidbody::NativeForceAccumulator;
    fn body(position: Vec3, velocity: Vec3) -> NativeRigidBody {
        let mut b = NativeRigidBody {
            position: position.to_array(),
            velocity: velocity.to_array(),
            angular_velocity: [0.; 3],
            quaternion: [0., 0., 0., 1.],
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: [1000.; 3],
            local_com_offset: [0.; 3],
            inverse_mass: 0.001,
            forces: NativeForceAccumulator::default(),
            awake: true,
        };
        b.refresh_orientation();
        b
    }
    fn source(t: Triangle) -> CollisionTriangle {
        CollisionTriangle {
            owner: None,
            triangle: t,
            sector: 1,
            resource: 2,
            triangle_id: 3,
            material: 4,
        }
    }
    fn wall() -> Vec<CollisionTriangle> {
        vec![
            source(Triangle::new(
                Vec3::new(0., -20., -20.),
                Vec3::new(0., 20., -20.),
                Vec3::new(0., 20., 20.),
            )),
            source(Triangle::new(
                Vec3::new(0., -20., -20.),
                Vec3::new(0., 20., 20.),
                Vec3::new(0., -20., 20.),
            )),
        ]
    }
    fn tick(b: &mut NativeRigidBody, geometry: &[CollisionTriangle], dt: f32) -> Vec<Contact> {
        let previous = b.clone();
        b.integrate(dt);
        resolve(b, &previous, Vec3::ONE, geometry, dt)
    }
    #[test]
    fn no_contact_preserves_native_bits() {
        let mut b = body(Vec3::new(-10., 0., 0.), Vec3::new(1., 2., 3.));
        let p = b.clone();
        b.integrate(1. / 120.);
        let expected = format!("{b:?}");
        assert!(resolve(&mut b, &p, Vec3::ONE, &wall(), 1. / 120.).is_empty());
        assert_eq!(format!("{b:?}"), expected);
    }
    #[test]
    fn continuous_sweep_stops_thin_wall_at_low_and_high_speed() {
        for speed in [2., 100., 280.] {
            let mut b = body(Vec3::new(-1.01, 0., 0.), Vec3::new(speed, 0., 0.));
            let contacts = tick(&mut b, &wall(), 1. / 120.);
            assert!(!contacts.is_empty(), "{speed}");
            assert!(b.position[0] <= -0.999, "{speed}: {:?}", b.position);
            assert!(b.velocity[0].abs() < 0.2, "{speed}: {:?}", b.velocity);
            assert!(contacts
                .iter()
                .all(|c| c.normal_impulse >= 0. && c.sector == 1));
        }
    }
    #[test]
    fn finite_triangle_does_not_block_unrelated_elevation() {
        let mut b = body(Vec3::new(-2., 30., 0.), Vec3::new(280., 0., 0.));
        assert!(tick(&mut b, &wall(), 1. / 120.).is_empty());
        assert!(b.position[0] > 0.);
    }
    #[test]
    fn sliding_and_persistent_acceleration_are_stable() {
        let mut b = body(Vec3::new(-1.01, 0., 0.), Vec3::new(5., 0., 15.));
        // Long enough for the full sliding interval; the old 20m fixture let a
        // correctly moving body reach the finite edge and turn around its end.
        let geometry: Vec<_> = wall()
            .into_iter()
            .map(|mut s| {
                s.triangle.a.z *= 10.;
                s.triangle.b.z *= 10.;
                s.triangle.c.z *= 10.;
                s
            })
            .collect();
        let mut count = 0;
        for _ in 0..300 {
            b.forces.force = [10000., 0., 0.];
            count += tick(&mut b, &geometry, 1. / 120.).len();
            assert!(b
                .position
                .iter()
                .chain(b.velocity.iter())
                .all(|v| v.is_finite()));
            assert!(b.position[0] < -0.98, "{:?}", b.position);
        }
        assert!(count > 0);
        assert!(b.position[2] > 1.);
    }
    #[test]
    fn off_center_contact_produces_angular_response() {
        let t = source(Triangle::new(
            Vec3::new(0., -0.3, 0.7),
            Vec3::new(0., 0.3, 0.7),
            Vec3::new(0., 0., 1.2),
        ));
        let mut b = body(Vec3::new(-1.01, 0., 0.), Vec3::new(10., 0., 0.));
        let contacts = tick(&mut b, &[t], 1. / 120.);
        assert!(!contacts.is_empty());
        assert!(b.angular_velocity[1].abs() > 0.1);
    }
    #[test]
    fn rear_side_and_oriented_box_impacts_are_symmetric() {
        for sign in [-1., 1.] {
            let mut b = body(
                Vec3::new(sign * 1.01, 0., 0.),
                Vec3::new(-sign * 20., 0., 0.),
            );
            b.quaternion = Quat::from_rotation_x(0.4).to_array();
            b.refresh_orientation();
            assert!(!tick(&mut b, &wall(), 1. / 120.).is_empty());
            assert!(sign * b.position[0] > 0.99);
            assert!(b.velocity[0].abs() < 0.1);
        }
    }

    #[test]
    fn rotation_from_stationary_translation_cannot_enter_wall_unnoticed() {
        let mut b = body(Vec3::new(-1.01, 0., 0.), Vec3::ZERO);
        b.angular_velocity = [0., 8., 0.];
        let contacts = tick(&mut b, &wall(), 1. / 120.);
        assert!(!contacts.is_empty());
        let q = Quat::from_array(b.quaternion);
        let extent = (q * Vec3::X).x.abs() + (q * Vec3::Y).x.abs() + (q * Vec3::Z).x.abs();
        assert!(b.position[0] + extent < 0.005, "{:?} {extent}", b.position);
        assert!(b.angular_velocity[1].abs() < 8.);
    }

    #[test]
    fn simultaneous_corner_constraints_and_repeated_impacts_stay_finite() {
        let mut geometry = wall();
        geometry.extend(wall().into_iter().map(|mut t| {
            let swap = |p: Vec3| Vec3::new(p.z, p.y, p.x);
            t.triangle = Triangle::new(swap(t.triangle.a), swap(t.triangle.b), swap(t.triangle.c));
            t.resource = 5;
            t
        }));
        let mut b = body(Vec3::new(-1.01, 0., -1.01), Vec3::new(40., 0., 40.));
        let first = tick(&mut b, &geometry, 1. / 120.);
        assert!(first.iter().any(|c| c.normal.x < -0.9));
        assert!(first.iter().any(|c| c.normal.z < -0.9));
        for _ in 0..100 {
            b.forces.force = [10000., 0., 10000.];
            tick(&mut b, &geometry, 1. / 120.);
            assert!(b.position[0] < -0.98 && b.position[2] < -0.98);
            assert!(b
                .velocity
                .iter()
                .chain(b.angular_velocity.iter())
                .all(|v| v.is_finite() && v.abs() < 100.));
        }
    }

    #[test]
    fn airborne_ceiling_and_low_finite_faces_participate() {
        let ceiling: Vec<_> = wall()
            .into_iter()
            .map(|mut t| {
                let swap = |p: Vec3| Vec3::new(p.y, p.x, p.z);
                t.triangle =
                    Triangle::new(swap(t.triangle.a), swap(t.triangle.b), swap(t.triangle.c));
                t
            })
            .collect();
        let mut b = body(Vec3::new(0., -1.01, 0.), Vec3::new(0., 80., 0.));
        assert!(!tick(&mut b, &ceiling, 1. / 120.).is_empty());
        assert!(b.position[1] < -0.99 && b.velocity[1].abs() < 0.2);
        let curb = source(Triangle::new(
            Vec3::new(0., -1., -2.),
            Vec3::new(0., -0.8, 2.),
            Vec3::new(0., -1., 2.),
        ));
        let mut b = body(Vec3::new(-1.01, 0., 0.), Vec3::new(10., 0., 0.));
        assert!(!tick(&mut b, &[curb], 1. / 120.).is_empty());
    }

    #[test]
    fn sphere_ccd_resolves_finite_face_edge_and_vertex_normals() {
        let triangle = Triangle::new(Vec3::ZERO, Vec3::new(0., 4., 0.), Vec3::new(0., 0., 4.));
        for (start, expected) in [
            (Vec3::new(-2., 1., 1.), -Vec3::X),
            (Vec3::new(-2., -0.3, 1.), Vec3::new(-0.8, -0.6, 0.)),
            (
                Vec3::new(-2., -0.3, -0.3),
                Vec3::new(-0.07f32.sqrt() / 0.5, -0.6, -0.6),
            ),
        ] {
            let hit = sphere_sweep(start, 0.5, Vec3::X * 4., triangle).unwrap();
            assert!((0. ..1.).contains(&hit.fraction));
            assert!(
                hit.normal.dot(expected) > 0.9999,
                "{:?} {:?}",
                hit.normal,
                expected
            );
            let center = start + Vec3::X * 4. * hit.fraction;
            assert!((center.distance(crate::closest_point(triangle, center)) - 0.5).abs() < 1e-5);
        }
        assert!(sphere_sweep(Vec3::new(-2., -1., -1.), 0.5, Vec3::X * 4., triangle).is_none());
    }

    #[test]
    fn high_speed_sphere_and_rotating_offset_use_shared_body_response() {
        let shape = Primitive::Sphere {
            center: Vec3::ZERO,
            radius: 0.5,
        };
        let mut b = body(Vec3::new(-0.51, 0., 0.), Vec3::X * 280.);
        let previous = b.clone();
        b.integrate(1. / 120.);
        let contacts = resolve_compound(&mut b, &previous, &[shape], &wall(), 1. / 120.);
        assert!(!contacts.is_empty());
        assert!(b.position[0] <= -0.499);
        assert!(b.velocity[0].abs() < 0.01);
        let shape = Primitive::Sphere {
            center: Vec3::Z,
            radius: 0.5,
        };
        let mut b = body(Vec3::new(-0.55, 0., 0.), Vec3::ZERO);
        b.angular_velocity = [0., 8., 0.];
        let previous = b.clone();
        b.integrate(1. / 120.);
        assert!(!resolve_compound(&mut b, &previous, &[shape], &wall(), 1. / 120.).is_empty());
        let center = Vec3::from_array(b.position) + Quat::from_array(b.quaternion) * Vec3::Z;
        assert!(center.x < -0.495, "{center:?}");
        assert!(b.angular_velocity[1] < 8.);
    }

    #[test]
    fn compound_seam_contacts_share_one_inertia_and_manifold() {
        let shapes = [
            Primitive::Box {
                center: Vec3::Z * 0.5,
                rotation: Quat::IDENTITY,
                half: Vec3::splat(0.5),
            },
            Primitive::Box {
                center: -Vec3::Z * 0.5,
                rotation: Quat::IDENTITY,
                half: Vec3::splat(0.5),
            },
        ];
        let mut b = body(Vec3::new(-0.51, 0., 0.), Vec3::X * 40.);
        let previous = b.clone();
        b.integrate(1. / 120.);
        let contacts = resolve_compound(&mut b, &previous, &shapes, &wall(), 1. / 120.);
        assert!(contacts.iter().any(|c| c.point.z > 0.9));
        assert!(contacts.iter().any(|c| c.point.z < -0.9));
        assert!(b.position[0] < -0.499);
        assert!(Vec3::from_array(b.velocity).length() < 0.05);
        assert!(Vec3::from_array(b.angular_velocity).length() < 0.05);
    }

    #[test]
    fn wall_only_child_volume_does_not_replace_strip_support_contract() {
        let shape = Primitive::Sphere {
            center: Vec3::ZERO,
            radius: 1.,
        };
        let mut b = body(Vec3::new(-0.8, 0., 0.), Vec3::X * 2.);
        let previous = b.clone();
        b.integrate(1. / 120.);
        let expected = b.position;
        assert!(resolve_world(
            &mut b,
            &previous,
            &[shape],
            Vec3::splat(0.2),
            &wall(),
            1. / 120.
        )
        .is_empty());
        assert_eq!(b.position, expected);
        let mut walls = wall();
        for t in &mut walls {
            t.triangle_id |= 0x80000000;
        }
        assert!(!resolve_world(
            &mut b,
            &previous,
            &[shape],
            Vec3::splat(0.2),
            &walls,
            1. / 120.
        )
        .is_empty());
        assert!(b.position[0] <= -0.999);
    }

    #[test]
    fn ground_probes_cross_raised_edge_and_select_one_plane_at_a_seam() {
        let raised = source(Triangle::new(
            Vec3::new(0., 0.15, -2.),
            Vec3::new(0., 0.15, 2.),
            Vec3::new(2., 0.15, 0.),
        ));
        let duplicate = CollisionTriangle {
            sector: 2,
            ..raised
        };
        let terrain = [raised, duplicate];
        let half = Vec3::splat(0.5);
        let probe = Vec3::new(0., -0.3, 0.);
        let mut b = body(Vec3::new(-0.51, 0.5, 0.), Vec3::X * 200. / 3.6);
        let previous = b.clone();
        b.integrate(1. / 120.);
        let expected = b.clone();
        let mut old_box = b.clone();
        let old_contacts = resolve(&mut old_box, &previous, half, &terrain, 1. / 120.);
        assert!(old_contacts.iter().any(|contact| contact.normal.x < -0.99));
        assert!(resolve_ground(&mut b, half, &[probe], &terrain, 1. / 120.).is_empty());
        assert_eq!(b.position, expected.position);
        assert_eq!(b.velocity, expected.velocity);

        // Once the actual chassis point digs into the top, it gets a support
        // contact with the plane normal, even at a shared sector edge.
        b.position = [0., 0.4, 0.];
        b.velocity = [0., -1., 0.];
        let contacts = resolve_ground(&mut b, half, &[probe], &terrain, 1. / 120.);
        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].normal, Vec3::Y);
        assert!((contacts[0].penetration - 0.05).abs() < 1e-6);
        assert!(contacts[0].normal_impulse > 0.);
        assert!((b.position[1] - 0.45).abs() < 1e-6);
    }

    fn translated_floor(origin: Vec3) -> Vec<CollisionTriangle> {
        let a = origin + Vec3::new(-100., 0., -100.);
        let b = origin + Vec3::new(100., 0., -100.);
        let c = origin + Vec3::new(100., 0., 100.);
        let d = origin + Vec3::new(-100., 0., 100.);
        vec![
            source(Triangle::new(a, b, c)),
            source(Triangle::new(a, c, d)),
        ]
    }

    #[test]
    fn separating_skin_overlap_at_rockport_coordinates_consumes_time() {
        let origin = Vec3::new(353.7359, 166., -2509.679);
        let mut b = body(origin + Vec3::Y * 0.999, Vec3::Y * 5.);
        let before = b.position;
        tick(&mut b, &translated_floor(origin), 1. / 120.);
        assert!(
            b.position[1] > before[1] + 0.03,
            "separating body froze: {:?} -> {:?}",
            before,
            b.position
        );
        assert!((b.velocity[1] - 5.).abs() < 0.01);
    }

    #[test]
    fn world_coordinate_gravity_contacts_do_not_freeze_pose_with_growing_velocity() {
        let origin = Vec3::new(353.7359, 166., -2509.679);
        let floor = translated_floor(origin);
        let mut b = body(origin + Vec3::Y * 2., Vec3::new(1., -4., 0.));
        let mut contacts = 0;
        for i in 0..600 {
            b.forces.force = [0., -9810., 0.];
            contacts += tick(&mut b, &floor, 1. / 120.).len();
            if i > 100 {
                assert!(
                    b.velocity[1].abs() < 1.,
                    "tick {i}: {:?} {:?}",
                    b.position,
                    b.velocity
                );
                assert!((b.position[1] - origin.y - 1.).abs() < 0.1);
                assert!(Vec3::from_array(b.angular_velocity).length() < 1.);
            }
        }
        assert!(contacts > 0);
        // Moving away from a settled manifold must not retain a frozen pose.
        let prior = b.position[1];
        b.velocity = [0., 5., 0.];
        b.forces.force = [0.; 3];
        tick(&mut b, &floor, 1. / 120.);
        assert!(b.position[1] > prior + 0.03);
    }

    #[test]
    fn contact_budget_fallback_preserves_tangential_motion_and_solves_gravity() {
        let origin = Vec3::new(353.7359, 166., -2509.679);
        let floor = translated_floor(origin);
        let shape = Primitive::Box {
            center: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            half: Vec3::ONE,
        };
        let mut b = body(origin + Vec3::Y * 0.999, Vec3::new(4., -0.1, 0.));
        let before = Vec3::from_array(b.position);
        let mut contacts = vec![];
        advance_contact_manifold(
            &mut b,
            &[shape],
            None,
            &floor,
            1. / 120.,
            &mut contacts,
            None,
        );
        assert!(b.position[0] > before.x + 0.02);
        assert!(b.position[1] >= origin.y + 0.999);
        assert!(b.velocity[1] > -0.02);
    }

    #[test]
    fn sphere_and_box_slide_down_world_coordinate_wall_under_gravity() {
        let origin = Vec3::new(353.7359, 166., -2509.679);
        let geometry: Vec<_> = wall()
            .into_iter()
            .map(|mut t| {
                t.triangle.a += origin;
                t.triangle.b += origin;
                t.triangle.c += origin;
                t
            })
            .collect();
        for (shape, extent) in [
            (
                Primitive::Sphere {
                    center: Vec3::ZERO,
                    radius: 0.5,
                },
                0.5,
            ),
            (
                Primitive::Box {
                    center: Vec3::ZERO,
                    rotation: Quat::IDENTITY,
                    half: Vec3::ONE,
                },
                1.,
            ),
        ] {
            let mut b = body(origin + Vec3::new(-extent + 0.001, 10., 0.), Vec3::ZERO);
            let mut contacts = 0;
            for _ in 0..150 {
                b.forces.force = [4000., -9810., 0.];
                let previous = b.clone();
                b.integrate(1. / 120.);
                contacts +=
                    resolve_compound(&mut b, &previous, &[shape], &geometry, 1. / 120.).len();
                assert!(b.position[0] < origin.x - extent + 0.02);
            }
            assert!(contacts > 0);
            assert!(
                b.position[1] < origin.y + 8.,
                "wall pose froze despite gravity: {:?}",
                b.position
            );
            assert!(b.velocity[1] < -1.);
        }
    }
    #[test]
    fn symmetric_compound_manifold_is_order_invariant_across_speed_and_tick_phase() {
        let shapes = [
            Primitive::Sphere {
                center: Vec3::new(0., 0., -0.75),
                radius: 0.3,
            },
            Primitive::Sphere {
                center: Vec3::new(0., 0., 0.75),
                radius: 0.3,
            },
        ];
        for kmh in [30., 90., 180., 220.] {
            for dt in [1. / 120., 1. / 240.] {
                for phase in [0.1, 0.7] {
                    let mut outcomes = vec![];
                    for variant in 0..3 {
                        let mut geometry = wall();
                        if variant == 1 {
                            geometry.reverse();
                        }
                        if variant == 2 {
                            geometry.extend(wall());
                        }
                        let speed = kmh / 3.6;
                        // Exact symmetry predicts zero yaw. Budget one f32 ULP
                        // at the incoming speed per maximum solver iteration;
                        // divide by the 0.75 m lever for the angular budget.
                        // This tests numerical symmetry, not native-game fidelity.
                        let velocity_error = ITERATIONS as f32 * f32::EPSILON * speed;
                        let angular_error = velocity_error / 0.75;
                        let mut b = body(
                            Vec3::new(-0.3 - speed * dt * phase, 0., 0.),
                            Vec3::X * speed,
                        );
                        let mut peak = 0f32;
                        for _ in 0..4 {
                            let previous = b.clone();
                            b.integrate(dt);
                            resolve_compound(&mut b, &previous, &shapes, &geometry, dt);
                            peak = peak.max(b.angular_velocity[1].abs());
                        }
                        assert!(
                            peak < angular_error,
                            "speed {kmh} dt {dt} phase {phase}: {peak}"
                        );
                        assert!(b.velocity[0].abs() < velocity_error);
                        outcomes.push(b);
                    }
                    for other in &outcomes[1..] {
                        assert!(
                            (Vec3::from_array(other.velocity)
                                - Vec3::from_array(outcomes[0].velocity))
                            .length()
                                < ITERATIONS as f32 * f32::EPSILON * (kmh / 3.6)
                        );
                        assert!(
                            (Vec3::from_array(other.angular_velocity)
                                - Vec3::from_array(outcomes[0].angular_velocity))
                            .length()
                                < ITERATIONS as f32 * f32::EPSILON * (kmh / 3.6) / 0.75
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn future_finite_contact_has_no_gap_friction_and_near_miss_is_untouched() {
        let shapes = [
            Primitive::Sphere {
                center: Vec3::new(0., 0., -0.75),
                radius: 0.3,
            },
            Primitive::Sphere {
                center: Vec3::new(-0.002, 0., 0.75),
                radius: 0.3,
            },
        ];
        let mut b = body(Vec3::new(-0.31, 0., 0.), Vec3::new(50., 2., 0.));
        let previous = b.clone();
        b.integrate(1. / 120.);
        let contacts = resolve_compound(&mut b, &previous, &shapes, &wall(), 1. / 120.);
        assert!(contacts.iter().any(|c| c.separation > SKIN * 0.25));
        for c in contacts.iter().filter(|c| c.separation > SKIN * 0.25) {
            assert_eq!(c.tangent_impulse, Vec3::ZERO);
            assert_eq!(c.position_correction, Vec3::ZERO);
        }
        let short = [source(Triangle::new(Vec3::ZERO, Vec3::Y, Vec3::Z))];
        let mut b = body(Vec3::new(-0.31, 5., 5.), Vec3::X * 50.);
        let previous = b.clone();
        b.integrate(1. / 120.);
        let expected = b.clone();
        assert!(resolve_compound(&mut b, &previous, &shapes, &short, 1. / 120.).is_empty());
        assert_eq!(b.position, expected.position);
        assert_eq!(b.velocity, expected.velocity);
    }
}
