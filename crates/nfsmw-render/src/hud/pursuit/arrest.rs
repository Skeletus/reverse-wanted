//! In-game arrest camera. The installed FEng package supplies the frame,
//! mirrored TV mask, scanner lines, recording indicator and noise tracks.
use super::*;
use nfsmw_formats::{feng, language};
use std::collections::BTreeMap;

const MAX_NODES: usize = 64;
const INIT: u32 = 0x0017_44b3;
const FLASH: u32 = 0x02c8_56ed;

#[derive(Clone, Debug, Default)]
pub struct ArrestAssets {
    layers: Vec<Layer>,
}

#[derive(Clone, Debug)]
struct Layer {
    base: feng::Object,
    parent: Option<usize>,
    script: Option<feng::Script>,
    texture: Option<usize>,
    label: String,
    tiled: bool,
}

#[derive(Clone, Copy)]
struct Pose {
    center: [f32; 2],
    scale: [f32; 2],
    color: Color,
    size: [f32; 2],
    offset: [f32; 2],
    repeat: [f32; 2],
}

impl Pose {
    const ROOT: Self = Self {
        center: [320., 240.],
        scale: [1.; 2],
        color: [1.; 4],
        size: [0.; 2],
        offset: [0.; 2],
        repeat: [1.; 2],
    };

    // The camera's hierarchy is axis-aligned through the arrest transition.
    // Negative dimensions and parent scale mirror the mask and the brackets.
    fn child(self, o: &feng::Object) -> Self {
        let [b, g, r, a] = o.color;
        let [_, u, v] = o.image_extra.unwrap_or_default();
        let image = o.image_size.is_some();
        Self {
            center: std::array::from_fn(|i| self.center[i] + self.scale[i] * o.position[i]),
            scale: std::array::from_fn(|i| self.scale[i] * if image { 1. } else { o.scale[i] }),
            color: std::array::from_fn(|i| self.color[i] * f32::from([r, g, b, a][i]) / 255.),
            size: o.image_size.unwrap_or_default(),
            offset: [u, v],
            repeat: [o.scale[0], o.scale[1]],
        }
    }
}

impl ArrestAssets {
    pub const NOISE_REPEAT: usize = 8;

    pub fn load(
        layout: &[u8],
        indices: &BTreeMap<u32, usize>,
        language: &[u8],
    ) -> crate::Result<Self> {
        let package = feng::parse(layout)?;
        if package.objects.is_empty() || package.objects.len() > MAX_NODES {
            return Err("invalid arrest camera layer count".into());
        }
        let mut layers = Vec::new();
        let mut positions = BTreeMap::new();
        for o in package.objects {
            // The scrolling St sample specifies a fixed suspect and offense.
            // This slot has no language entry and no active telemetry binding.
            if o.id == 975593 {
                continue;
            }
            let parent = o
                .parent
                .map(|id| {
                    positions
                        .get(&id)
                        .copied()
                        .ok_or("missing arrest camera parent")
                })
                .transpose()?;
            if positions.insert(o.id, layers.len()).is_some() {
                return Err("duplicate arrest camera object".into());
            }
            let name = package.resources.get(o.resource).map(String::as_str);
            let texture = if o.kind == 1 {
                let key = match name {
                    Some("Noise_Tile.tga") => 0xa404_248a,
                    Some("BasePoly.tga") => 0xc6af_dd7e,
                    Some("TV_Mask.tga") => 0x2558_3114,
                    Some("Corner_Crosshair.tga") => 0x475a_90f5,
                    Some("Circle_Glow_Light.tga") => 0xb25c_0ba0,
                    Some("BasePoly_Add.tga") => 0x2e73_a206,
                    _ => return Err("unknown arrest camera texture".into()),
                };
                Some(*indices.get(&key).ok_or("missing arrest camera texture")?)
            } else {
                None
            };
            let label = if o.kind == 2 {
                language::ascii_label(language, o.string_key.ok_or("missing camera text key")?)?
            } else {
                String::new()
            };
            let scripts = feng::scripts(layout, &o)?;
            // INIT chains into the installed loops. Trigger the camera's FLASH
            // message once when entering the arrest view.
            let next = if o.id == 977094 {
                Some(FLASH)
            } else {
                scripts
                    .iter()
                    .find(|s| s.hash == INIT)
                    .and_then(|s| s.next_hash)
            };
            let script = scripts.into_iter().find(|s| Some(s.hash) == next);
            layers.push(Layer {
                base: o,
                parent,
                texture,
                label,
                script,
                tiled: name == Some("Noise_Tile.tga"),
            });
        }
        Ok(Self { layers })
    }

    pub fn valid_indices(&self, len: usize) -> bool {
        self.layers
            .iter()
            .filter_map(|l| l.texture)
            .all(|i| i < len)
    }

    pub(super) fn draw(&self, c: &mut Canvas, age: f32) {
        let mut poses = [Pose::ROOT; MAX_NODES];
        for (i, layer) in self.layers.iter().enumerate() {
            let parent = layer.parent.map_or(Pose::ROOT, |p| poses[p]);
            poses[i] = match &layer.script {
                Some(s) => parent.child(&s.sample(age, &layer.base)),
                None => parent.child(&layer.base),
            };
        }
        // The authored order is foreground first.
        for (layer, pose) in self.layers.iter().zip(poses).rev() {
            if pose.color[3] <= 0. {
                continue;
            }
            let [x, y] = [pose.center[0] * c.w / 640., pose.center[1] * c.h / 480.];
            let [sx, sy] = pose.scale;
            if let Some(texture) = layer.texture {
                let [w, h] = pose.size;
                // Keep the corner marks and REC glow square on wide displays.
                let width = w * sx * if w.abs() <= 32. { 1. } else { c.w / 640. };
                let height = h * sy * c.h / 480.;
                let bounds = [x - width * 0.5, y - height * 0.5, width, height];
                if layer.tiled {
                    noise(c, texture, bounds, pose);
                } else {
                    c.image(texture, rect(bounds), pose.color, rect([0., 0., 1., 1.]));
                }
            } else if !layer.label.is_empty() {
                let flags = layer.base.text_alignment.unwrap_or_default();
                let anchor = if flags & 1 != 0 {
                    CENTER
                } else if flags & 2 != 0 {
                    RIGHT
                } else {
                    LEFT
                };
                let letters = layer.label.bytes().take(48);
                let width = letters.clone().map(|b| c.font.get(b).advance).sum::<f32>() * sx;
                let mut pen = x - width * anchor;
                for b in letters {
                    let glyph = c.font.get(b);
                    let [dx, dy] = glyph.bearing;
                    let [gw, gh] = glyph.size;
                    if gw > 0. && gh > 0. {
                        let quad = rect([pen + dx * sx, y + dy * sy, gw * sx, gh * sy]);
                        c.image(c.font.texture, quad, pose.color, glyph.uv);
                    }
                    pen += glyph.advance * sx;
                }
            }
        }
    }
}

fn rect([x, y, w, h]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
}

// Both If=3 textures wrap in U and V. Split the animated UV spans over
// blocks of the source tile, leaving one period for the fractional phase.
fn noise(c: &mut Canvas, texture: usize, [x, y, w, h]: [f32; 4], pose: Pose) {
    let n = ArrestAssets::NOISE_REPEAT as f32;
    let [u, v] = pose.offset.map(|p| p.rem_euclid(1.) / n);
    let [rx, ry] = pose.repeat;
    if !(0.0 < rx && rx <= 28. && 0.0 < ry && ry <= 63.) {
        return;
    }
    let step = n - 1.;
    for row in 0..(ry / step).ceil() as u32 {
        let top = row as f32 * step;
        let dv = (ry - top).min(step);
        for col in 0..(rx / step).ceil() as u32 {
            let left = col as f32 * step;
            let du = (rx - left).min(step);
            let quad = rect([
                x + left * w / rx,
                y + top * h / ry,
                du * w / rx,
                dv * h / ry,
            ]);
            c.image(texture, quad, pose.color, rect([u, v, du / n, dv / n]));
        }
    }
}
