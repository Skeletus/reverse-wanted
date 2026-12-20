//! Per-civilian light controls, independent of the camera and particle budget.
use crate::{npc_motion::CivilianDriver, traffic_grounds::EffectPreview};
use glam::Vec3;
use nfsmw_render::{CivilianLights, ParticleBatch, Texture};
use nfsmw_vehicle::{forward, right, CollisionWorld, State};
use std::sync::LazyLock;

pub(crate) const PREVIEW_DURATION: f32 = 1.5;

#[derive(Default)]
pub(crate) struct LightState {
    brake: f32,
    adjacent: bool,
    direction: i8,
    blink_time: f32,
    hold: f32,
    probe_in: f32,
    covered: bool,
    tunnel: f32,
}

fn covered(world: &CollisionWorld, position: Vec3, heading: Vec3) -> bool {
    // Require a bore continuing 16 m along the road. Short spans such as
    // gantries and the overhead faces east of the Highlands portal stay dark.
    let roof = |p| world.segment_hit(p, p + Vec3::Y * 11., 1.6).is_some();
    roof(position) && (roof(position + heading * 16.) || roof(position - heading * 16.))
}

fn turn_direction(yaw: f32, upcoming: Vec3) -> i8 {
    let side = right(yaw).dot(upcoming);
    if forward(yaw).dot(upcoming) < 0.75 && side.abs() > 0.35 {
        side.signum() as i8
    } else {
        0
    }
}

fn blink(direction: i8, time: f32) -> i8 {
    if time.rem_euclid(0.8) < 0.4 {
        direction
    } else {
        0
    }
}

impl LightState {
    pub(crate) fn new(world: &CollisionWorld, state: &State, phase: f32) -> Self {
        let covered = covered(world, state.position, forward(state.yaw));
        Self {
            covered,
            tunnel: if covered { 1. } else { 0. },
            probe_in: 0.15 + phase,
            ..Self::default()
        }
    }

    fn update_cover(
        &mut self,
        world: &CollisionWorld,
        position: Vec3,
        yaw: f32,
        speed: f32,
        dt: f32,
    ) {
        // Stagger roof queries across the fleet, including stationary cars
        // whose surroundings can change when another sector streams in.
        self.probe_in -= dt;
        if self.probe_in <= 0. {
            self.covered = covered(world, position, forward(yaw));
            self.probe_in += if speed.abs() < 0.5 { 0.6 } else { 0.16 };
        }
        self.tunnel = if self.covered {
            (self.tunnel + dt * 4.).min(1.)
        } else {
            (self.tunnel - dt * 2.).max(0.)
        };
    }

    pub(crate) fn advance(
        &mut self,
        world: &CollisionWorld,
        driver: &CivilianDriver,
        state: &State,
        crash: bool,
        dt: f32,
    ) {
        // A tumbling body has no driver updates. Never freeze a stale pedal
        // command or direction indicator on the wreck.
        self.brake = if crash {
            0.
        } else {
            driver.applied.brake.clamp(0., 1.)
        };
        self.update_cover(world, state.position, state.yaw, state.speed, dt);

        let Some(target) = driver
            .target
            .filter(|_| driver.autonomous && !crash && driver.incident <= 0. && state.gear > 0)
        else {
            self.direction = 0;
            self.hold = 0.;
            self.adjacent = false;
            return;
        };
        self.blink_time += dt;
        self.hold = (self.hold - dt).max(0.);
        if driver.adjacent != self.adjacent {
            // Latch the side when the controller chooses the passing lane or
            // returns. Counter-steering to settle in the lane cannot flip it.
            self.adjacent = driver.adjacent;
            let side = (target.point - state.position).dot(right(state.yaw));
            if side.abs() > 0.35 {
                self.indicate(side.signum() as i8, 1.8);
            }
        } else if target.curvature > 0.018 && !self.adjacent {
            // Compare the heading on the intended route with the current
            // heading. Steering corrections on a straight road stay dark.
            let preview = (16. + state.speed * 0.7).clamp(16., 30.);
            let along = driver.route.length() - (target.remaining - preview).max(0.5);
            if let Some((_, yaw)) = driver.route.spawn_at(along) {
                let direction = turn_direction(state.yaw, forward(yaw));
                if direction != 0 {
                    self.indicate(direction, 1.);
                }
            }
        }
        if self.hold == 0. {
            self.direction = 0;
        }
    }

    fn indicate(&mut self, direction: i8, duration: f32) {
        if self.direction != direction {
            self.direction = direction;
            self.blink_time = 0.;
        }
        self.hold = self.hold.max(duration);
    }

    pub(crate) fn lights(
        &self,
        gear: i32,
        damage: f32,
        preview: Option<(EffectPreview, f32)>,
    ) -> CivilianLights {
        let (action, remaining) = preview.unwrap_or_default();
        let signal = match action {
            EffectPreview::SignalLeft => blink(-1, PREVIEW_DURATION - remaining),
            EffectPreview::SignalRight => blink(1, PREVIEW_DURATION - remaining),
            _ => blink(self.direction, self.blink_time),
        };
        CivilianLights {
            brake: if action == EffectPreview::Brake {
                1.
            } else {
                self.brake
            },
            reverse: gear < 0 || action == EffectPreview::Reverse,
            signal,
            damaged_left: damage >= 0.65,
            tunnel: self.tunnel,
        }
    }
}

// Skid marks previously sampled only the center texel of the lamp sprite.
static MARK_TEXTURE: LazyLock<Texture> = LazyLock::new(|| Texture {
    width: 1,
    height: 1,
    rgba: vec![255, 255, 255, 232].into(),
});

pub(crate) struct Mark {
    pub center: Vec3,
    pub side: Vec3,
    pub tangent: Vec3,
    pub length: f32,
    pub time: f32,
}

pub(crate) fn marks<'a>(
    marks: impl Iterator<Item = &'a Mark>,
    eye: Vec3,
    elapsed: f32,
    budget: usize,
) -> Option<ParticleBatch> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for mark in marks
        .filter(|mark| elapsed - mark.time < 12. && mark.center.distance_squared(eye) < 80. * 80.)
        .take(budget)
    {
        let base = vertices.len() as u32;
        let opacity = 0.52 * ((12. - (elapsed - mark.time)) / 3.).clamp(0., 1.);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            vertices.push(nfsmw_render::Vertex {
                position: (mark.center
                    + mark.side * (x * 0.13)
                    + mark.tangent * (y * mark.length * 0.5))
                    .to_array(),
                normal: Vec3::Y.to_array(),
                uv: [0.5, 0.5],
                color: [0.07, 0.07, 0.07, opacity],
            });
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    if vertices.is_empty() {
        return None;
    }
    Some(ParticleBatch {
        texture_key: 0x77c1_1102,
        additive: false,
        mesh: nfsmw_render::Mesh {
            environment: None,
            name: "civilian skid marks".into(),
            vertices,
            indices,
            texture: MARK_TEXTURE.clone(),
            tint: [1.; 4],
            transparent: true,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_vehicle::Triangle;

    #[test]
    #[ignore = "requires installed Rockport sector 749 via NFS_MW_ROOT"]
    fn installed_highlands_tunnel_daylight_override() -> Result<(), Box<dyn std::error::Error>> {
        use rockport_assets::sector::SectorLoader;
        use rockport_world::{ground_world, streaming};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut loader = SectorLoader::new(&root)?;
        let bounds = loader.streaming_inventory()?;
        let (scene, _, _) = loader.load(749)?;
        let surfaces = streaming::surfaces(&scene);
        let world = ground_world::build(
            loader.collision_geometry(749)?,
            bounds.iter().find(|sector| sector.id == 749).unwrap(),
            &std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?,
            surfaces.support,
            surfaces.obstacles,
        )?;

        // Follow the Highlands bore toward the open road past the portal.
        let yaw = -1.99;
        let start = Vec3::new(1713.98, 225.654, -4314.65);
        let on_road = |along| {
            let at: Vec3 = start + forward(yaw) * along;
            let ground = world.ground_height(at, 8., 8.).expect("resident road");
            at.with_y(ground + 1.)
        };
        let inside = on_road(0.);
        let outside = on_road(56.);
        let roof = |p| world.segment_hit(p, p + Vec3::Y * 11., 1.6);
        eprintln!(
            "Highlands 749 inside {inside:?} roof {:?}, outside {outside:?} roof {:?}",
            roof(inside),
            roof(outside)
        );
        assert!(roof(inside).is_some());
        assert_eq!(roof(outside), None);
        let span = on_road(64.);
        assert!(roof(span).is_some());
        assert!(!covered(&world, span, forward(yaw)));
        let mut state = LightState::default();
        for (start_m, end_m, expected) in [(56., 56., 0.), (56., 0., 1.), (0., 56., 0.)] {
            let initial = state.tunnel;
            let mut fading = false;
            // Drive the 56 m at 14 m/s and allow the staggered probe and
            // fade to settle for one second at the end of the approach.
            for tick in 0..=600 {
                let position = on_road(start_m + (end_m - start_m) * tick.min(480) as f32 / 480.);
                let speed = if tick < 480 {
                    (end_m - start_m) / 4.
                } else {
                    0.
                };
                state.update_cover(&world, position, yaw, speed, nfsmw_vehicle::FIXED_DT);
                fading |= state.tunnel > 0. && state.tunnel < 1.;
            }
            assert_eq!(state.lights(1, 0., None).tunnel, expected);
            assert_eq!(fading, initial != expected);
        }
        Ok(())
    }

    #[test]
    fn continuous_ceiling_excludes_road_signs_and_high_roofs() {
        let world = |length: f32, height: f32| {
            let p = |x, z| Vec3::new(x, height, z);
            CollisionWorld::new(vec![
                Triangle::new(p(-5., -length), p(5., -length), p(5., length)),
                Triangle::new(p(5., length), p(-5., length), p(-5., -length)),
            ])
            .unwrap()
        };
        let car = Vec3::new(1., 1., 0.);
        assert!(covered(&world(20., 6.), car, Vec3::NEG_Z));
        assert!(!covered(&world(2., 6.), car, Vec3::NEG_Z));
        assert!(!covered(&world(16., 18.), car, Vec3::NEG_Z));
    }

    #[test]
    fn turns_are_relative_to_the_car_and_gentle_bends_do_not_flash() {
        for yaw in [0., 1., -2.8] {
            assert_eq!(turn_direction(yaw, forward(yaw + 1.3)), -1);
            assert_eq!(turn_direction(yaw, forward(yaw - 1.3)), 1);
            assert_eq!(turn_direction(yaw, forward(yaw + 0.3)), 0);
        }
    }

    #[test]
    fn previews_start_lit_and_leave_driver_state_intact() {
        let mut state = LightState {
            brake: 0.43,
            tunnel: 0.7,
            ..LightState::default()
        };
        state.indicate(-1, 1.8);
        state.blink_time = 0.5;
        state.indicate(-1, 1.8);
        let live = state.lights(-1, 0.65, None);
        assert_eq!(live.signal, 0);
        assert_eq!(live.brake, 0.43);
        assert!(live.reverse && live.damaged_left);
        assert_eq!(live.tunnel, 0.7);
        let preview = |time| {
            state.lights(
                -1,
                0.65,
                Some((EffectPreview::SignalRight, PREVIEW_DURATION - time)),
            )
        };
        assert_eq!(preview(0.).signal, 1);
        assert_eq!(preview(0.5).signal, 0);
        assert_eq!(preview(0.85).signal, 1);
        assert_eq!(state.lights(-1, 0.65, None), live);
        state.indicate(1, 1.8);
        assert_eq!(state.lights(1, 0., None).signal, 1);
    }
}
