//! Read-only, bounded collision inspection. Nothing here changes participation.
use glam::Vec3;
pub use nfsmw_vehicle::static_collision::Primitive;
use nfsmw_vehicle::{
    static_collision::{CollisionTriangle, Contact},
    CollisionWorld,
};

pub const MAX_DEBUG_TRIANGLES: usize = 2000;

#[derive(Default)]
pub struct CollisionInspection {
    pub triangles: Vec<CollisionTriangle>,
    pub contacts: Vec<Contact>,
    pub chassis_bounds: Option<[Vec3; 8]>,
    pub wall_primitives: Vec<nfsmw_vehicle::static_collision::Primitive>,
    pub wheels: Option<[nfsmw_vehicle::native_diagnostics::WheelDiagnostics; 4]>,
    pub world_com: Option<Vec3>,
    pub yaw_radians: Option<f32>,
    pub linear_velocity: Option<Vec3>,
    pub angular_velocity: Option<Vec3>,
    pub net_impulse: Vec3,
    pub net_angular_impulse: Vec3,
    pub total_nearby_triangles: usize,
    pub query_microseconds: u128,
}

impl CollisionInspection {
    /// Copy actual simulation state; this never runs or modifies a physics step.
    pub fn capture_vehicle(&mut self, vehicle: &nfsmw_vehicle::Vehicle) {
        self.contacts = vehicle.static_contacts().to_vec();
        self.chassis_bounds = vehicle.static_collision_bounds();
        self.wall_primitives = vehicle.static_collision_primitives_world();
        self.wheels = vehicle.native_wheel_diagnostics();
        self.world_com = vehicle
            .native_pose_diagnostics()
            .map(|pose| Vec3::from(pose.world_com));
        self.yaw_radians = Some(vehicle.state.yaw);
        self.linear_velocity = Some(vehicle.state.velocity);
        self.angular_velocity = Some(vehicle.state.angular_velocity);
        self.net_impulse = self.contacts.iter().map(|c| c.linear_impulse).sum();
        self.net_angular_impulse = self.contacts.iter().map(|c| c.angular_impulse).sum();
    }
    /// Radius is deliberately bounded: inspection must not turn into a whole-map scan.
    pub fn geometry(world: &CollisionWorld, center: Vec3, radius: f32) -> Self {
        if !center.is_finite() || !radius.is_finite() {
            return Self::default();
        }
        let radius = Vec3::splat(radius.clamp(2., 80.));
        let start = std::time::Instant::now();
        let mut triangles = world.static_triangles_near(center - radius, center + radius);
        let total_nearby_triangles = triangles.len();
        triangles.truncate(MAX_DEBUG_TRIANGLES);
        Self {
            triangles,
            total_nearby_triangles,
            query_microseconds: start.elapsed().as_micros(),
            ..Self::default()
        }
    }
}
