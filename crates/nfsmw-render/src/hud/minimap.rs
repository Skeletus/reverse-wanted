use super::HudElement;
use glam::{Mat2, Vec2};

const SLOTS: usize = 8;
const SITE_SLOTS: usize = 3;
const SITE_QUADS: usize = SITE_SLOTS * 3;
const RIVALS: usize = 3;
const ROUTE_DOTS: usize = 24;
const PURSUIT_QUADS: usize = SLOTS + 3 + 4;
pub(super) const MAX_QUADS: usize = PURSUIT_QUADS + SITE_QUADS + RIVALS + ROUTE_DOTS;
#[derive(Clone, Copy, Debug, Default)]
pub struct MapCar {
    pub xz: [f32; 2],
    pub yaw: f32,
    pub lights: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MapState {
    pub player: MapCar,
    pub police: [Option<MapCar>; SLOTS],
    pub rivals: [Option<MapCar>; RIVALS],
    pub course: [Option<[f32; 2]>; ROUTE_DOTS],
    pub air: Option<MapCar>,
    pub roadblock: Option<[f32; 2]>,
    pub breakers: [Option<[f32; 2]>; SITE_SLOTS],
    pub hiding_spots: [Option<[f32; 2]>; SITE_SLOTS],
    pub safehouses: [Option<[f32; 2]>; SITE_SLOTS],
    pub spikes: bool,
    pub rotor_angle: f32,
    pub flash: u8,
}

#[derive(Clone, Debug)]
pub struct SupportIcons {
    pub helicopter: HudElement,
    pub rotor: HudElement,
    pub sight: HudElement,
    pub roadblock: HudElement,
}
#[derive(Clone, Debug)]
pub struct MapAssets {
    pub origin: [f32; 2],
    pub span: f32,
    pub atlas: usize,
    pub mask: usize,
    pub backing: HudElement,
    pub player: HudElement,
    pub cop: HudElement,
    /// HUD_SingleRace templates in breaker, hiding spot, safehouse order.
    pub landmarks: [Option<HudElement>; 3],
    pub support: Option<SupportIcons>,
    pub dynamic_zoom: bool,
}
const SIDE: f32 = 1024.;
fn center(e: &HudElement) -> Vec2 {
    (Vec2::from(e.positions[0]) + Vec2::from(e.positions[2])) * 0.5
}

impl MapAssets {
    /// TrackInfo uses native (Z,-X). Runtime already swaps native X and Z.
    pub fn world_uv(&self, xz: [f32; 2]) -> Vec2 {
        Vec2::new(xz[0] - self.origin[0], self.origin[1] + xz[1]) / self.span + Vec2::Y
    }

    pub(super) fn draw(
        &self,
        state: MapState,
        speed: f32,
        mut emit: impl FnMut(&HudElement, [[f32; 3]; 4]),
    ) {
        let car = state.player;
        let pos = Vec2::from(car.xz);
        if !pos.is_finite() || !car.yaw.is_finite() {
            return;
        }
        let uv = self.world_uv(car.xz);
        let pivot = center(&self.backing);
        let diameter = (self.backing.positions[2][1] - self.backing.positions[0][1]).abs();
        // 0x59dc84 clamps the stock scale to 1. The optional speed mode
        // enlarges the low speed view and converges to stock at 100 m/s.
        let zoom = if self.dynamic_zoom && speed.is_finite() {
            1. + 0.5 * (1. - speed.abs().min(100.) / 100.)
        } else {
            1.
        };
        let rotation = Mat2::from_angle(car.yaw);
        emit(&self.backing, [[0.; 3]; 4]);
        let mut roads = self.backing.clone();
        roads.texture = self.atlas;
        roads.color = [1.; 4];
        roads.uv = roads.positions.map(|p| {
            (uv + rotation.transpose() * (Vec2::from(p) - pivot) / (SIDE * zoom)).to_array()
        });
        let mask = |e: &HudElement, mode| {
            e.positions.map(|p| {
                let d = (Vec2::from(p) - pivot) / diameter + Vec2::splat(0.5);
                [d.x, d.y, mode]
            })
        };
        emit(&roads, mask(&roads, 1.));
        let project = |xz: [f32; 2]| rotation * (Vec2::from(xz) - pos) * (zoom / self.span);
        let place = |xz: [f32; 2]| {
            let delta = project(xz);
            let distance = delta.length();
            (distance < 0.23).then(|| {
                let alpha = ((0.23 - distance) / 0.105).min(1.);
                (pivot + delta.clamp_length_max(0.06) * SIDE, alpha)
            })
        };
        let transform = |source: &HudElement, at: Vec2, yaw: f32| {
            let anchor = center(source);
            let heading = Mat2::from_angle(yaw);
            let mut icon = source.clone();
            icon.positions = source
                .positions
                .map(|p| (at + heading * (Vec2::from(p) - anchor)).to_array());
            icon
        };
        // Fixed locations follow the road atlas all the way to the player.
        // Clip at the map edge and draw moving units above them.
        let locations = [state.breakers, state.hiding_spots, state.safehouses];
        for (source, points) in self.landmarks.iter().zip(locations) {
            let Some(source) = source else { continue };
            for xz in points.into_iter().flatten() {
                let offset = project(xz) * SIDE;
                if offset.length_squared() <= (diameter * 0.5).powi(2) {
                    let icon = transform(source, pivot + offset, 0.);
                    emit(&icon, mask(&icon, 2.));
                }
            }
        }
        for xz in state.course.into_iter().flatten() {
            let d = project(xz) * SIDE;
            if d.length_squared() < (diameter * 0.5).powi(2) {
                let at = pivot + d;
                let mut dot = transform(&self.player, at, 0.);
                dot.positions = dot.positions.map(|p| at.lerp(Vec2::from(p), 0.21).to_array());
                dot.color = [1., 0.80, 0.25, 1.];
                emit(&dot, mask(&dot, 2.));
            }
        }
        for rival in state.rivals.into_iter().flatten() {
            if let Some((at, alpha)) = place(rival.xz) {
                let mut icon = transform(&self.player, at, car.yaw - rival.yaw);
                icon.positions = icon.positions.map(|p| at.lerp(Vec2::from(p), 0.8).to_array());
                icon.color = [1., 0.32, 0.15, alpha];
                emit(&icon, mask(&icon, 2.));
            }
        }
        let cops = state.police.map(|slot| {
            let unit = slot.filter(|c| c.yaw.is_finite())?;
            Some((unit, place(unit.xz)?))
        });
        let block = state.roadblock.and_then(place);
        let air = state
            .air
            .filter(|a| a.yaw.is_finite())
            .and_then(|a| Some((a, place(a.xz)?, self.support.as_ref()?)));
        let aircraft = air.map(|(_, (at, _), _)| {
            // Separate the airborne glyph from the car and the roadblock
            // without moving the ground fix used for its sight overlay.
            let bearing = (at - pivot).try_normalize().unwrap_or(Vec2::NEG_Y);
            let mut radius = at.distance(pivot).max(18.);
            if let Some((site, _)) = block {
                let along = (site - pivot).dot(bearing);
                let across = (site - pivot).perp_dot(bearing);
                let gap = (16. * 16. - across * across).max(0.).sqrt();
                if (radius - along).abs() < gap {
                    radius = if along - gap >= 18. && radius < along {
                        along - gap
                    } else {
                        along + gap
                    };
                }
            }
            pivot + bearing * radius.min(0.4 * diameter)
        });
        if let Some((a, (at, alpha), icons)) = air.filter(|(a, _, _)| a.lights) {
            let mut sight = transform(&icons.sight, at, car.yaw - a.yaw);
            sight.color[3] *= alpha;
            emit(&sight, mask(&sight, 2.));
        }
        for (cop, (target, alpha)) in cops.into_iter().flatten() {
            let mut icon = transform(&self.cop, target, car.yaw - cop.yaw);
            // 0x579e00, packed ARGB. Slots without active lights stay gray.
            let rgb = match (cop.lights, state.flash) {
                (true, 0..=2) => [0, 0, 255],
                (true, 4..=6) => [160, 0, 0],
                _ => [204; 3],
            };
            icon.color = [
                rgb[0] as f32 / 255.,
                rgb[1] as f32 / 255.,
                rgb[2] as f32 / 255.,
                alpha,
            ];
            emit(&icon, mask(&icon, 2.));
        }
        if let (Some(icons), Some((at, alpha))) = (&self.support, block) {
            let mut icon = transform(&icons.roadblock, at, 0.);
            icon.color = if state.spikes {
                [1., 0.54, 0.16, alpha]
            } else {
                [1., 1., 1., alpha]
            };
            emit(&icon, mask(&icon, 2.));
        }
        if let Some(((a, (_, alpha), icons), at)) = air.zip(aircraft) {
            let angle = car.yaw - a.yaw;
            let spin = if state.rotor_angle.is_finite() {
                state.rotor_angle
            } else {
                0.
            };
            for (source, yaw) in [(&icons.helicopter, angle), (&icons.rotor, angle + spin)] {
                let mut icon = transform(source, at, yaw);
                icon.color[3] *= alpha;
                emit(&icon, mask(&icon, 2.));
            }
        }
        emit(&self.player, [[0.; 3]; 4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::HudBinding;

    fn fixture() -> MapAssets {
        let element = HudElement {
            texture: 0,
            binding: HudBinding::Static,
            color: [1.; 4],
            positions: [[-8., -8.], [8., -8.], [8., 8.], [-8., 8.]],
            uv: [[0.; 2]; 4],
        };
        MapAssets {
            origin: [-20., -50.],
            span: 1024.,
            atlas: 1,
            mask: 2,
            backing: element.clone(),
            player: element.clone(),
            landmarks: std::array::from_fn(|i| {
                Some(HudElement {
                    texture: 9 + i,
                    color: [0.1, 0.3, 0.7, 0.8],
                    uv: [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
                    ..element.clone()
                })
            }),
            cop: element,
            support: None,
            dynamic_zoom: true,
        }
    }

    #[test]
    fn player_and_police_share_map_rotation_and_zoom() {
        let map = fixture();
        let mut frame = MapState::default();
        frame.player.xz = [40., -250.];
        assert_eq!(map.world_uv(frame.player.xz) * SIDE, Vec2::new(60., 724.));
        for yaw in [0., std::f32::consts::FRAC_PI_2, -1.37, 3.12] {
            frame.player.yaw = yaw;
            let ahead = Vec2::new(-yaw.sin(), -yaw.cos());
            let point = Vec2::from(frame.player.xz) + ahead * 4.;
            frame.police[0] = Some(MapCar {
                xz: point.to_array(),
                yaw,
                lights: true,
            });
            for (speed, zoom) in [(0., 1.5), (-50., 1.25), (100., 1.)] {
                let mut quads = Vec::new();
                map.draw(frame, speed, |e, _| quads.push(e.clone()));
                let roads = &quads[1];
                let icon = &quads[2];
                let expected = Vec2::new(0., -4. * zoom);
                assert!(center(icon).distance(expected) < 0.001);
                assert_eq!(icon.positions[0][0], icon.positions[3][0]);
                let top = (Vec2::from(roads.uv[0]) + Vec2::from(roads.uv[1])) * 0.5;
                let bottom = (Vec2::from(roads.uv[2]) + Vec2::from(roads.uv[3])) * 0.5;
                let uv = top.lerp(bottom, (8. + expected.y) / 16.);
                assert!(uv.distance(map.world_uv(point.to_array())) < 0.00001);
            }
        }
    }

    #[test]
    fn helicopter_sight_and_block_use_independent_slots() {
        let mut map = fixture();
        let icon = |texture| HudElement {
            texture,
            ..map.cop.clone()
        };
        map.support = Some(SupportIcons {
            helicopter: icon(5),
            rotor: icon(6),
            sight: icon(7),
            roadblock: icon(8),
        });
        let mut frame = MapState {
            air: Some(MapCar {
                xz: [4., -4.],
                lights: true,
                ..Default::default()
            }),
            police: [Some(MapCar::default()); SLOTS],
            roadblock: Some([0., -12.]),
            spikes: true,
            ..Default::default()
        };
        let mut icons = Vec::new();
        map.draw(frame, 100., |e, _| icons.push(e.clone()));
        assert_eq!(icons.len(), PURSUIT_QUADS);
        assert_eq!(icons[2].texture, 7);
        assert_eq!(center(&icons[2]), Vec2::new(4., -4.));
        assert_eq!(center(&icons[SLOTS + 3]), Vec2::new(0., -12.));
        assert!(icons[SLOTS + 3].color[1] < 1.);
        map.backing.positions = [[-68., -68.], [68., -68.], [68., 68.], [-68., 68.]];
        frame.air.as_mut().unwrap().xz = [0., -12.];
        icons.clear();
        map.draw(frame, 100., |e, _| icons.push(e.clone()));
        let body = center(&icons[SLOTS + 4]);
        assert_eq!(body, center(&icons[SLOTS + 5]));
        assert!(body.distance(center(&icons[SLOTS + 3])) >= 16.);
        assert_eq!(center(&icons[2]), Vec2::new(0., -12.));
        // The full race overlay must leave the same pursuit slots available.
        frame.rivals.fill(Some(MapCar::default()));
        frame.course.fill(Some([0., -6.]));
        icons.clear();
        map.draw(frame, 100., |e, _| icons.push(e.clone()));
        assert_eq!(icons.len(), MAX_QUADS - SITE_QUADS);
        for texture in [5, 6, 7, 8] {
            assert_eq!(icons.iter().filter(|i| i.texture == texture).count(), 1);
        }
        frame.air.as_mut().unwrap().lights = false;
        map.draw(frame, 100., |e, _| assert_ne!(e.texture, 7));
    }

    #[test]
    fn landmark_budget_is_bounded_and_player_stays_on_top() {
        let mut map = fixture();
        map.backing.positions = [[-68., -68.], [68., -68.], [68., 68.], [-68., 68.]];
        let sites = |first: usize| {
            std::array::from_fn(|i| {
                let point = Vec2::from_angle((first + i) as f32 * std::f32::consts::TAU / 9.) * 47.;
                Some(point.to_array())
            })
        };
        let frame = MapState {
            breakers: sites(0),
            hiding_spots: sites(3),
            safehouses: sites(6),
            ..Default::default()
        };
        let mut quads = Vec::new();
        map.draw(frame, 100., |e, _| quads.push(e.texture));
        assert_eq!(quads.len(), 3 + SITE_QUADS);
        for icon in map.landmarks.iter().flatten() {
            assert_eq!(
                quads.iter().filter(|&&t| t == icon.texture).count(),
                SITE_SLOTS
            );
        }
        assert_eq!(quads.last(), Some(&map.player.texture));
    }

    #[test]
    fn landmarks_stay_on_their_road_texels_while_driving_turning_and_zooming() {
        let mut map = fixture();
        map.span = 2048.;
        map.backing.positions = [[31., 311.], [167., 311.], [167., 447.], [31., 447.]];
        let sites = [[400., -520.], [405., -531.], [416., -580.]];
        let mut frame = MapState::default();
        frame.breakers[0] = Some(sites[0]);
        frame.hiding_spots[0] = Some(sites[1]);
        frame.safehouses[0] = Some(sites[2]);
        for (xz, yaw, speed) in [
            ([400., -520.], 0., 0.),
            ([396., -496.], -0.65, 55.),
            ([410., -447.], 3.12, 100.),
        ] {
            frame.player.xz = xz;
            frame.player.yaw = yaw;
            let mut quads = Vec::new();
            map.draw(frame, speed, |e, _| quads.push(e.clone()));
            assert_eq!(quads.len(), 3 + sites.len());
            let roads = &quads[1];
            let [tl, tr, _, bl] = roads.uv.map(Vec2::from);
            for (kind, xz) in sites.into_iter().enumerate() {
                let icon = &quads[2 + kind];
                assert_eq!(icon.texture, map.landmarks[kind].as_ref().unwrap().texture);
                // Interpolate the atlas UV under the actual emitted icon's center.
                let t = (center(icon) - Vec2::from(roads.positions[0])) / 136.;
                let uv = tl + (tr - tl) * t.x + (bl - tl) * t.y;
                assert!(uv.distance(map.world_uv(xz)) < 0.00001);
            }
        }
    }

    #[test]
    fn landmarks_draw_beneath_units_and_skip_off_map_locations() {
        let mut map = fixture();
        map.backing.positions = [[-68., -68.], [68., -68.], [68., 68.], [-68., 68.]];
        map.support = Some(SupportIcons {
            helicopter: map.cop.clone(),
            rotor: map.cop.clone(),
            sight: map.cop.clone(),
            roadblock: map.cop.clone(),
        });
        let frame = MapState {
            police: [Some(MapCar {
                xz: [30., 0.],
                ..Default::default()
            }); SLOTS],
            roadblock: Some([-31., 0.]),
            air: Some(MapCar {
                xz: [0., 35.],
                ..Default::default()
            }),
            breakers: [Some([30., 1.]), Some([-33., 0.]), Some([0., 35.])],
            hiding_spots: [Some([1., 2.]), Some([0., -2.]), Some([1., -1.])],
            safehouses: [Some([-180., 180.]), Some([100., 100.]), Some([150., 0.])],
            ..Default::default()
        };
        let mut quads = Vec::new();
        map.draw(frame, 100., |e, mask| {
            if e.texture >= 9 {
                for [x, y, mode] in mask {
                    assert_eq!(mode, 2.);
                    assert!(Vec2::new(x - 0.5, y - 0.5).length() < 0.49);
                }
            }
            quads.push(e.texture);
        });
        assert_eq!(&quads[2..8], &[9, 9, 9, 10, 10, 10]);
        assert!(quads[8..].iter().all(|&texture| texture < 9));
    }

    #[test]
    fn missing_landmark_does_not_mask_a_valid_neighbor_at_the_edge() {
        let mut map = fixture();
        map.backing.positions = [[-68., -68.], [68., -68.], [68., 68.], [-68., 68.]];
        map.landmarks[0] = None;
        let mut frame = MapState::default();
        frame.player.yaw = std::f32::consts::FRAC_PI_2;
        frame.breakers[0] = Some([60., 0.]);
        frame.hiding_spots[0] = Some([64., 0.]);
        let mut sites = Vec::new();
        map.draw(frame, 100., |e, _| {
            if e.texture >= 9 {
                sites.push(e.clone());
            }
        });
        assert_eq!(sites.len(), 1);
        let icon = &sites[0];
        let source = map.landmarks[1].as_ref().unwrap();
        assert_eq!(icon.texture, source.texture);
        assert_eq!(icon.uv, source.uv);
        assert_eq!(icon.color, source.color);
        assert!(center(icon).distance(Vec2::new(0., 64.)) < 0.001);
        assert_eq!(icon.positions[0][0], icon.positions[3][0]);
    }

    #[test]
    fn police_edge_fade_and_flash() {
        let map = fixture();
        let mut frame = MapState::default();
        for (i, d) in [0.04, 0.18, 0.24].into_iter().enumerate() {
            frame.police[i] = Some(MapCar {
                xz: [d * SIDE, 0.],
                yaw: std::f32::consts::FRAC_PI_2,
                lights: true,
            });
        }
        for (tick, rgb) in [
            (0, [0., 0., 1.]),
            (3, [0.8; 3]),
            (4, [160. / 255., 0., 0.]),
            (8, [0.8; 3]),
        ] {
            frame.flash = tick;
            let mut icons = Vec::new();
            map.draw(frame, 100., |e, m| {
                if m[0][2] == 2. {
                    icons.push(e.clone())
                }
            });
            assert_eq!(icons.len(), 2);
            assert_eq!(icons[0].color[..3], rgb);
            assert_eq!(icons[0].color[3], 1.);
            assert!(icons[0].positions[0][0] < center(&icons[0]).x);
            assert!((center(&icons[1]).x - 0.06 * SIDE).abs() < 0.001);
            assert!((0.4..0.5).contains(&icons[1].color[3]));
        }
    }
}
