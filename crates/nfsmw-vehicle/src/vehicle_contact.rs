use super::{apply_vehicle, boxes, sphere_box, valid, BoxPose, CollisionResponse, Hit, Pose};
use crate::{native_rigidbody::NativeRigidBody, static_collision::Primitive};
use glam::Vec3;

pub struct Motion<'a> {
    pub previous: &'a NativeRigidBody,
    pub body: &'a mut NativeRigidBody,
    pub response: CollisionResponse,
    pub shapes: &'a [Primitive],
}

/// Sweep compound chassis bounds. Each primitive pair contributes its first
/// contact. The earliest compatible contacts share a representative point.
/// A positive result clips relative approach and updates both velocities.
pub fn collide(a: Motion<'_>, b: Motion<'_>, restitution: f32, friction: f32) -> f32 {
    collide_with_point(a, b, restitution, friction).map_or(0., |(impulse, _)| impulse)
}

/// Returns the normal impulse and representative world-space contact.
pub fn collide_with_point(
    a: Motion<'_>, b: Motion<'_>, restitution: f32, friction: f32,
) -> Option<(f32, Vec3)> {
    if !restitution.is_finite()
        || !(0. ..=1.).contains(&restitution)
        || !friction.is_finite()
        || friction < 0.
        || !a.response.valid_for_inertia(a.body.local_inertia)
        || !b.response.valid_for_inertia(b.body.local_inertia)
        || ![&*a.body, a.previous, &*b.body, b.previous]
            .into_iter()
            .all(valid)
        || a.shapes.is_empty()
        || b.shapes.is_empty()
        || !a.shapes.iter().chain(b.shapes).all(|p| p.valid())
    {
        return None;
    }
    let a0 = Pose::of(a.previous);
    let a1 = Pose::of(a.body);
    let b0 = Pose::of(b.previous);
    let b1 = Pose::of(b.body);

    let radius = |shapes: &[Primitive]| {
        shapes
            .iter()
            .map(|p| p.bounding_radius())
            .fold(0., f32::max)
    };
    let reach = Vec3::splat(radius(a.shapes) + radius(b.shapes));
    if a0.p.min(a1.p).cmpgt(b0.p.max(b1.p) + reach).any()
        || b0.p.min(b1.p).cmpgt(a0.p.max(a1.p) + reach).any()
    {
        return None;
    }

    let mut earliest = None;
    let mut normal_speed = 0.;
    let mut levers = [Vec3::ZERO; 2];
    let mut count = 0.;
    // Translation is continuous within each orientation interval. Subdivide
    // angular sweeps to bound the error from holding each orientation fixed.
    let angle =
        a0.q.angle_between(a1.q)
            .abs()
            .max(b0.q.angle_between(b1.q).abs());
    let slices = (angle / 0.05).ceil().clamp(1., 32.) as usize;
    for i in 0..slices {
        let start = i as f32 / slices as f32;
        let width = 1. / slices as f32;
        let ap = a0.lerp(a1, start);
        let bp = b0.lerp(b1, start);
        let an = a0.lerp(a1, start + width);
        let bn = b0.lerp(b1, start + width);
        for &sa in a.shapes {
            for &sb in b.shapes {
                let Some(mut hit) = primitive_hit(ap, an, sa, bp, bn, sb) else {
                    continue;
                };
                hit.t = start + width * hit.t;
                let ra = hit.point - a0.lerp(a1, hit.t).com(a.body);
                let rb = hit.point - b0.lerp(b1, hit.t).com(b.body);
                let closing = (point_speed(b.body, rb) - point_speed(a.body, ra)).dot(hit.normal);
                if closing >= -1e-5 {
                    continue;
                }
                if earliest.is_none_or(|old: super::Hit| hit.t < old.t - 1e-5) {
                    earliest = Some(hit);
                    levers = [ra, rb];
                    normal_speed = closing;
                    count = 1.;
                } else if earliest.is_some_and(|old| {
                    (hit.t - old.t).abs() <= 1e-5 && hit.normal.dot(old.normal) > 0.999
                }) {
                    levers[0] += ra;
                    levers[1] += rb;
                    normal_speed += closing;
                    count += 1.;
                }
            }
        }
        if earliest.is_some() {
            break;
        }
    }
    let hit = earliest?;
    let [ra, rb] = levers.map(|r| r / count);
    let n = hit.normal;
    // A bumper contact can start at t=0 on every throttle tick. Preserve
    // normal travel already swept by both cars so contact cannot pin the
    // pair to last tick's positions. Limit it to the shorter sweep so a
    // target stopped against a wall stays there.
    let travel_a = (a1.p - a0.p).dot(n);
    let travel_b = (b1.p - b0.p).dot(n);
    let shared = travel_a.min(travel_b).max(0.) + travel_a.max(travel_b).min(0.);
    let advance = n * (shared * (1. - hit.t));
    for (body, pose, end) in [
        (&mut *a.body, a0.lerp(a1, hit.t), a1),
        (&mut *b.body, b0.lerp(b1, hit.t), b1),
    ] {
        let remaining = end.p - pose.p;
        body.position = (pose.p + advance + remaining - n * remaining.dot(n)).to_array();
        body.quaternion = pose.q.to_array();
        body.refresh_orientation();
    }
    let ai = a.response.inverse_inertia(a.body);
    let bi = b.response.inverse_inertia(b.body);
    let inverse_mass = a.body.inverse_mass + b.body.inverse_mass;
    let effective = |direction: Vec3| {
        let ax = ra.cross(direction);
        let bx = rb.cross(direction);
        inverse_mass
            + ax.dot(super::native_transform(ax.to_array(), &ai).into())
            + bx.dot(super::native_transform(bx.to_array(), &bi).into())
    };
    let normal_mass = effective(n);

    let impulse = -(1. + restitution) * (normal_speed / count) / normal_mass;
    apply_vehicle(a.body, -impulse * n, ra, &ai);
    apply_vehicle(b.body, impulse * n, rb, &bi);
    let relative = point_speed(b.body, rb) - point_speed(a.body, ra);
    let tangent = relative - n * relative.dot(n);
    if let Some(direction) = tangent.try_normalize() {
        let magnitude = (tangent.length() / effective(direction)).min(friction * impulse);
        apply_vehicle(a.body, magnitude * direction, ra, &ai);
        apply_vehicle(b.body, -magnitude * direction, rb, &bi);
    }
    Some((impulse, hit.point + advance))
}

fn point_speed(body: &NativeRigidBody, lever: Vec3) -> Vec3 {
    Vec3::from(body.velocity) + Vec3::from(body.angular_velocity).cross(lever)
}

// Clip the incident face against the four side planes of a reference face.
// The area centroid gives a lever on the shared patch even when a long
// door overlaps just one corner of the other vehicle.
fn face_contact(reference: BoxPose, incident: BoxPose, n: Vec3) -> Option<Vec3> {
    let axes = reference.axes();
    let r = (0..3).max_by(|&i, &j| axes[i].dot(n).abs().total_cmp(&axes[j].dot(n).abs()))?;
    if axes[r].dot(n).abs() < 0.99999 {
        return None;
    }
    let other = incident.axes();
    let k = (0..3).max_by(|&i, &j| other[i].dot(n).abs().total_cmp(&other[j].dot(n).abs()))?;
    let center = incident.p - other[k] * (other[k].dot(n).signum() * incident.h[k]);
    let u = other[(k + 1) % 3] * incident.h[(k + 1) % 3];
    let v = other[(k + 2) % 3] * incident.h[(k + 2) % 3];
    let mut poly = [Vec3::ZERO; 12];
    poly[..4].copy_from_slice(&[
        center - u - v,
        center + u - v,
        center + u + v,
        center - u + v,
    ]);
    let mut len = 4;
    for (axis, limit) in [
        (axes[(r + 1) % 3], reference.h[(r + 1) % 3]),
        (axes[(r + 2) % 3], reference.h[(r + 2) % 3]),
        (n, reference.h[r]),
    ] {
        for sign in [1., -1.] {
            if axis == n && sign < 0. {
                continue;
            }
            if len == 0 {
                return None;
            }
            let old = poly;
            let count = len;
            len = 0;
            let distance = |p: Vec3| (p - reference.p).dot(axis) * sign - limit - 0.0001;
            let mut prev = old[count - 1];
            for &p in &old[..count] {
                let (a, b) = (distance(prev), distance(p));
                if (a <= 0.) != (b <= 0.) {
                    poly[len] = prev.lerp(p, a / (a - b));
                    len += 1;
                }
                if b <= 0. {
                    poly[len] = p;
                    len += 1;
                }
                prev = p;
            }
        }
    }
    if len == 0 {
        return None;
    }
    let mut moment = Vec3::ZERO;
    let mut area = 0.;
    for pair in poly[1..len].windows(2) {
        let weight = (pair[0] - poly[0]).cross(pair[1] - poly[0]).length();
        moment += (poly[0] + pair[0] + pair[1]) * (weight / 3.);
        area += weight;
    }
    Some(if area > 1e-9 {
        moment / area
    } else {
        poly[..len].iter().copied().sum::<Vec3>() / len as f32
    })
}

pub fn touching(
    a: &NativeRigidBody,
    sa: &[Primitive],
    b: &NativeRigidBody,
    sb: &[Primitive],
) -> bool {
    let (ap, bp) = (Pose::of(a), Pose::of(b));
    sa.iter().any(|&x| {
        sb.iter()
            .any(|&y| primitive_hit(ap, ap, x, bp, bp, y).is_some())
    })
}
fn primitive_hit(
    ap: Pose,
    an: Pose,
    a: Primitive,
    bp: Pose,
    bn: Pose,
    b: Primitive,
) -> Option<Hit> {
    let center = |pose: Pose, local| pose.p + pose.q * local;
    match (a, b) {
        (
            Primitive::Box {
                center: ac,
                rotation: ar,
                half: ah,
            },
            Primitive::Box {
                center: bc,
                rotation: br,
                half: bh,
            },
        ) => {
            let pa = center(ap, ac);
            let pb = center(bp, bc);
            let da = center(an, ac) - pa;
            let db = center(bn, bc) - pb;
            let mut a = BoxPose {
                p: pa,
                q: ap.q * ar,
                h: ah,
            };
            let mut b = BoxPose {
                p: pb,
                q: bp.q * br,
                h: bh,
            };
            let mut hit = boxes(a, da, b, db)?;
            a.p += da * hit.t;
            b.p += db * hit.t;
            // Average the reciprocal closest-point witnesses so argument
            // order cannot move a face contact to one car's centerline.
            let pb = b.closest(a.p);
            let pa = a.closest(pb);
            hit.point = face_contact(a, b, hit.normal)
                .or_else(|| face_contact(b, a, -hit.normal))
                .unwrap_or((hit.point * 2. + pa + pb) * 0.25);
            Some(hit)
        }
        (
            Primitive::Sphere { center: ac, radius },
            Primitive::Box {
                center: bc,
                rotation,
                half,
            },
        ) => {
            let pa = center(ap, ac);
            let pb = center(bp, bc);
            sphere_box(
                pa,
                center(an, ac) - pa,
                radius,
                BoxPose {
                    p: pb,
                    q: bp.q * rotation,
                    h: half,
                },
                center(bn, bc) - pb,
            )
        }
        (Primitive::Box { .. }, Primitive::Sphere { .. }) => primitive_hit(bp, bn, b, ap, an, a)
            .map(|hit| Hit {
                normal: -hit.normal,
                ..hit
            }),
        (
            Primitive::Sphere {
                center: ac,
                radius: ar,
            },
            Primitive::Sphere {
                center: bc,
                radius: br,
            },
        ) => {
            let pa = center(ap, ac);
            let pb = center(bp, bc);
            let da = center(an, ac) - pa;
            let db = center(bn, bc) - pb;
            let delta = pb - pa;
            let motion = db - da;
            let c = delta.length_squared() - (ar + br).powi(2);
            let t = if c <= 0. {
                0.
            } else {
                let b = delta.dot(motion);
                let a = motion.length_squared();
                let discriminant = b * b - a * c;
                if b >= 0. || discriminant < 0. {
                    return None;
                }
                c / (-b + discriminant.sqrt())
            };
            let normal = (delta + motion * t).try_normalize()?;
            (t <= 1.).then_some(Hit {
                t,
                normal,
                point: (pa + da * t + pb + db * t + normal * (ar - br)) * 0.5,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_rigidbody::native_racer_inertia;
    use glam::Quat;

    const HALF: Vec3 = Vec3::new(0.9, 0.65, 2.2);
    const SHAPE: [Primitive; 1] = [Primitive::Box {
        center: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        half: HALF,
    }];

    fn body(position: Vec3, velocity: Vec3, mass: f32) -> NativeRigidBody {
        let mut body = NativeRigidBody {
            position: position.to_array(),
            velocity: velocity.to_array(),
            angular_velocity: [0.; 3],
            quaternion: Quat::IDENTITY.to_array(),
            local_inertia: native_racer_inertia(mass, HALF.to_array(), [1.; 3]),
            world_inverse_inertia: [0.; 16],
            orientation: [0.; 16],
            inverse_mass: mass.recip(),
            local_com_offset: [0.; 3],
            forces: Default::default(),
            awake: true,
        };
        body.refresh_orientation();
        body
    }

    #[test]
    fn door_contact_lever_is_center_of_overlapping_faces() {
        let door = BoxPose {
            p: Vec3::ZERO,
            q: Quat::IDENTITY,
            h: HALF,
        };
        let nose = BoxPose {
            p: Vec3::new(HALF.x + HALF.z, 0., 1.9),
            q: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            h: HALF,
        };
        // Incident front face overlaps the door between z=1.0 and z=2.2.
        let p = face_contact(door, nose, Vec3::X).unwrap();
        assert!(p.distance(Vec3::new(HALF.x, 0., 1.6)) < 0.001);
    }
    #[test]
    fn sustained_bumper_contact_advances_the_struck_car() {
        let mut a = body(-Vec3::Z * (2. * HALF.z), Vec3::Z * 5., 1400.);
        let mut b = body(Vec3::ZERO, Vec3::Z * 5., 1400.);
        for _ in 0..120 {
            let start = a.clone();
            let target = b.clone();
            a.velocity[2] += 2. / 120.;
            a.position[2] += a.velocity[2] / 120.;
            b.position[2] += b.velocity[2] / 120.;
            collide(
                Motion {
                    previous: &start,
                    body: &mut a,
                    shapes: &SHAPE,
                    response: Default::default(),
                },
                Motion {
                    previous: &target,
                    body: &mut b,
                    shapes: &SHAPE,
                    response: Default::default(),
                },
                0.,
                0.5,
            );
        }
        assert!(b.position[2] >= 5. && b.velocity[2] > 5.9);
        assert!((b.position[2] - a.position[2] - 2. * HALF.z).abs() < 0.001);
    }

    #[test]
    fn sweep_at_300_kmh_conserves_momentum_against_light_and_heavy_targets() {
        let speed = 300. / 3.6;
        for (offset, mass) in [(0., 1300.), (0., 14_000.), (-0.6, 1600.), (0.6, 1600.)] {
            let start = body(Vec3::new(offset, 0., -6.), Vec3::Z * speed, 1300.);
            let parked = body(Vec3::ZERO, Vec3::ZERO, mass);
            let mut a = start.clone();
            let mut b = parked.clone();
            // An intentionally long sweep completely crosses the target.
            a.position[2] = 6.;
            let impulse = collide(
                Motion {
                    previous: &start,
                    body: &mut a,
                    shapes: &SHAPE,
                    response: Default::default(),
                },
                Motion {
                    previous: &parked,
                    body: &mut b,
                    shapes: &SHAPE,
                    response: Default::default(),
                },
                0.1,
                0.5,
            );
            assert!(impulse > 0. && (a.position[2] + 4.4).abs() < 1e-4);
            let momentum = Vec3::from(a.velocity) * 1300. + Vec3::from(b.velocity) * mass;
            assert!(momentum.distance(Vec3::Z * 1300. * speed) < 0.03);
            let energy = |b: &NativeRigidBody| {
                Vec3::from(b.velocity).length_squared() / b.inverse_mass
                    + Vec3::from(b.angular_velocity)
                        .powf(2.)
                        .dot(b.local_inertia.into())
            };
            assert!(energy(&a) + energy(&b) <= energy(&start));
            if offset == 0. {
                assert_eq!(a.angular_velocity, [0.; 3]);
                assert!((b.velocity[2] - a.velocity[2] - speed * 0.1).abs() < 0.001);
            } else {
                assert!(a.angular_velocity[1] * offset < 0.);
            }
        }
    }

    #[test]
    fn elevated_side_impact_can_roll_an_airborne_civilian() {
        use crate::{
            static_collision::{self, CollisionTriangle},
            Triangle,
        };
        let start_a = body(Vec3::new(-3., 2.85, 0.), Vec3::X * 60., 6000.);
        let start_b = body(Vec3::Y * 2., Vec3::ZERO, 1300.);
        let mut a = start_a.clone();
        let mut b = start_b.clone();
        a.position[0] = -1.5;
        assert!(
            collide(
                Motion {
                    previous: &start_a,
                    body: &mut a,
                    shapes: &SHAPE,
                    response: Default::default()
                },
                Motion {
                    previous: &start_b,
                    body: &mut b,
                    shapes: &SHAPE,
                    response: Default::default()
                },
                0.1,
                0.5,
            ) > 0.
        );
        let [p0, p1, p2, p3] = [
            Vec3::new(-40., 0., -40.),
            Vec3::new(-40., 0., 40.),
            Vec3::new(80., 0., 40.),
            Vec3::new(80., 0., -40.),
        ];
        let floor = [Triangle::new(p0, p1, p2), Triangle::new(p0, p2, p3)].map(|triangle| {
            CollisionTriangle {
                triangle,
                owner: None,
                sector: 0,
                resource: 0,
                triangle_id: 0,
                material: 0,
            }
        });
        let mut rolled = false;
        let mut airborne = false;
        for _ in 0..120 {
            let previous = b.clone();
            b.forces.force[1] = -9.81 / b.inverse_mass;
            b.integrate(crate::FIXED_DT);
            static_collision::resolve_compound(&mut b, &previous, &SHAPE, &floor, crate::FIXED_DT);
            let rotation = Quat::from_array(b.quaternion);
            let up = rotation.conjugate() * Vec3::Y;
            let clearance = b.position[1] - up.abs().dot(HALF);
            rolled |= up.y < 0.;
            airborne |= clearance > 0.02;
        }
        assert!(rolled && airborne, "rolled={rolled}, airborne={airborne}");
    }
    #[test]
    fn simultaneous_pinching_contacts_converge_without_duplicate_bounce() {
        let mut left = body(-Vec3::Z * 4.4, Vec3::Z * 20., 1300.);
        let mut center = body(Vec3::ZERO, Vec3::ZERO, 1300.);
        let mut right = body(Vec3::Z * 4.4, -Vec3::Z * 20., 1300.);
        let solve = |a: &mut NativeRigidBody, b: &mut NativeRigidBody, restitution| {
            let old_a = a.clone();
            let old_b = b.clone();
            collide(
                Motion {
                    previous: &old_a,
                    body: a,
                    shapes: &SHAPE,
                    response: Default::default(),
                },
                Motion {
                    previous: &old_b,
                    body: b,
                    shapes: &SHAPE,
                    response: Default::default(),
                },
                restitution,
                0.,
            )
        };
        for pass in 0..4 {
            let restitution = if pass == 0 { 0.1 } else { 0. };
            let left_hit = solve(&mut left, &mut center, restitution);
            let right_hit = solve(&mut center, &mut right, restitution);
            if pass == 0 {
                assert!(left_hit > 0. && right_hit > 0.);
            }
        }
        let sum = left.velocity[2] + center.velocity[2] + right.velocity[2];
        assert!(sum.abs() < 1e-4);
        assert!(center.velocity[2].abs() < 0.5);
        assert!((left.velocity[2] - center.velocity[2]).max(0.) < 0.5);
    }
    #[test]
    fn swept_bounds_do_not_hit_separate_road_decks() {
        let start = body(Vec3::new(0., 3., -6.), Vec3::Z * 80., 1300.);
        let mut a = start.clone();
        a.position[2] = 6.;
        let parked = body(Vec3::ZERO, Vec3::ZERO, 1400.);
        let mut b = parked.clone();
        assert_eq!(
            collide(
                Motion {
                    previous: &start,
                    body: &mut a,
                    shapes: &SHAPE,
                    response: Default::default()
                },
                Motion {
                    previous: &parked,
                    body: &mut b,
                    shapes: &SHAPE,
                    response: Default::default()
                },
                0.1,
                0.5,
            ),
            0.
        );
        assert_eq!(a.position[2], 6.);
        assert_eq!(b.velocity, parked.velocity);
    }
}
