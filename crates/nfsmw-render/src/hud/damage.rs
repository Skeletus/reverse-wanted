//! Free-roam pursuit condition, centered between the two original HUD corners.
use super::{HudBinding, HudElement, HudState, Texture};

pub(super) const MAX_QUADS: usize = 4;
const WIDTH: usize = 48;
const HEIGHT: usize = 18;

// Two fixed captions and a white texel for the gauge. Keep them independent
// of the installed speedometer font, which only supplies numbers and gears.
pub(super) fn texture() -> Texture {
    let a = [14, 17, 17, 31, 17, 17, 17];
    let c = [15, 16, 16, 16, 16, 16, 15];
    let d = [30, 17, 17, 17, 17, 17, 30];
    let e = [31, 16, 16, 30, 16, 16, 31];
    let g = [15, 16, 16, 23, 17, 17, 15];
    let k = [17, 18, 20, 24, 20, 18, 17];
    let m = [17, 27, 21, 21, 17, 17, 17];
    let r = [30, 17, 17, 30, 20, 18, 17];
    let w = [17, 17, 17, 21, 21, 21, 10];
    let mut pixels = vec![255; WIDTH * HEIGHT * 4];
    for alpha in pixels.iter_mut().skip(3).step_by(4) {
        *alpha = 0;
    }
    for (line, word) in [[d, a, m, a, g, e, [0; 7]], [w, r, e, c, k, e, d]]
        .iter()
        .enumerate()
    {
        for (i, letter) in word.iter().enumerate() {
            for (y, bits) in letter.iter().enumerate() {
                for x in 0..5 {
                    if bits & (16 >> x) != 0 {
                        let index = (line * 9 + y + 1) * WIDTH + i * 6 + x + 1;
                        pixels[index * 4 + 3] = 255;
                    }
                }
            }
        }
    }
    *pixels.last_mut().unwrap() = 255;
    Texture {
        width: WIDTH as u32,
        height: HEIGHT as u32,
        rgba: pixels.into(),
    }
}

pub(super) fn draw(
    state: HudState,
    viewport: [f32; 2],
    texture: usize,
    mut emit: impl FnMut(&HudElement),
) {
    let Some(damage) = state.police_damage.filter(|n| n.is_finite() && *n > 0.) else {
        return;
    };
    let wrecked = damage >= 1.;
    let cx = viewport[0] * 0.5;
    let cy = viewport[1] - 26.;
    let solid = [[1., 1.]; 4];
    let mut quad = |x: f32, half_height: f32, width: f32, color, uv| {
        let left = cx + x;
        let right = left + width;
        let skew = half_height * 0.28;
        emit(&HudElement {
            texture,
            positions: [
                [left + skew, cy - half_height],
                [right + skew, cy - half_height],
                [right - skew, cy + half_height],
                [left - skew, cy + half_height],
            ],
            color,
            uv,
            binding: HudBinding::Static,
        });
    };
    let red = [0.95, 0.18, 0.09, 0.96];
    let amber = [1., 0.69, 0.22, 1.];
    let accent = if damage >= 0.7 { red } else { amber };
    quad(-58., 8., 116., [0.05, 0.05, 0.05, 0.85], solid);
    if wrecked {
        quad(-56., 6., 112., [0.72, 0.05, 0.02, 0.94], solid);
    } else {
        quad(-14., 3., 66., [0.32, 0.30, 0.28, 1.], solid);
        quad(-14., 3., (66. * damage).max(1.), accent, solid);
    }
    let (x, width, top) = if wrecked {
        (-20.5, 41., 10.)
    } else {
        (-52., 35., 1.)
    };
    let uv = [
        [1., top],
        [1. + width, top],
        [1. + width, top + 7.],
        [1., top + 7.],
    ]
    .map(|[u, v]| [u / WIDTH as f32, v / HEIGHT as f32]);
    quad(x, 3.5, width, [1.; 4], uv);
}

#[test]
fn condition_gauge_is_hidden_until_hit_and_replaced_on_wreck() {
    let frame = |police_damage| {
        let mut elements = Vec::new();
        let state = HudState {
            police_damage,
            ..Default::default()
        };
        draw(state, [854., 480.], 7, |e| elements.push(e.clone()));
        assert!(elements.len() <= MAX_QUADS);
        elements
    };
    for hidden in [None, Some(0.), Some(-1.), Some(f32::NAN)] {
        assert!(frame(hidden).is_empty());
    }
    let hit = frame(Some(0.5));
    assert_eq!(hit.len(), 4);
    let fill = hit[2].positions;
    assert_eq!(fill[1][0] - fill[0][0], 33.);
    let wreck = frame(Some(1.));
    assert_eq!(wreck.len(), 3);
    assert!(wreck[2].uv[0][1] > 0.5);
}
