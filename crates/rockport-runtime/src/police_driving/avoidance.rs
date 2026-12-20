use crate::npc_motion::TrafficBody;
use glam::Vec3;
use nfsmw_vehicle::{forward, State};

// 0x40a430 fits a capsule to the longer horizontal axis of a vehicle.
struct Capsule {
    start: Vec3,
    axis: Vec3,
    radius: f32,
}

impl Capsule {
    fn vehicle(state: State, half_width: f32, half_length: f32) -> Self {
        let nose = forward(state.yaw);
        let (heading, major, minor) = if half_length >= half_width {
            (nose, half_length, half_width)
        } else {
            (nose.cross(Vec3::Y), half_width, half_length)
        };
        let inset = minor * minor / major;
        let half_axis = heading * (major - inset);
        Self {
            start: state.position - half_axis,
            axis: half_axis * 2.,
            radius: inset.hypot(minor),
        }
    }

    // 0x409f90 projects the two segment parameters, including parallel axes.
    fn separation(&self, other: &Self) -> Vec3 {
        let d = self.start - other.start;
        let a = self.axis.length_squared();
        let b = self.axis.dot(other.axis);
        let c = other.axis.length_squared();
        let e = self.axis.dot(d);
        let f = other.axis.dot(d);
        let determinant = a * c - b * b;
        let mut s = if determinant >= 1e-20 {
            ((b * f - e * c) / determinant).clamp(0., 1.)
        } else {
            0.
        };
        let mut t = if c >= 1e-20 { (b * s + f) / c } else { 0. };
        if !(0. ..=1.).contains(&t) || c < 1e-20 {
            t = t.clamp(0., 1.);
            s = if a >= 1e-20 {
                ((b * t - e) / a).clamp(0., 1.)
            } else {
                0.
            };
        }
        d + self.axis * s - other.axis * t
    }
}

// 0x423990 sums 0x418a50 over the vehicle neighbours observed by this unit.
pub(super) fn vehicles(state: State, width: f32, length: f32, neighbours: &[TrafficBody]) -> Vec3 {
    let ours = Capsule::vehicle(state, width, length);
    let mut sum = Vec3::ZERO;
    for body in neighbours {
        let other = Capsule::vehicle(body.state, body.half_width, body.half_length);
        let gap = ours.separation(&other);
        let distance = gap.length();
        let mut repulsion =
            gap * ((ours.radius + other.radius).powi(2) / distance.powi(3).max(0.1));
        let strength = repulsion.length();
        if strength <= 1e-5 {
            continue;
        }
        let velocity = state.velocity - body.state.velocity;
        let separation = state.position - body.state.position;
        let mut gain = 2.7;
        if velocity.length_squared() > 1e-5 {
            let t = -separation.dot(velocity) / velocity.length_squared();
            if t > 0.05 {
                let nearest = separation + velocity * t;
                gain += 5.3 / (t + 0.5 * nearest.length_squared()).powi(2);
            }
        }
        repulsion *= gain.min(44.444447 / strength);
        sum += repulsion;
    }
    sum
}

#[test]
fn car_separation_includes_segment_endpoints_and_parallel_sides() {
    let capsule = |start, axis| Capsule {
        start,
        axis,
        radius: 1.,
    };
    let ours = capsule(Vec3::ZERO, Vec3::Z * 4.);
    let alongside = capsule(Vec3::new(3., 0., 2.), Vec3::Z * 4.);
    assert_eq!(ours.separation(&alongside), Vec3::NEG_X * 3.);
    let crossing = capsule(Vec3::new(-2., 0., 6.), Vec3::X * 4.);
    assert_eq!(ours.separation(&crossing), Vec3::NEG_Z * 2.);
    assert_eq!(crossing.separation(&ours), Vec3::Z * 2.);
}
