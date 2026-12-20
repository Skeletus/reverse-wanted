//! Stopped, successful free-roam pursuit. All artwork and layout values
//! come from the selected installation at HUD load time.
use super::*;
use nfsmw_formats::feng;

type Text = ([f32; 2], f32, Color);

#[derive(Debug, Clone, Default)]
pub struct OutcomeAssets {
    layers: Vec<(usize, feng::Object, feng::Script)>,
    pub badge: Option<HudElement>,
    pub title: (String, Text),
    pub rows: Vec<(String, Text, Text)>,
    pub totals: [String; 3],
    pub busted_stamp: Option<usize>,
    pub evaded_stamp: Option<usize>,
}

impl OutcomeAssets {
    pub fn add_layer(&mut self, texture: usize, object: feng::Object, entry: feng::Script) {
        self.layers.push((texture, object, entry));
    }

    pub(in crate::hud) fn valid_indices(&self, len: usize) -> bool {
        self.layers.iter().all(|(index, _, _)| *index < len)
            && self.badge.as_ref().is_none_or(|b| b.texture < len)
            && self.busted_stamp.is_none_or(|i| i < len)
            && self.evaded_stamp.is_none_or(|i| i < len)
    }

    /// Keep the full 256 by 64 title, including its transparent margins.
    /// Returning false lets the host draw a normal text heading instead.
    pub(super) fn stamp(
        &self,
        c: &mut Canvas<'_>,
        s: &PursuitState,
        cx: f32,
        y: f32,
        width: f32,
    ) -> bool {
        let selected = match s.phase {
            PursuitPhase::Busted => self.busted_stamp,
            PursuitPhase::Escaped => self.evaded_stamp,
            _ => None,
        };
        let Some(texture) = selected else {
            return false;
        };
        let left = cx - width * 0.5;
        let right = cx + width * 0.5;
        let bottom = y + width * 0.25;
        c.image(
            texture,
            [[left, y], [right, y], [right, bottom], [left, bottom]],
            [1.; 4],
            [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        );
        true
    }

    pub(super) fn draw(&self, c: &mut Canvas<'_>, s: &PursuitState) {
        let age = s.summary_age;
        let dx = (c.w - 640.) * 0.5;
        let dy = (c.h - 480.) * 0.5;
        for (texture, base, entry) in &self.layers {
            let o = entry.sample(age, base);
            let Some([width, height]) = o.image_size else {
                continue;
            };
            let [b, g, r, a] = o.color.map(|v| f32::from(v) / 255.);
            let left = c.w * 0.5 + o.position[0] - width * 0.5;
            let top = c.h * 0.5 + o.position[1] - height * 0.5;
            // The two stripe backgrounds repeat the source 17.5 times.
            // Split tiles for the HUD's clamp sampler. Signed dimensions
            // preserve the four reflected corner marks.
            let repeat = o.scale[0].clamp(1., 18.);
            let v = o.scale[1].clamp(0., 1.);
            for tile in 0..repeat.ceil() as usize {
                let x = left + tile as f32 * width / repeat;
                let u = (repeat - tile as f32).min(1.);
                let end = x + width * u / repeat;
                c.image(
                    *texture,
                    [[x, top], [end, top], [end, top + height], [x, top + height]],
                    [r, g, b, a],
                    [[0., 0.], [u, 0.], [u, v], [0., v]],
                );
            }
        }

        let fade = ((age - 0.4) * 10.).clamp(0., 1.);
        if let Some(badge) = &self.badge {
            c.image(
                badge.texture,
                badge.positions.map(|[x, y]| [x + dx, y + dy]),
                alpha(badge.color, fade),
                badge.uv,
            );
        }
        let write =
            |c: &mut Canvas<'_>, ([x, y], height, color): Text, anchor, limit, text: &str| {
                c.text(
                    x + dx,
                    y + dy + height * 0.32,
                    anchor,
                    height,
                    limit,
                    alpha(color, fade),
                    text,
                );
            };
        write(c, self.title.1, LEFT, 410., &self.title.0);
        let values = [
            super::live::timer(s.display_time.unwrap_or(s.elapsed)),
            number(s.damaged),
            number(s.disabled),
            number(s.spikes_dodged),
            number(s.roadblocks),
            number(s.cost_to_state),
            number(s.infractions),
            number(s.bounty),
            number(s.milestones),
        ];
        for ((label, left, right), value) in self.rows.iter().zip(values) {
            write(c, *left, LEFT, 325., label);
            write(c, *right, RIGHT, 165., &value);
        }

        // Use the spare space and the controller strip for the local ledger.
        // The driver remains in control throughout the timed summary.
        if !s.objective.is_empty() {
            c.text(
                c.w * 0.5,
                dy + 366.,
                CENTER,
                10.,
                480.,
                alpha(IVORY, fade),
                s.objective,
            );
        }
        let [bounty, reward, cash] = &self.totals;
        for (x, alignment, label, value) in [
            (60., LEFT, bounty, number(s.total_bounty)),
            (320., CENTER, reward, format!("+${}", number(s.reward))),
            (580., RIGHT, cash, format!("${}", number(s.cash))),
        ] {
            c.text(
                dx + x,
                dy + 400.,
                alignment,
                9.5,
                155.,
                alpha(GOLD, fade),
                label,
            );
            c.text(
                dx + x,
                dy + 426.,
                alignment,
                11.5,
                155.,
                alpha(IVORY, fade),
                &value,
            );
        }
    }
}
