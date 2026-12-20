//! Primitives for the pursuit instruments. All authored in logical HUD units.
use super::*;

pub(super) struct Canvas<'a> {
    pub texture: usize,
    pub font: &'a PursuitFont,
    pub scale: f32,
    pub emit: &'a mut dyn FnMut(&HudElement),
    pub w: f32,
    pub h: f32,
}

pub(super) const LEFT: f32 = 0.;
pub(super) const CENTER: f32 = 0.5;
pub(super) const RIGHT: f32 = 1.;

// Single-channel masks for the result screen bloom and brush stroke.
// The white corner also provides a solid sample for untextured geometry.
pub(crate) fn atlas() -> Texture {
    let mut pixels = vec![255; 256 * 128 * 4];
    let mut seed = 43_u32;
    for y in 0..128 {
        let mut noise = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as f32 / 65535.
        };
        let edge = noise().powi(3) * 0.16;
        for x in 0..256 {
            let u = x as f32 / 255.;
            let a = if y < 64 {
                let r = (2. * u - 1.).powi(2) + (y as f32 / 31.5 - 1.).powi(2);
                (1. - r).max(0.).powi(4)
            } else if y < 96 {
                let strong = (u.min(1. - u) - edge) * 22.;
                strong.clamp(0., 1.) * (0.88 + 0.12 * noise())
            } else {
                1.
            };
            pixels[(y * 256 + x) * 4 + 3] = (255. * a) as u8;
        }
    }
    Texture {
        width: 256,
        height: 128,
        rgba: pixels.into(),
    }
}

fn corners(x: f32, y: f32, w: f32, h: f32, lean: f32) -> [[f32; 2]; 4] {
    [
        [x + lean, y],
        [x + w + lean, y],
        [x + w - lean, y + h],
        [x - lean, y + h],
    ]
}

impl Canvas<'_> {
    pub fn image(
        &mut self,
        texture: usize,
        positions: [[f32; 2]; 4],
        color: Color,
        uv: [[f32; 2]; 4],
    ) {
        if color[3] <= 0. {
            return;
        }
        (self.emit)(&HudElement {
            texture,
            positions: positions.map(|p| p.map(|v| v * self.scale)),
            color,
            uv,
            binding: HudBinding::Static,
        });
    }
    pub fn poly(&mut self, p: [[f32; 2]; 4], c: Color) {
        self.image(self.texture, p, c, [[1., 1.]; 4]);
    }
    pub fn band(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        if w > 0. && h > 0. {
            self.poly(corners(x, y, w, h, h * 0.135), c);
        }
    }
    pub fn stripe(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.image(
            self.texture,
            corners(x, y, w, h, h * 0.13),
            c,
            corners(0., 65. / 128., 1., 30. / 128., 0.),
        );
    }
    pub fn glow(&mut self, cx: f32, cy: f32, w: f32, h: f32, c: Color) {
        self.image(
            self.texture,
            corners(cx - w * 0.5, cy - h * 0.5, w, h, 0.),
            c,
            corners(0., 0., 1., 63. / 128., 0.),
        );
    }
    // Height denotes cap height. The project body font has a 14px cap,
    // 4px ascender padding, separate advances and signed side bearings.
    pub fn text(
        &mut self,
        x: f32,
        y: f32,
        anchor: f32,
        height: f32,
        limit: f32,
        c: Color,
        s: &str,
    ) {
        let bytes = s.as_bytes();
        let len = bytes.len().min(52);
        let glyphs = &bytes[..len];
        let width = glyphs
            .iter()
            .map(|&b| self.font.get(b).advance)
            .sum::<f32>();
        if width == 0. || c[3] <= 0. {
            return;
        }
        let sy = height / 14.;
        let sx = (sy * 0.85).min(limit / width);
        let start = x - width * sx * anchor;
        for shadow in [true, false] {
            let mut pen = start;
            let offset = if shadow { (height * 0.11).max(0.9) } else { 0. };
            let color = if shadow { alpha(SHADOW, c[3]) } else { c };
            for &b in glyphs {
                let g = self.font.get(b);
                if g.size[0] > 0. {
                    let dy = (g.bearing[1] - 4.) * sy;
                    let h = sy * g.size[1];
                    let lean = 0.17;
                    let dx = (height * 0.5 - dy - h * 0.5) * lean;
                    let pos = corners(
                        pen + dx + g.bearing[0] * sx + offset * 0.65,
                        y + dy + offset,
                        g.size[0] * sx,
                        h,
                        h * lean * 0.5,
                    );
                    self.image(self.font.texture, pos, color, g.uv);
                }
                pen += g.advance * sx;
            }
        }
    }
    pub fn ribbon(&mut self, cx: f32, y: f32, w: f32, h: f32, c: Color, s: &str) {
        self.stripe(cx - w * 0.65, y, w * 1.3, h, INK);
        self.text(cx, y + (h - 9.) * 0.45, CENTER, 9., w, c, s);
    }
    pub fn strike(&mut self, x: f32, y: f32, r: f32, c: Color) {
        for sign in [-1., 1.] {
            let dx = sign * r;
            self.poly(
                [
                    [x - dx - 1., y - r],
                    [x - dx + 1.5, y - r],
                    [x + dx + 1., y + r],
                    [x + dx - 1.5, y + r],
                ],
                c,
            );
        }
    }
}
