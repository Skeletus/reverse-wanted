//! HUD_SingleRace Heat widget. FEng stores color channels in BGRA order.
//! The two meter halves rotate their secondary UVs, not the quads.
use super::{HudElement, HudState};
use glam::{Mat2, Vec2};

pub(super) const MAX_QUADS: usize = 2 + 2 + 3 + 2;
const UNMASKED: [[f32; 3]; 4] = [[0.; 3]; 4];

#[derive(Clone, Debug)]
pub struct HeatAssets {
    pub mask: usize,
    pub backing: [HudElement; 2],
    pub meters: [HudElement; 2],
    pub flame: HudElement,
    pub arrow: HudElement,
    pub glow: HudElement,
    /// Each level stores the authored shadow followed by its foreground.
    pub labels: Vec<[HudElement; 2]>,
}

impl HeatAssets {
    pub(super) fn elements(&self) -> impl Iterator<Item = &HudElement> {
        self.backing
            .iter()
            .chain(&self.meters)
            .chain([&self.flame, &self.arrow, &self.glow])
            .chain(self.labels.iter().flatten())
    }
}

// 0x5666a0 -> 0x514fb0 writes the secondary transform at attribute +0x8c.
fn mask_angles(fraction: f32) -> [f32; 2] {
    [fraction.min(0.5), (fraction - 0.5).max(0.)].map(|part| 175. - part * 350.)
}

fn mask_uv(element: &HudElement, degrees: f32) -> [[f32; 3]; 4] {
    // Rotate the lookup in the inverse direction to the visible mask.
    let rotation = Mat2::from_angle(-degrees.to_radians());
    let center = Vec2::splat(0.5);
    element.uv.map(|uv| {
        let p = center + rotation * (Vec2::from(uv) - center);
        [p.x, p.y, 3.]
    })
}

fn scaled(element: &HudElement, amount: Vec2, offset: Vec2) -> HudElement {
    let mut e = element.clone();
    let center = (Vec2::from(e.positions[0]) + Vec2::from(e.positions[2])) * 0.5;
    e.positions = e
        .positions
        .map(|p| (center + (Vec2::from(p) - center) * amount + offset).to_array());
    e
}

#[derive(Default)]
pub(super) struct Animation {
    previous: Option<f32>,
    previous_time: f32,
    warning_start: f32,
    promotion: Option<f32>,
}

impl Animation {
    pub(super) fn draw(
        &mut self,
        assets: &HeatAssets,
        state: HudState,
        mut emit: impl FnMut(&HudElement, [[f32; 3]; 4]),
    ) {
        let Some(heat) = state.heat.filter(|h| h.is_finite() && *h >= 0.) else {
            self.previous = None;
            return;
        };
        let now = if state.time_seconds.is_finite() {
            state.time_seconds
        } else {
            0.
        };
        let fraction = heat.fract();
        let warning = fraction > 0.75;
        let previous = self.previous.filter(|_| now >= self.previous_time);
        if previous.is_none_or(|old| old.fract() <= 0.75 || old.trunc() != heat.trunc()) {
            self.warning_start = now;
        }
        if previous.is_none_or(|old| old.trunc() != heat.trunc()) || fraction >= 0.5 {
            self.promotion = previous
                .filter(|old| old.trunc() < heat.trunc() && fraction < 0.5)
                .map(|_| now);
        }
        self.previous = Some(heat);
        self.previous_time = now;

        for e in &assets.backing {
            emit(e, UNMASKED);
        }
        // FEng scripts DA600155 and 03826A28 use a 360 ms pulse.
        let elapsed = (now - self.warning_start) * 1000.;
        let phase = if warning {
            1. - (elapsed % 360. / 180. - 1.).abs()
        } else {
            0.
        };
        for (meter, angle) in assets.meters.iter().zip(mask_angles(fraction)) {
            let mut e = scaled(meter, Vec2::splat(1. + phase * 0.05), Vec2::ZERO);
            e.color[1] += 60. / 255. * phase;
            e.color[2] += 140. / 255. * phase;
            emit(&e, mask_uv(meter, angle));
        }

        let mut tint = assets.meters[0].color;
        if heat == 0. {
            tint = [1., 1., 1., 60. / 255.];
        } else if warning {
            tint[1] += 40. / 255. * phase;
            tint[2] += 70. / 255. * phase;
            tint[3] = (220. + 35. * phase) / 255.;
        }
        for source in [&assets.flame, &assets.arrow] {
            let mut e = source.clone();
            e.color = tint;
            emit(&e, UNMASKED);
        }
        if warning {
            // The glow uses its own 380 ms cycle with a peak at 180 ms.
            let t = elapsed % 380.;
            let intensity = (t / 180.).min((380. - t) / 200.);
            let size = Vec2::ONE - Vec2::new(14. / 45., 11. / 42.) * (1. - intensity);
            let mut glow = scaled(&assets.glow, size, Vec2::new(0., 4. * (1. - intensity)));
            glow.color[3] = intensity * 200. / 255.;
            emit(&glow, [[0., 0., 4.]; 4]);
        }

        if let Some(labels) = (heat as usize)
            .checked_sub(1)
            .and_then(|i| assets.labels.get(i))
        {
            // The 41E1FEDC script grows and lifts the label on a new tier.
            let zoom = self.promotion.map_or(0., |start| {
                let t = (now - start) * 1000.;
                (t.min(2400. - t) / 300.).clamp(0., 1.)
            });
            let pivot = Vec2::from(labels[1].positions[0]);
            for source in labels {
                let mut label = source.clone();
                for p in &mut label.positions {
                    let delta = (Vec2::from(*p) - pivot) * 0.5 + Vec2::new(37.75, -18.5);
                    *p = (Vec2::from(*p) + zoom * delta).to_array();
                }
                label.color[1] *= (195. + 60. * zoom) / 255.;
                label.color[2] *= (115. + 140. * zoom) / 255.;
                emit(&label, UNMASKED);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::HudBinding;

    fn fixture() -> HeatAssets {
        let quad = |texture| HudElement {
            texture,
            binding: HudBinding::Static,
            color: [1., 195. / 255., 115. / 255., 1.],
            positions: [[0., 0.], [10., 0.], [10., 10.], [0., 10.]],
            uv: [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        };
        HeatAssets {
            mask: 9,
            backing: [quad(0), quad(0)],
            meters: [quad(1), quad(1)],
            flame: quad(2),
            arrow: quad(3),
            glow: quad(4),
            labels: vec![[quad(5), quad(5)], [quad(6), quad(6)]],
        }
    }

    #[test]
    fn native_mask_split_and_direction() {
        assert_eq!(mask_angles(0.), [175., 175.]);
        assert_eq!(mask_angles(0.25), [87.5, 175.]);
        assert_eq!(mask_angles(0.5), [0., 175.]);
        assert_eq!(mask_angles(0.75), [0., 87.5]);
        assert_eq!(mask_angles(1.), [0., 0.]);
        let quad = &fixture().meters[0];
        let uv = mask_uv(quad, 87.5);
        // The upper-right part of the texture fills first. Negative authored
        // height maps this into the clockwise sweep starting by the flame.
        assert!(uv[0][1] > 0.5 && uv[1][1] < 0.5);
        assert!(uv.iter().all(|p| p[2] == 3.));
    }

    #[test]
    fn visibility_warning_promotion_and_reset() {
        let mut animation = Animation::default();
        let assets = fixture();
        let mut frame = |heat, time_seconds| {
            let mut quads = Vec::new();
            animation.draw(
                &assets,
                HudState {
                    heat,
                    time_seconds,
                    ..Default::default()
                },
                |e, _| quads.push(e.clone()),
            );
            assert!(quads.len() <= MAX_QUADS);
            quads
        };
        for heat in [None, Some(f32::NAN), Some(-1.)] {
            assert!(frame(heat, 0.).is_empty());
        }
        assert_eq!(frame(Some(0.5), 0.).len(), 6);
        assert_eq!(frame(Some(1.75), 1.).len(), 8);
        let warning = frame(Some(1.76), 2.);
        assert_eq!(warning.len(), MAX_QUADS);
        assert_eq!(warning[6].texture, 4);
        assert_eq!(warning[8].texture, 5);
        assert!(frame(Some(1.99), 2.18)[6].color[3] > 0.75);
        let promoted = frame(Some(2.), 3.);
        assert_eq!(promoted.len(), 8);
        assert_eq!(promoted[7].texture, 6);
        assert_eq!(frame(Some(2.), 3.5)[7].positions[0], [37.75, -18.5]);
        assert_eq!(frame(Some(2.), 5.5)[7].positions[0], [0., 0.]);
        assert_eq!(frame(Some(2.), 0.)[7].positions[0], [0., 0.]);
    }
}
