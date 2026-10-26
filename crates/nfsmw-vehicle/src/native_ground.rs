//! Collision adapter records and recovered per-wheel material lifetime.
use crate::native_tire::TireSurface;

#[derive(Clone, Copy, Debug)]
pub struct SurfaceProfile {
    /// Original surface collection key, never inferred from a render texture.
    pub key: u32,
    pub tire: TireSurface,
    pub hold_seconds: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SurfaceState {
    pub profile: SurfaceProfile,
    pub remaining: f32,
}
impl SurfaceState {
    pub fn new(profile: SurfaceProfile) -> Self {
        Self {
            profile,
            remaining: 0.,
        }
    }
    /// 66a460 decrements the timer; 66a4b0 rebinds at <=0, or refreshes
    /// the timer for the same collection while a different surface is held off.
    pub fn update(&mut self, dt: f32, incoming: SurfaceProfile) {
        if self.remaining <= 0. {
            self.profile = incoming;
            self.remaining = incoming.hold_seconds;
        } else if incoming.key == self.profile.key {
            self.remaining = incoming.hold_seconds;
        }
        self.remaining = if self.remaining > 0. && dt < self.remaining {
            self.remaining - dt
        } else {
            0.
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surface_hold_refreshes_same_collection_and_delays_different_one() {
        let road = SurfaceProfile {
            key: 1,
            tire: TireSurface {
                spin_damping: 1.,
                longitudinal: 1.,
                lateral: 1.,
            },
            hold_seconds: 0.1,
        };
        let grass = SurfaceProfile {
            key: 2,
            hold_seconds: 0.,
            ..road
        };
        let mut state = SurfaceState::new(road);
        state.update(0.01, road);
        state.update(0.02, grass);
        assert_eq!(state.profile.key, 1);
        state.update(0.02, road);
        assert!((state.remaining - 0.08).abs() < 1e-6);
        state.update(0.11, grass);
        assert_eq!(state.profile.key, 1);
        state.update(0.01, grass);
        assert_eq!(state.profile.key, 2);
    }
    #[test]
    fn residency_does_not_require_contact_and_materials_survive_sector_views() {
        use crate::{CollisionWorld, Triangle};
        use glam::Vec3;
        let surface = SurfaceProfile {
            key: 0x19db2f1e,
            tire: TireSurface {
                spin_damping: 1.,
                longitudinal: 1.,
                lateral: 1.,
            },
            hold_seconds: 0.,
        };
        let mut world = CollisionWorld::from_collision_surfaces(
            vec![(
                Triangle::new(Vec3::ZERO, Vec3::new(5., 0., 0.), Vec3::new(0., 0., 5.)),
                Some(surface),
            )],
            vec![],
        )
        .unwrap();
        world
            .set_residency_bounds(Vec3::splat(-10.), Vec3::splat(10.))
            .unwrap();
        let world = CollisionWorld::from_sectors(vec![std::sync::Arc::new(world)]).unwrap();
        assert!(world.resident_at(Vec3::new(-5., 100., -5.)));
        assert!(world
            .ground_contact(Vec3::new(-5., 100., -5.), 1., 750.)
            .is_none());
        assert!(!world.resident_at(Vec3::new(11., 0., 0.)));
        let (_, material) = world
            .ground_contact_with_surface(Vec3::new(1., 1., 1.), 0., 2.)
            .unwrap();
        assert_eq!(material.unwrap().key, surface.key);
    }
    #[test]
    fn original_wheel_geometry_does_not_change_camera_obstructions() {
        use crate::{CollisionWorld, Triangle};
        use glam::Vec3;
        let floor = Triangle::new(Vec3::ZERO, Vec3::new(5., 0., 0.), Vec3::new(0., 0., 5.));
        let raised = Triangle::new(
            floor.a + Vec3::Y * 5.,
            floor.b + Vec3::Y * 5.,
            floor.c + Vec3::Y * 5.,
        );
        let original = CollisionWorld::from_surfaces(vec![floor], vec![floor]).unwrap();
        let updated =
            CollisionWorld::from_collision_surfaces(vec![(raised, None)], vec![floor]).unwrap();
        let start = Vec3::new(1., 10., 1.);
        let end = Vec3::new(1., -1., 1.);
        assert_eq!(
            original.segment_hit(start, end, 0.),
            updated.segment_hit(start, end, 0.)
        );
        assert_eq!(updated.ground_height(start, 0., 20.), Some(5.));
    }
}
