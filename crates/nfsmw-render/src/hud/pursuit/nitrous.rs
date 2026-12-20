//! Segmented reservoir following the lower arc of the installed tachometer.
use super::*;

const SEGMENTS: usize = 20;
pub(crate) const MAX_QUADS: usize = SEGMENTS * 2 + 6;

pub(crate) fn draw(
    [x, y]: [f32; 2],
    fraction: f32,
    font: &PursuitFont,
    texture: usize,
    mut emit: impl FnMut(&HudElement),
) {
    let mut canvas = Canvas {
        font,
        texture,
        emit: &mut emit,
        scale: 1.,
        w: 640.,
        h: 480.,
    };
    let count = fraction.clamp(0., 1.) * SEGMENTS as f32;
    let point = |i: f32, r: f32| {
        let (sin, cos) = ((i / SEGMENTS as f32 - 0.5) * 120.).to_radians().sin_cos();
        [x + r * sin, y + r * cos]
    };
    let arc = |a, b, r0, r1| [point(a, r0), point(b, r0), point(b, r1), point(a, r1)];
    for i in 0..SEGMENTS {
        let a = i as f32;
        canvas.poly(arc(a, a + 1., 68., 76.), INK);
        let fill = (count - a).clamp(0., 1.);
        if fill > 0. {
            let color = if fraction < 0.2 { GOLD } else { ICE };
            canvas.poly(arc(a + 0.1, a + 0.1 + 0.8 * fill, 69.5, 74.5), color);
        }
    }
    canvas.text(x, y + 54., CENTER, 7., 26., ICE, "NOS");
}

#[test]
fn reservoir_draws_partial_segments_and_clamps_to_capacity() {
    let count = |charge| {
        let mut n = 0;
        draw([540., 380.], charge, &PursuitFont::new(1), 0, |e| {
            assert!(e.positions.iter().all(|p| (0.0..480.).contains(&p[1])));
            n += 1;
        });
        n
    };
    assert_eq!(count(-0.1), SEGMENTS);
    assert_eq!(count(0.51), SEGMENTS + 11);
    assert_eq!(count(1.1), SEGMENTS * 2);
}
