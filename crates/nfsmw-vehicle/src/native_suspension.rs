//! Verified scalar suspension law within original speed.exe 006aa020.
//! Original ground query and rigid-body integration remain caller dependencies.

#[derive(Clone, Copy, Debug)]
pub struct SuspensionParams {
    /// data+08/+0c: progressive spring slope, front/rear.
    pub progressive: f32,
    /// data+38/+3c multiplied by global008aae8c.
    pub spring_stiffness: f32,
    /// data+30/+34 multiplied by global008aae8c (positive compression speed).
    pub compression_damping: f32,
    /// data+28/+2c multiplied by global008aae8c (nonpositive speed).
    pub rebound_damping: f32,
    /// data+40/+44 multiplied by global008a9388.
    pub digression_velocity: f32,
    /// 1 - data+00/+04; native applies nonlinear shaping only below one.
    pub digression_exponent: f32,
    /// data+58 multiplied by global00891608 and caller context+ac.
    pub damping_cutoff_per_context_mass: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CenterOfMassConfig {
    pub front_z: f32,            //chassis64
    pub rear_z: f32,             //chassis64 - chassis54
    pub height_m: f32,           //chassis50 *8a9388
    pub front_bias_percent: f32, //chassis6c
    pub ride_offset_m: [f32; 2], //chassis18/1c *8a9388
    pub body_half_height: f32,   //body interface48 returned vector Y
    pub length_units: f32,       //8a9388
    pub percent_units: f32,      //890dc4
}

/// 0x68d800: suspension updates the original initial COM before force evaluation.
/// The caller's bias delta and ride-height delta are explicit owner inputs.
pub fn suspension_center_of_mass(
    c: &CenterOfMassConfig,
    previous_contact_count: usize,
    bias_delta_percent: f32,
    ride_height_delta_inches: f32,
) -> [f32; 3] {
    let bias = if previous_contact_count == 0 {
        0.5
    } else {
        (bias_delta_percent + c.front_bias_percent) * c.percent_units
    };
    let ride =
        c.ride_offset_m[0].max(c.ride_offset_m[1]) + ride_height_delta_inches * c.length_units;
    [
        0.,
        c.height_m - (ride + c.body_half_height),
        (c.front_z - c.rear_z) * bias + c.rear_z,
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct SuspensionForce {
    pub compression_velocity: f32,
    pub shaped_velocity: f32,
    pub spring: f32,
    pub damping: f32,
    /// Native total, including anti-roll, clamped to nonnegative.
    pub total: f32,
}

/// 006aa615..006aa745 after native contact/travel clamping.
/// `anti_roll` is the signed paired-wheel compression difference times the
/// native axle coefficient; `mass` is original update context+ac.
pub fn suspension_force(
    p: &SuspensionParams,
    compression: f32,
    previous: f32,
    dt: f32,
    anti_roll: f32,
    mass: f32,
    velocity_epsilon: f32,
) -> SuspensionForce {
    assert!(dt > 0.0);
    let velocity = (compression - previous) * (1.0 / dt);
    let spring = (compression * p.progressive + 1.0) * p.spring_stiffness * compression;
    let mut shaped = velocity;
    if p.digression_velocity > velocity_epsilon
        && p.digression_exponent < 1.0
        && velocity.abs() > p.digression_velocity
    {
        shaped = (velocity.abs() / p.digression_velocity).powf(p.digression_exponent)
            * p.digression_velocity;
        if velocity <= 0.0 {
            shaped = -shaped;
        }
    }
    let coefficient = if shaped > 0.0 {
        p.compression_damping
    } else {
        p.rebound_damping
    };
    let mut damping = coefficient * shaped;
    // The native branch discards excessive positive damping; it does not clamp
    // it to the threshold and does not impose a corresponding negative cap.
    if damping > mass * p.damping_cutoff_per_context_mass {
        damping = 0.0;
    }
    SuspensionForce {
        compression_velocity: velocity,
        shaped_velocity: shaped,
        spring,
        damping,
        total: (damping + anti_roll + spring).max(0.0),
    }
}

/// 006aa34b..006aa3xx: signed anti-roll forces from prior compression values.
pub fn axle_anti_roll(left: f32, right: f32, coefficient: f32) -> [f32; 2] {
    let force = (left - right) * coefficient;
    [force, -force]
}

/// Kinematic prefix of 00671530. Rotation/translation of the local wheel center
/// must already have been applied by the caller (native 00401670).
pub fn wheel_point_velocity(
    rotated_offset: [f32; 3],
    center_of_mass_offset: [f32; 3],
    angular_velocity: [f32; 3],
    linear_velocity: [f32; 3],
) -> [f32; 3] {
    let r = std::array::from_fn::<_, 3, _>(|i| rotated_offset[i] - center_of_mass_offset[i]);
    let w = angular_velocity;
    [
        w[1] * r[2] - w[2] * r[1] + linear_velocity[0],
        w[2] * r[0] - w[0] * r[2] + linear_velocity[1],
        w[0] * r[1] - w[1] * r[0] + linear_velocity[2],
    ]
}

/// 006715f5..00671680 conservative contact query extent. This prepares a native
/// query; it does not replace the original 00789cc0 world contact algorithm.
pub fn contact_query_extent(velocity: [f32; 3], dt: f32, radius: f32, max_extent: f32) -> f32 {
    let downward = (-velocity[1] * dt).max(0.0);
    ((velocity[0] * velocity[0] + velocity[2] * velocity[2]).sqrt() * dt + downward + radius)
        .min(max_extent)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalized(a: [f32; 3]) -> [f32; 3] {
    let length = dot(a, a).sqrt();
    // Active native contact requires normal/body-up alignment > .2 and ordinary
    // wheel forward tangent, so a zero basis is invalid caller geometry.
    assert!(length > 0.0 && length.is_finite());
    a.map(|v| v / length)
}

#[derive(Clone, Copy, Debug)]
pub struct ContactHit {
    /// Native contact object+00..08, in original Y-up world coordinates.
    pub point: [f32; 3],
    /// Wheel+3c..44. The adapter must supply the selected triangle normal.
    pub normal: [f32; 3],
}

/// 00402690: normal from three native triangle vertices; orient upward, then
/// cap Y at executable global0089097c=0.9999 WITHOUT renormalizing afterward.
/// The degenerate triangle fallback also passes through that cap.
pub fn original_triangle_normal(vertices: [[f32; 3]; 3]) -> [f32; 3] {
    let a = std::array::from_fn(|i| vertices[1][i] - vertices[0][i]);
    let b = std::array::from_fn(|i| vertices[2][i] - vertices[0][i]);
    let raw = cross(a, b);
    let mut normal = if raw == [0.0; 3] {
        [0.0, 1.0, 0.0]
    } else {
        normalized(raw)
    };
    if normal[1] < 0.0 {
        normal = normal.map(|v| -v);
    }
    if normal[1] >= 0.9999 {
        normal[1] = 0.9999;
    }
    normal
}

/// 0069e290 wheel query anchors: vertical coordinate comes from the native
/// collision/body interface extent, NOT the visual tire center or tire radius.
/// The two X corrections are tires+40/+44 times .001 subtracted from chassis
/// tracks. Native source anchors are returned in constructor wheel order.
pub fn original_wheel_anchors(
    front_track: f32,
    rear_track: f32,
    track_adjust: [f32; 2],
    front_z: f32,
    wheelbase: f32,
    body_vertical_extent: f32,
) -> [[f32; 3]; 4] {
    let front = (front_track - track_adjust[0] * 0.001) * 0.5;
    let rear = (rear_track - track_adjust[1] * 0.001) * 0.5;
    [
        [-front, -body_vertical_extent, front_z],
        [front, -body_vertical_extent, front_z],
        [-rear, -body_vertical_extent, front_z - wheelbase],
        [rear, -body_vertical_extent, front_z - wheelbase],
    ]
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelContactState {
    pub retained: Option<ContactHit>,
}

#[derive(Clone, Copy, Debug)]
pub struct ContactPlane {
    pub hit: ContactHit,
    pub signed_distance: f32,
    pub valid: bool,
    pub retained_previous: bool,
}

/// Explicit world-triangle adapter boundary. Triangle selection/intersection is
/// provided by the existing world implementation and is NOT original 779170 or
/// 786750 spatial lookup. After that boundary the retained-contact and distance
/// algebra follow 789cc0: retention requires the previous hit and caller consent;
/// native 671530 passes literal true. Prior compression and its incoming flag
/// instead gate the separate cached-triangle fast path. Finite-world lifetime
/// invalidation remains the host caller's responsibility.
pub fn triangle_contact_adapter(
    state: &mut WheelContactState,
    current: Option<ContactHit>,
    wheel_center: [f32; 3],
    allow_retention: bool,
) -> ContactPlane {
    let retained_previous = current.is_none() && allow_retention && state.retained.is_some();
    let selected = current.or({
        if allow_retention {
            state.retained
        } else {
            None
        }
    });
    state.retained = selected;
    if let Some(hit) = selected {
        let delta = std::array::from_fn(|i| hit.point[i] - wheel_center[i]);
        ContactPlane {
            hit,
            signed_distance: dot(delta, hit.normal),
            valid: true,
            retained_previous,
        }
    } else {
        ContactPlane {
            hit: ContactHit {
                point: wheel_center,
                normal: [0.0, 1.0, 0.0],
            },
            signed_distance: -1.0,
            valid: false,
            retained_previous: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ContactGeometry {
    pub compression: f32,
    pub alignment: f32,
    pub active: bool,
    pub bottomed_out: bool,
    pub penetration_correction: f32,
    pub lateral_axis: [f32; 3],
    pub longitudinal_axis: [f32; 3],
    pub tire_load_factor: f32,
}

/// 6aa3d9..6aa5ef and 6aa779..6aa87c. `ride_offset` includes the original
/// suspension ride offset plus caller ride-height adjustment; max_travel is the
/// native chassis value converted to meters. Body correction is the maximum
/// across all four wheels, not a sum; caller accumulates this result with max.
pub fn contact_geometry(
    plane: ContactPlane,
    body_up: [f32; 3],
    wheel_forward: [f32; 3],
    ride_offset: f32,
    max_travel: f32,
    previous_compression: f32,
    previous_body_correction: f32,
) -> ContactGeometry {
    let n = plane.hit.normal;
    let alignment = dot(n, body_up).clamp(0.0, 1.0);
    let raw = alignment * ride_offset + plane.signed_distance;
    let mut correction = previous_body_correction;
    if previous_compression == 0.0 {
        correction = correction.max(raw - max_travel);
    }
    let compression = raw.max(0.0).min(max_travel);
    let bottomed_out = raw > max_travel;
    if bottomed_out {
        correction = correction.max(raw - max_travel);
    }
    let active = plane.valid && compression > 0.0 && alignment > 0.2;
    // Original preserves UNNORMALIZED products from the first cross before
    // normalizing the lateral axis. Do not substitute a normalized triple cross.
    let projection = dot(cross(cross(wheel_forward, n), wheel_forward), n);
    let factor = (projection * 4.0 - 3.0).max(0.3);
    let (lateral_axis, longitudinal_axis) = if active {
        let lateral = normalized(cross(n, wheel_forward));
        (lateral, normalized(cross(lateral, n)))
    } else {
        ([0.0; 3], [0.0; 3])
    };
    ContactGeometry {
        compression,
        alignment,
        active,
        bottomed_out,
        penetration_correction: correction,
        lateral_axis,
        longitudinal_axis,
        tire_load_factor: factor,
    }
}

/// 6aa8fd..6aaac*: native lateral no-overshoot bound, then suspension and tire
/// forces combined in world coordinates. `quarter_mass_scale` is global8910f0.
#[allow(clippy::too_many_arguments)] // Mirrors the recovered force-composition inputs.
pub fn compose_wheel_force(
    geometry: &ContactGeometry,
    body_up: [f32; 3],
    suspension: f32,
    lateral_force: f32,
    longitudinal_force: f32,
    lateral_velocity: f32,
    mass: f32,
    dt: f32,
    quarter_mass_scale: f32,
) -> [f32; 3] {
    assert!(dt > 0.0);
    if !geometry.active {
        return [0.0; 3];
    }
    let bound = (mass * quarter_mass_scale / dt * lateral_velocity).abs();
    let lateral = lateral_force.clamp(-bound, bound);
    std::array::from_fn(|i| {
        geometry.lateral_axis[i] * lateral
            + geometry.longitudinal_axis[i] * longitudinal_force
            + body_up[i] * suspension
    })
}

/// 6aab* force-application point local Y correction before chassis transform.
pub fn suspension_application_point(
    local_wheel: [f32; 3],
    compression: f32,
    ride_offset: f32,
) -> [f32; 3] {
    [
        local_wheel[0],
        local_wheel[1] + compression - ride_offset,
        local_wheel[2],
    ]
}

/// 6aac8b..6aad9a: torque arm is transformed application point minus body
/// translation and transformed COM offset. Inputs here are already that arm.
pub fn wheel_force_moment(arm_from_center_of_mass: [f32; 3], force: [f32; 3]) -> [f32; 3] {
    cross(arm_from_center_of_mass, force)
}

/// 6aad9a..6aae07: scale only the summed moment projected on chassis up.
/// `yaw_scale` is data reached through suspension object+a0 then +4c.
/// If context+c8==1, additionally multiply by executable global008aad98.
/// Both are explicit caller data; their semantic class names are inferred.
pub fn scale_yaw_moment(
    moment: [f32; 3],
    body_up: [f32; 3],
    yaw_scale: f32,
    context_class_is_one: bool,
    class_one_scale: f32,
) -> [f32; 3] {
    let yaw = dot(moment, body_up);
    let mut scaled = yaw * yaw_scale;
    if context_class_is_one {
        scaled *= class_one_scale;
    }
    let difference = scaled - yaw;
    std::array::from_fn(|i| moment[i] + body_up[i] * difference)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triangle_normal_keeps_native_upward_y_cap_and_anchor_ignores_tire_radius() {
        let n = original_triangle_normal([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(n, [0.0, 0.9999, 0.0]);
        assert_eq!(original_triangle_normal([[0.0; 3]; 3]), [0.0, 0.9999, 0.0]);
        let anchors = original_wheel_anchors(1.6, 1.6, [0.0; 2], 1.4, 2.8, 0.5);
        assert_eq!(anchors[0], [-0.8, -0.5, 1.4]);
        assert_eq!(anchors[3], [0.8, -0.5, -1.4]);
    }
    #[test]
    fn retained_contact_uses_old_plane_and_new_wheel_center() {
        let mut state = WheelContactState::default();
        let hit = ContactHit {
            point: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        };
        let fresh = triangle_contact_adapter(&mut state, Some(hit), [0.0, 0.1, 0.0], false);
        assert_eq!(fresh.signed_distance, -0.1);
        assert!(!fresh.retained_previous);
        let retained = triangle_contact_adapter(&mut state, None, [0.0, 0.12, 0.0], true);
        assert!(retained.valid && retained.retained_previous);
        assert_eq!(retained.signed_distance, -0.12);
        let missing = triangle_contact_adapter(&mut state, None, [0.0, 0.12, 0.0], false);
        assert!(!missing.valid);
        assert_eq!(missing.signed_distance, -1.0);
    }
    #[test]
    fn contact_compression_frame_and_unnormalized_load_projection() {
        let plane = ContactPlane {
            hit: ContactHit {
                point: [0.0; 3],
                normal: [0.0, 1.0, 0.0],
            },
            signed_distance: -0.05,
            valid: true,
            retained_previous: false,
        };
        let geometry =
            contact_geometry(plane, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 0.2, 0.1, 0.04, 0.0);
        assert!(geometry.active && geometry.bottomed_out);
        assert!((geometry.compression - 0.1).abs() < 1e-6);
        assert!((geometry.penetration_correction - 0.05).abs() < 1e-6);
        assert_eq!(geometry.lateral_axis, [1.0, 0.0, 0.0]);
        assert_eq!(geometry.longitudinal_axis, [0.0, 0.0, 1.0]);
        assert_eq!(geometry.tire_load_factor, 1.0);
        let slope = ContactPlane {
            hit: ContactHit {
                point: [0.0; 3],
                normal: [0.0, 0.8, 0.6],
            },
            ..plane
        };
        let tilted = contact_geometry(slope, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 0.2, 0.2, 0.04, 0.0);
        assert_eq!(tilted.tire_load_factor, 0.3);
        // A normalized triple cross would incorrectly return a larger factor.
        assert!((tilted.lateral_axis[0] - 1.0).abs() < 1e-6);
    }
    #[test]
    fn force_bound_application_point_and_yaw_scaling_match_native_signs() {
        let plane = ContactPlane {
            hit: ContactHit {
                point: [0.0; 3],
                normal: [0.0, 1.0, 0.0],
            },
            signed_distance: -0.05,
            valid: true,
            retained_previous: false,
        };
        let geometry =
            contact_geometry(plane, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 0.2, 0.2, 0.1, 0.0);
        let force = compose_wheel_force(
            &geometry,
            [0.0, 1.0, 0.0],
            100.0,
            1000.0,
            50.0,
            0.1,
            1000.0,
            0.1,
            0.25,
        );
        assert_eq!(force, [250.0, 100.0, 50.0]);
        let point = suspension_application_point([0.5, 0.0, 1.0], 0.1, 0.2);
        assert_eq!(point, [0.5, -0.1, 1.0]);
        assert_eq!(
            wheel_force_moment([0.0, 0.0, 1.0], [10.0, 0.0, 0.0]),
            [0.0, 10.0, 0.0]
        );
        assert_eq!(
            scale_yaw_moment([2.0, 10.0, 3.0], [0.0, 1.0, 0.0], 2.0, true, 0.5),
            [2.0, 10.0, 3.0]
        );
        assert_eq!(
            scale_yaw_moment([2.0, 10.0, 3.0], [0.0, 1.0, 0.0], 2.0, false, 0.5),
            [2.0, 20.0, 3.0]
        );
    }
    fn params() -> SuspensionParams {
        SuspensionParams {
            progressive: 2.0,
            spring_stiffness: 10000.0,
            compression_damping: 100.0,
            rebound_damping: 200.0,
            digression_velocity: 1.0,
            digression_exponent: 0.5,
            damping_cutoff_per_context_mass: 10.0,
        }
    }
    #[test]
    fn static_progressive_spring_and_paired_anti_roll() {
        let p = params();
        let f = suspension_force(&p, 0.1, 0.1, 0.01, 0.0, 1000.0, 0.0001);
        assert!((f.spring - 1200.0).abs() < 0.001);
        assert_eq!(f.damping, 0.0);
        let pair = axle_anti_roll(0.2, 0.1, 1000.0);
        assert_eq!(pair, [100.0, -100.0]);
    }
    #[test]
    fn digression_and_asymmetric_dampers_preserve_velocity_sign() {
        let p = params();
        let positive = suspension_force(&p, 0.2, 0.0, 0.05, 0.0, 1000.0, 0.0001);
        let negative = suspension_force(&p, 0.0, 0.2, 0.05, 0.0, 1000.0, 0.0001);
        assert_eq!(positive.shaped_velocity, 2.0);
        assert_eq!(positive.damping, 200.0);
        assert_eq!(negative.shaped_velocity, -2.0);
        assert_eq!(negative.damping, -400.0);
        assert_eq!(negative.total, 0.0);
    }
    #[test]
    fn excessive_positive_damping_is_discarded_and_not_capped() {
        let mut p = params();
        p.damping_cutoff_per_context_mass = 0.1;
        let f = suspension_force(&p, 0.2, 0.0, 0.05, 0.0, 1000.0, 0.0001);
        assert_eq!(f.damping, 0.0);
        assert_eq!(f.total, f.spring);
    }
    #[test]
    fn contact_query_accounts_for_rotation_downward_motion_and_native_cap() {
        let v = wheel_point_velocity([1.0, 0.0, 0.0], [0.0; 3], [0.0, 2.0, 0.0], [3.0, -4.0, 0.0]);
        assert_eq!(v, [3.0, -4.0, -2.0]);
        assert!(
            (contact_query_extent(v, 0.1, 0.3, 10.0) - (13.0f32.sqrt() * 0.1 + 0.7)).abs()
                < 0.00001
        );
        assert_eq!(contact_query_extent(v, 1.0, 0.3, 0.5), 0.5);
    }
}
