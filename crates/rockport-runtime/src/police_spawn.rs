//! Ambient patrol lifecycle and pursuit initiation for Rockport free roam.
use glam::Vec3;
use nfsmw_vehicle::{CollisionWorld, State};

pub const FIELD: &str = "ambient_police";
pub(crate) const MIN_ADMISSION_DISTANCE: f32 = 150.;
pub(crate) const MAX_ADMISSION_DISTANCE: f32 = 400.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Waiting,
    Patrolling,
    Pursuing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    WitnessedSpeeding,
    PoliceContact,
    WitnessedCollision,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Status {
    pub last_outcome: Option<crate::pursuit_director::Phase>,
    /// Accumulated damage from police impacts during this pursuit, 0..=1.
    pub player_damage: f32,
    pub phase: Phase,
    pub spawned: u32,
    pub started: u32,
    pub reason: Option<Reason>,
}

pub(crate) fn visible(world: &CollisionWorld, eye: Vec3, point: Vec3) -> bool {
    let distance = eye.distance(point);
    world
        .segment_hit(eye, point, 1.)
        .is_none_or(|hit| distance - hit < 1.)
}

// Cop interface +0x7c (0x416540). Close sight works at any bearing.
// Beyond that radius use the forward vector and 0x43d270's -0.3 threshold.
fn in_view(delta: Vec3, nose: Vec3, profile: &rockport_assets::pursuit_profiles::Profile) -> bool {
    let distance = delta.length();
    distance < profile.sight_range
        && (distance < profile.peripheral_range || nose.dot(delta) > -0.3 * distance)
}

// At highway speed look another 1.5 seconds down the road. Only the
// narrow forward cone gets extra range, and it still needs a clear ray.
fn highway_view(delta: Vec3, unit: State, range: f32) -> bool {
    let reach = ((unit.speed - 25.) * 1.5).clamp(0., 100.);
    let distance = delta.length();
    reach > 0.
        && distance < range + reach
        && nfsmw_vehicle::forward(unit.yaw).dot(delta) > 0.90 * distance
}

// Local collision avoidance in the gap between two sight samples.
pub(crate) fn near_contact(unit: State, player: State) -> bool {
    let delta = player.position - unit.position;
    let closing = (unit.velocity - player.velocity).dot(delta.normalize_or_zero());
    delta.length_squared() <= (16. + 0.75 * closing.max(0.)).min(50.).powi(2)
}

#[derive(Default)]
pub(crate) struct Sight {
    elapsed: f32,
    pub seen: bool,
    pub reported: bool,
}

impl Sight {
    // The event that starts a pursuit is itself a confirmed sighting.
    // Keep it valid until the first regular observation.
    pub fn confirm(&mut self) {
        self.seen = true;
        self.elapsed = 0.;
    }

    // Retain the normal 0.25 s sampling period at city speeds. At
    // 300 km/h a quarter second would leave 21 m between observations.
    pub fn sample(
        &mut self,
        dt: f32,
        world: &CollisionWorld,
        unit: State,
        point: Vec3,
        profile: &rockport_assets::pursuit_profiles::Profile,
        pursuit: bool,
    ) -> bool {
        self.elapsed += dt;
        self.reported = false;
        let fast = pursuit && unit.speed > 25.;
        let period = if fast { 0.1 } else { 0.25 };
        if self.elapsed >= period {
            self.elapsed %= period;
            let delta = point - unit.position;
            let in_range = in_view(delta, nfsmw_vehicle::forward(unit.yaw), profile)
                || fast && highway_view(delta, unit, profile.sight_range);
            let eye = Vec3::Y * if fast { 1.1 } else { 0.5 };
            self.seen = in_range && visible(world, unit.position + eye, point + eye);
            self.reported = self.seen;
        }
        self.seen
    }
}

pub(crate) fn witnessed(world: &CollisionWorld, cop: State, player: State) -> bool {
    player.speed.abs() * 3.6 >= 110. && witnessed_collision(world, cop, player)
}

pub(crate) fn witnessed_collision(world: &CollisionWorld, cop: State, player: State) -> bool {
    let delta = player.position - cop.position;
    delta.y.abs() < 5.
        && delta.length_squared() < 105. * 105.
        && nfsmw_vehicle::forward(cop.yaw).dot(delta.normalize_or_zero()) > -0.25
        && visible(
            world,
            cop.position + Vec3::Y * 1.1,
            player.position + Vec3::Y,
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_vehicle::{Triangle, Vehicle};

    #[test]
    fn pursuit_sight_uses_inner_radius_then_facing_and_outer_radius() {
        let row = rockport_assets::pursuit_profiles::Profile {
            sight_range: 151.,
            peripheral_range: 51.,
            ..Default::default()
        };
        let sees = |offset| in_view(offset, Vec3::Z, &row);
        assert!(sees(Vec3::NEG_Z * 50.));
        assert!(!sees(Vec3::NEG_Z * 51.));
        assert!(sees(Vec3::new(80., 0., -20.)));
        assert!(!sees(Vec3::new(80., 0., -30.)));
        assert!(sees(Vec3::Z * 150.));
        assert!(!sees(Vec3::Z * 151.));
    }

    #[test]
    fn a_distant_unseen_car_does_not_trigger_yielding() {
        let unit = crate::police_prediction::tests::car();
        let mut player = unit;
        player.position.z -= 120.;
        assert!(!near_contact(unit, player));
        player.position.z += 90.;
        assert!(!near_contact(unit, player));
        player.velocity = Vec3::ZERO;
        assert!(near_contact(unit, player));
        player.position = unit.position;
        assert!(near_contact(unit, player));
    }

    #[test]
    fn highway_sight_needs_a_clear_forward_view_and_rechecks_quickly() {
        let floor = Triangle::new(
            Vec3::new(-50., 0., 50.),
            Vec3::new(50., 0., 50.),
            Vec3::new(0., 0., -250.),
        );
        let screen = Triangle::new(
            Vec3::new(-10., 0., -60.),
            Vec3::new(10., 0., -60.),
            Vec3::new(0., 10., -60.),
        );
        let open = CollisionWorld::new(vec![floor]).unwrap();
        let blocked = CollisionWorld::new(vec![floor, screen]).unwrap();
        let mut cop = Vehicle::spawn(&open, Vec3::ZERO, 0.).unwrap().state;
        cop.speed = 65.;
        let profile = rockport_assets::pursuit_profiles::Profile {
            sight_range: 151.,
            peripheral_range: 51.,
            ..Default::default()
        };
        let mut sight = Sight::default();
        let ahead = Vec3::NEG_Z * 200.;
        assert!(!sight.sample(0.25, &open, cop, ahead, &profile, false));
        assert!(sight.sample(0.1, &open, cop, ahead, &profile, true));
        assert!(!sight.sample(0.1, &blocked, cop, ahead, &profile, true));
        assert!(!sight.sample(0.1, &open, cop, Vec3::X * 200., &profile, true));
        assert!(!sight.sample(0.1, &open, cop, -ahead, &profile, true));
    }

    #[test]
    fn patrol_requires_speed_range_facing_and_clear_sight() {
        let floor = Triangle::new(
            Vec3::new(-100., 0., -140.),
            Vec3::new(100., 0., -140.),
            Vec3::new(0., 0., 140.),
        );
        let wall = Triangle::new(
            Vec3::new(-5., 0., -8.),
            Vec3::new(5., 0., -8.),
            Vec3::new(0., 6., -8.),
        );
        let clear = CollisionWorld::new(vec![floor]).unwrap();
        let blocked = CollisionWorld::new(vec![floor, wall]).unwrap();
        let cop = Vehicle::spawn(&clear, Vec3::ZERO, 0.).unwrap().state;
        let mut player = State {
            position: Vec3::new(0., 0., -20.),
            speed: 34.,
            ..cop
        };
        assert!(witnessed(&clear, cop, player));
        assert!(!witnessed(&blocked, cop, player));
        player.position.z = 20.;
        assert!(!witnessed(&clear, cop, player));
        player.position.z = -110.;
        assert!(!witnessed(&clear, cop, player));
        player.position.z = -20.;
        player.speed = 25.;
        assert!(!witnessed(&clear, cop, player));
    }
}
