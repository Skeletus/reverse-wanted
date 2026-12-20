//! Installed HUD_SingleRace controllers. IDs and offsets are documented in
//! docs/rockport-engine/PURSUIT-HUD-SOURCES.md. The artwork stays on disk in
//! the selected game installation and is bound by FEng resource request.
use super::*;
use glam::{Mat3, Quat, Vec2};
use nfsmw_formats::{feng, language};
use std::collections::BTreeMap;

const APPEAR: u32 = 0x5079c8f8;
const LEAVE: u32 = 0x033113ac;
const ALERT: u32 = 0x026ded57;
const ACTIVE: u32 = 0x4f90cf9b;
const PULSE: u32 = 0x03826a28;
const SHOW: u32 = 0x001ca7c0;
const CHASE: u32 = 1010305;
const COOL: u32 = 1028320;
const POLICE: u32 = 1011156;
const STATS: u32 = 958430;
const BACKUP: u32 = 1011613;
const RADAR: u32 = 935210;
const LEFT_ROOT: u32 = 958003;
const RIGHT_ROOT: u32 = 957893;
const TICKETS: [[u32; 3]; 4] = [
    [959690, 959627, 1029685],
    [959703, 959704, 1030451],
    [959707, 959708, 1030472],
    [959711, 959712, 1030485],
];
const UNMASKED: [[f32; 3]; 4] = [[0.; 3]; 4];

#[derive(Clone, Debug)]
struct Widget {
    base: feng::Object,
    texture: Option<usize>,
    scripts: Vec<feng::Script>,
    label: String,
}

#[derive(Debug, Clone, Default)]
pub struct PursuitAssets {
    objects: BTreeMap<u32, Widget>,
    radar_mask: Option<usize>,
}

fn image_key(name: &str) -> u32 {
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    stem.bytes().fold(u32::MAX, |hash, b| {
        hash.wrapping_mul(33)
            .wrapping_add(u32::from(b.to_ascii_uppercase()))
    })
}

impl PursuitAssets {
    pub fn load(
        layout: &[u8],
        package: &feng::Package,
        indices: &BTreeMap<u32, usize>,
        language: &[u8],
    ) -> crate::Result<Self> {
        let mut objects = BTreeMap::new();
        let index: BTreeMap<_, _> = package.objects.iter().map(|o| (o.id, o)).collect();
        if index.len() != package.objects.len() {
            return Err("duplicate FEng object ID".into());
        }
        // Include only the instruments owned by this controller and their ancestors.
        let roots = [
            STATS, POLICE, CHASE, COOL, RADAR, 968063, 1030654, 956698, 935001, 1114132, 960549,
            959690, 959703, 959707, 959711, 934345, 934527, 933953,
        ];
        for obj in &package.objects {
            let mut o = obj;
            let mut selected = false;
            for _ in 0..32 {
                if roots.contains(&o.id) {
                    selected = true;
                    break;
                }
                let Some(parent) = o.parent else { break };
                o = index.get(&parent).ok_or("missing FEng ancestor")?;
            }
            if !selected {
                continue;
            }
            let mut o = obj;
            for _ in 0..32 {
                if objects.contains_key(&o.id) {
                    break;
                }
                let texture = if matches!(o.kind, 1 | 12) {
                    let name = package
                        .resources
                        .get(o.resource)
                        .ok_or("bad FEng image reference")?;
                    Some(*indices.get(&image_key(name)).ok_or_else(|| {
                        format!("missing pursuit image {name} for object {}", o.id)
                    })?)
                } else {
                    None
                };
                let label = if matches!(
                    o.id,
                    1010309
                        | 1010310
                        | 1011492
                        | 1028323
                        | 1028337
                        | 958789
                        | 959626
                        | 1029632
                        | 1030012
                ) {
                    language::ascii_label(language, o.string_key.ok_or("missing FEng text key")?)?
                } else {
                    String::new()
                };
                objects.insert(
                    o.id,
                    Widget {
                        base: o.clone(),
                        texture,
                        scripts: feng::scripts(layout, o)?,
                        label,
                    },
                );
                let Some(parent) = o.parent else { break };
                o = index.get(&parent).ok_or("missing FEng parent")?;
            }
        }
        for (id, hash) in [
            (CHASE, 0x7b422ba3),
            (COOL, 0x84a226ec),
            (STATS, 0xde89e070),
            (POLICE, 0xe0b1430b),
        ] {
            if objects.get(&id).is_none_or(|o| o.base.hash != hash) {
                return Err(format!("incompatible HUD_SingleRace group {id}").into());
            }
        }
        Ok(Self {
            objects,
            radar_mask: indices.get(&0x6ccd6830).copied(),
        })
    }
    pub(in crate::hud) fn valid_indices(&self, len: usize) -> bool {
        self.objects
            .values()
            .all(|o| o.texture.is_none_or(|i| i < len))
            && self.radar_mask.is_none_or(|i| i < len)
    }
    pub fn object_count(&self) -> usize {
        self.objects.len()
    }
}

pub(super) fn timer(seconds: f32) -> String {
    // speed.exe 0x57aee0 -> 0x6547a0, mode 4 operates on 4000 ticks/s.
    let cs = (seconds.max(0.) * 4000.).round() as u64 / 40;
    let s = cs / 100;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else if s >= 60 {
        format!("{}:{:02}.{:02}", s / 60, s % 60, cs % 100)
    } else {
        format!("{}.{:02}", s, cs % 100)
    }
}

// Five independently sized objects. Retain the asymmetry in the inner
// sections in 0x57aee0, including the short neutral interval at the center.
fn meter_fractions(p: f32) -> [f32; 5] {
    let p = p.clamp(-1., 1.);
    let left = if p > 0.1 { (2. * p - 0.1).min(0.9) } else { 0. };
    let right = if p < -0.5 {
        1.
    } else if p < -0.1 {
        -2. * p - 0.1
    } else {
        0.
    };
    [
        (2. * p - 1.).max(0.),
        left,
        1.,
        right,
        (-2. * p - 1.).max(0.),
    ]
}

type Emit<'a> = dyn FnMut(&HudElement, [[f32; 3]; 4], Option<usize>) + 'a;

struct View<'a> {
    assets: &'a PursuitAssets,
    font: &'a PursuitFont,
    emit: &'a mut Emit<'a>,
    sampled: &'a mut Vec<feng::Object>,
    width: f32,
    scale: f32,
}

fn matrix(o: &feng::Object) -> Mat3 {
    let mut m = Mat3::from_quat(Quat::from_array(o.rotation));
    if o.image_size.is_none() {
        m.x_axis *= o.scale[0];
        m.y_axis *= o.scale[1];
    }
    m.x_axis.z = 0.;
    m.y_axis.z = 0.;
    m.z_axis = glam::vec3(o.position[0], o.position[1], 1.);
    m
}

impl View<'_> {
    fn play(&mut self, id: u32, hash: u32, t: f32) {
        let Some(w) = self.assets.objects.get(&id) else {
            return;
        };
        let Some(mut script) = w.scripts.iter().find(|s| s.hash == hash) else {
            return;
        };
        let mut time = t;
        // Short script chains include a leave animation after ticket rows.
        for _ in 0..4 {
            let length = script.duration_ms as f32 / 1000.;
            if script.looping || time < length {
                break;
            }
            let Some(next) = script
                .next_hash
                .and_then(|n| w.scripts.iter().find(|s| s.hash == n))
            else {
                break;
            };
            time -= length;
            script = next;
        }
        self.sampled.push(script.sample(time, &w.base));
    }

    fn object(&self, id: u32) -> Option<&feng::Object> {
        self.sampled
            .iter()
            .rev()
            .find(|o| o.id == id)
            .or_else(|| self.assets.objects.get(&id).map(|w| &w.base))
    }

    fn transform(&self, id: u32) -> Option<(Mat3, Color)> {
        let mut o = self.object(id)?;
        let mut world = Mat3::IDENTITY;
        let mut color = [1.; 4];
        for _ in 0..32 {
            world = matrix(o) * world;
            let [b, g, r, a] = o.color;
            for (c, v) in color.iter_mut().zip([r, g, b, a]) {
                *c *= f32::from(v) / 255.;
            }
            if color[3] == 0. {
                return None;
            }
            if let Some(parent) = o.parent {
                o = self.object(parent)?;
            } else {
                let x = match o.id {
                    LEFT_ROOT => 320.,
                    RIGHT_ROOT => self.width - 320.,
                    _ => self.width / 2.,
                };
                let anchor = Mat3::from_translation(Vec2::new(x, 240.));
                return Some((
                    Mat3::from_scale(Vec2::splat(self.scale)) * anchor * world,
                    color,
                ));
            }
        }
        None
    }

    fn image(&mut self, id: u32) {
        self.sprite(id, 1., 0., 1.);
    }
    fn images(&mut self, ids: &[u32]) {
        for &id in ids {
            self.image(id);
        }
    }
    fn sprite(&mut self, id: u32, fraction: f32, angle: f32, opacity: f32) {
        if fraction == 0. || opacity <= 0. {
            return;
        }
        let Some((mat, mut color)) = self.transform(id) else {
            return;
        };
        let Some(w) = self.assets.objects.get(&id) else {
            return;
        };
        let Some(texture) = w.texture else {
            return;
        };
        let Some(image) = self.object(id) else {
            return;
        };
        let Some([width, height]) = image.image_size else {
            return;
        };
        let [mut l, mut r] = [-0.5 * width, 0.5 * width];
        // Negative fractions hold the right edge, positive hold the left.
        if fraction < 0. {
            l = r + width * fraction;
        } else {
            r = l + width * fraction;
        }
        let y = height * 0.5;
        let transform = mat * Mat3::from_angle(angle);
        let positions = [[l, -y], [r, -y], [r, y], [l, y]]
            .map(|p| transform.transform_point2(p.into()).to_array());
        let [_, u, v] = image.image_extra.unwrap_or_default();
        let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
            .map(|[x, y]| [u + x * image.scale[0], v + y * image.scale[1]]);
        color[3] *= opacity;
        let mut mask = UNMASKED;
        let mut mask_index = None;
        if matches!(id, 969310 | 969377) {
            mask_index = self.assets.radar_mask;
            if mask_index.is_some() {
                mask = uv.map(|[x, y]| [x, y, 3.]);
            }
        } else if color[0] == 0. && color[1] == 0. && color[2] == 0. {
            mask = [[0., 0., 5.]; 4];
        } else if matches!(id, 934283 | 1000240 | 1031180 | 1031160 | 1010755 | 1028324) {
            mask = [[0., 0., 4.]; 4];
        }
        (self.emit)(
            &HudElement {
                texture,
                positions,
                color,
                uv,
                binding: HudBinding::Static,
            },
            mask,
            mask_index,
        );
    }

    fn label(&mut self, id: u32) {
        if let Some(w) = self.assets.objects.get(&id) {
            self.text(id, &w.label);
        }
    }

    fn text(&mut self, id: u32, value: &str) {
        let Some((mat, color)) = self.transform(id) else {
            return;
        };
        let flags = self.assets.objects[&id]
            .base
            .text_alignment
            .unwrap_or_default();
        let bytes = &value.as_bytes()[..value.len().min(48)];
        let width = bytes.iter().map(|&b| self.font.get(b).advance).sum::<f32>();
        let mut x = if flags & 1 != 0 {
            -width / 2.
        } else if flags & 2 != 0 {
            -width
        } else {
            0.
        };
        let y = if flags & 4 != 0 {
            -11.5
        } else if flags & 8 != 0 {
            -23.
        } else {
            0.
        };
        for &b in bytes {
            let g = self.font.get(b);
            let [w, h] = g.size;
            if w > 0. && h > 0. {
                let left = x + g.bearing[0];
                let top = y + g.bearing[1];
                let positions = [
                    [left, top],
                    [left + w, top],
                    [left + w, top + h],
                    [left, top + h],
                ]
                .map(|p| mat.transform_point2(p.into()).to_array());
                (self.emit)(
                    &HudElement {
                        texture: self.font.texture,
                        positions,
                        color,
                        uv: g.uv,
                        binding: HudBinding::Static,
                    },
                    UNMASKED,
                    None,
                );
            }
            x += g.advance;
        }
    }
}

// The renderer only owns animation start times. All counters and event ages
// come from the fixed-step simulation so a paused frame is repeatable.
#[derive(Default)]
pub(in crate::hud) struct Animation {
    last: Option<PursuitState>,
    last_frame: f32,
    changed: f32,
    hiding_changed: f32,
    count_changed: [f32; 3],
    sampled: Vec<feng::Object>,
}

impl Animation {
    pub(in crate::hud) fn draw(
        &mut self,
        assets: &PursuitAssets,
        font: &PursuitFont,
        hud: &HudState,
        viewport: [f32; 2],
        mut emit: impl FnMut(&HudElement, [[f32; 3]; 4], Option<usize>),
    ) {
        let scale = (viewport[0] / 640.).min(1.);
        if scale <= 0. {
            return;
        }
        self.sampled.clear();
        let mut v = View {
            assets,
            font,
            emit: &mut emit,
            sampled: &mut self.sampled,
            width: viewport[0] / scale,
            scale,
        };
        let Some(s) = hud
            .pursuit
            .filter(|s| matches!(s.phase, PursuitPhase::Chase | PursuitPhase::Cooldown))
        else {
            self.last = None;
            if let Some([range, angle]) = hud.police_radar {
                v.radar(range, angle, hud.time_seconds);
            }
            return;
        };
        let time = s.elapsed;
        let counts = |s: PursuitState| [s.units as u32, s.disabled, s.damaged];
        // A fresh or seeked diagnostic frame has no transition to blend from.
        let previous = self.last.filter(|last| {
            (0.0..0.5).contains(&(time - last.elapsed))
                && (0.0..0.5).contains(&(hud.time_seconds - self.last_frame))
        });
        self.last_frame = hud.time_seconds;
        if let Some(last) = previous {
            if last.phase != s.phase {
                self.changed = time;
            }
            if (last.hiding_rate > 0.) != (s.hiding_rate > 0.) {
                self.hiding_changed = time;
            }
            for (i, start) in self.count_changed.iter_mut().enumerate() {
                if counts(s)[i] != counts(last)[i] {
                    *start = time;
                }
            }
        } else {
            self.changed = 0.;
            self.hiding_changed = 0.;
            self.count_changed = [0.; 3];
        }
        self.last = Some(s);
        let cooling = s.phase == PursuitPhase::Cooldown;
        let since = time - self.changed;
        let incoming = if cooling { COOL } else { CHASE };
        let outgoing = if cooling { CHASE } else { COOL };
        let transitioning = self.changed > 0. && since < 0.30;
        v.play(
            incoming,
            if transitioning { 0x13f51124 } else { APPEAR },
            since,
        );
        if transitioning {
            v.play(outgoing, 0x92975065, since);
        }
        if !cooling || transitioning {
            v.play(POLICE, if cooling { LEAVE } else { APPEAR }, since);
            v.chase(&s);
            v.counts(&s, self.count_changed.map(|t| time - t));
        }
        if cooling || transitioning {
            v.cooldown(&s, time - self.hiding_changed);
        }
        v.stats(&s);
        if !s.authored {
            v.milestones(&s);
            v.infractions(&s);
        }
        v.flashers(&s, hud.police_damage.unwrap_or_default());
    }
}

impl View<'_> {
    fn chase(&mut self, s: &PursuitState) {
        let t = s.elapsed;
        let p = (s.bust.min(0.99) - s.evade).clamp(-1., 1.);
        let [left, a, mid, b, right] = meter_fractions(p);
        self.image(1010306);
        self.image(1010755);
        if p.abs() > 0.5 {
            let (edge, legend) = if p > 0. {
                (1010632, 1010310)
            } else {
                (1010656, 1010309)
            };
            self.play(edge, ALERT, t);
            self.play(legend, ALERT, t);
        }
        self.play(1010714, if p.abs() < 0.1 { PULSE } else { SHOW }, t);
        for (id, amount) in [
            (1010632, -left),
            (1064652, -a),
            (1010714, mid),
            (1064670, b),
            (1010656, right),
        ] {
            self.sprite(id, amount, 0., 1.);
        }
        self.images(&[1011041, 1011064, 1064530, 1011076, 1011094, 1011104]);
        self.label(1010310);
        self.label(1010309);
        if let Some(backup) = s.backup_in.filter(|&n| n > 0.) {
            let (effect, age) = if backup <= 10. {
                (ALERT, 10. - backup)
            } else {
                (APPEAR, t)
            };
            self.play(1011461, effect, age);
            self.play(BACKUP, effect, age);
            self.image(1011461);
            self.label(1011492);
            self.text(1011508, &timer(backup));
        }
    }

    fn cooldown(&mut self, s: &PursuitState, age: f32) {
        self.images(&[1028321, 1028324]);
        self.sprite(1028325, s.cooldown.clamp(0., 1.), 0., 1.);
        self.images(&[1028330, 1028334]);
        self.label(1028323);
        if s.hiding_rate > 0. {
            self.play(1028335, APPEAR, age);
            self.play(1028336, APPEAR, age);
            self.play(1028520, PULSE, age);
            self.images(&[1028335, 1028520]);
            self.label(1028337);
        }
    }

    fn counts(&mut self, s: &PursuitState, ages: [f32; 3]) {
        for (i, (icon, value, glow, count)) in [
            (934416, 934405, 1031180, s.units as u32),
            (958467, 1010245, 1000240, s.disabled),
            (1029056, 1029065, 1031160, s.damaged),
        ]
        .into_iter()
        .enumerate()
        {
            if count > 0 || ages[i] < s.elapsed {
                self.play(icon, ACTIVE, ages[i]);
                self.play(value, ACTIVE, ages[i]);
                if ages[i] < 0.65 {
                    self.play(glow, SHOW, ages[i]);
                    self.sprite(glow, 1., 0., 1. - ages[i] / 0.65);
                }
            }
            self.image(icon);
            self.text(value, &number(count));
        }
        if s.air {
            self.play(1010169, ACTIVE, s.elapsed);
            self.image(958521);
            self.sprite(1010055, 1., s.elapsed * 23., 1.);
        }
    }

    fn stats(&mut self, s: &PursuitState) {
        self.play(STATS, APPEAR, s.elapsed);
        self.play(958788, APPEAR, s.elapsed);
        self.play(934283, PULSE, s.elapsed);
        self.images(&[958245, 958246, 934283, 958252]);
        self.text(958250, &timer(s.display_time.unwrap_or(s.elapsed)));
        if !s.authored {
            self.label(958789);
            self.text(958790, &number(s.bounty));
        }
    }

    fn milestones(&mut self, s: &PursuitState) {
        if s.goal_count == 0 {
            return;
        }
        self.play(1030130, APPEAR, s.elapsed);
        self.play(1030167, APPEAR, s.elapsed);
        self.image(1029724);
        self.label(1030012);
        self.text(
            1030024,
            &s.goal_count.saturating_sub(s.completed_goals).to_string(),
        );
        let options = [
            (
                1029739,
                1029752,
                format!("{} / 60 s", (s.elapsed.floor() as u32).min(60)),
            ),
            (
                1029816,
                1029894,
                format!("${} / 15,000", number(s.cost_to_state.min(15000))),
            ),
            (1029821, 1029899, format!("{} / 2", s.roadblocks.min(2))),
            (1029824, 1029902, format!("{} DODGED", s.spikes_dodged)),
        ];
        let selected = (s.elapsed / 5.) as usize % options.len();
        for (i, (bg, icon, _)) in options.iter().enumerate() {
            let active = i == selected;
            if active {
                self.play(*bg, PULSE, s.elapsed);
            }
            self.image(*bg);
            self.sprite(
                *icon,
                1.,
                0.,
                if active || s.goal_flags & (1 << i) != 0 {
                    1.
                } else {
                    0.42
                },
            );
        }
        self.image(1029910);
        self.text(1030039, &options[selected].2);
    }

    fn infractions(&mut self, s: &PursuitState) {
        if s.last_infraction.is_empty() || s.ticket_age >= 3.0 {
            return;
        }
        let (effect, age) = if s.ticket_age < 2.5 {
            (APPEAR, s.ticket_age)
        } else {
            (LEAVE, s.ticket_age - 2.5)
        };
        for id in [956698, 935001, 959626, 1029632] {
            self.play(id, effect, age);
        }
        self.images(&[934788, 934857, 934779, 934816, 934828, 934836, 956698]);
        self.play(960549, if effect == APPEAR { SHOW } else { 0x16a259 }, age);
        self.text(960549, &s.infractions.to_string());
        self.label(1029632);
        self.label(959626);
        for (i, [group, label, shadow]) in TICKETS.into_iter().enumerate() {
            let (name, t) = if i == 0 {
                (s.last_infraction, s.ticket_age)
            } else {
                s.ticket_lines[i]
            };
            if name.is_empty() || t >= 2.56 {
                continue;
            }
            self.play(group, APPEAR, t);
            self.text(shadow, name);
            self.text(label, name);
        }
    }

    fn flashers(&mut self, s: &PursuitState, damage: f32) {
        let t = s.elapsed;
        let hazard = if s.spikes {
            "SPIKE STRIP"
        } else if s.roadblock {
            "ROADBLOCK"
        } else if s.suv {
            "SUV"
        } else if s.elite {
            "MERIDIAN"
        } else {
            ""
        };
        if !hazard.is_empty() {
            self.play(934345, APPEAR, t);
            self.image(934348);
            self.text(934346, hazard);
            if s.spikes || s.roadblock {
                self.text(
                    934347,
                    &format!(
                        "{} DODGED",
                        if s.spikes {
                            s.spikes_dodged
                        } else {
                            s.roadblocks
                        }
                    ),
                );
            }
        }
        if damage > 0. {
            self.play(934527, APPEAR, t);
            self.image(934530);
            self.text(934528, "DAMAGE");
            self.text(934529, &format!("{:.0}%", damage.clamp(0., 1.) * 100.));
        }
        if s.cost_to_state > 0 {
            self.play(933953, APPEAR, t);
            self.image(933940);
            self.text(923598, "COST TO STATE");
            self.text(923609, &number(s.cost_to_state));
        }
    }

    fn radar(&mut self, distance: f32, angle: f32, time: f32) {
        // Map the free-roam patrol distance to the installed dual LED mask.
        if distance >= 200. || !distance.is_finite() || !angle.is_finite() {
            return;
        }
        let strength = (1. - distance / 200.).clamp(0., 1.);
        self.play(RADAR, APPEAR, time);
        self.image(968063);
        self.sprite(969310, 1., 0., strength);
        self.sprite(969377, 1., 0., strength);
        self.image(934169);
        self.sprite(967423, 1., angle, 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meter_edges_and_signed_center() {
        assert_eq!(meter_fractions(0.), [0., 0., 1., 0., 0.]);
        assert_eq!(meter_fractions(0.1), meter_fractions(-0.1));
        assert_eq!(meter_fractions(0.5), [0., 0.9, 1., 0., 0.]);
        assert_eq!(meter_fractions(-0.5), [0., 0., 1., 0.9, 0.]);
        assert_eq!(meter_fractions(0.75), [0.5, 0.9, 1., 0., 0.]);
        assert_eq!(meter_fractions(-1.), [0., 0., 1., 1., 1.]);
    }
    #[test]
    fn installed_time_format() {
        assert_eq!(timer(0.), "0.00");
        assert_eq!(timer(9.42), "9.42");
        assert_eq!(timer(60.), "1:00.00");
        assert_eq!(timer(3723.), "1:02:03");
        assert_eq!(timer(24.43), "24.43");
    }

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn installed_pursuit_phase_visibility_and_anchors() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let bytes = std::fs::read(root.join("GLOBAL/InGameB.bun")).unwrap();
        let language = std::fs::read(root.join("LANGUAGES/English.bin")).unwrap();
        let name = b"HUD_SingleRace.fng";
        let mut layout = None;
        nfsmw_formats::chunk::walk(&bytes, 16, 100_000, |c, _| {
            if c.id == 0x30203 && c.payload.windows(name.len()).any(|s| s == name) {
                layout = Some(c.payload);
            }
            Ok(())
        })
        .unwrap();
        let layout = layout.unwrap();
        let package = feng::parse(layout).unwrap();
        let indices: BTreeMap<_, _> = package
            .resources
            .iter()
            .enumerate()
            .map(|(i, s)| (image_key(s), i))
            .collect();
        let assets = PursuitAssets::load(layout, &package, &indices, &language).unwrap();
        let mut font = PursuitFont::new(package.resources.len());
        for code in 32..=126 {
            font.insert(code, [1, 1], [12, 14], [1, 4], 13, [128, 128]);
        }
        for width in [640., 854.] {
            let mut animation = Animation::default();
            let mut state = PursuitState {
                phase: PursuitPhase::Chase,
                elapsed: 15.,
                units: 9,
                damaged: 4,
                disabled: 2,
                bounty: 12345,
                goal_count: 7,
                bust: 0.8,
                backup_in: Some(8.),
                last_infraction: INFRACTIONS[3],
                ticket_age: 0.7,
                infractions: 4,
                ticket_lines: [(INFRACTIONS[7], 0.8); 4],
                ..Default::default()
            };
            let mut render = |s: PursuitState| {
                let hud = HudState {
                    time_seconds: s.elapsed,
                    pursuit: Some(s),
                    ..Default::default()
                };
                let mut sprites = Vec::new();
                animation.draw(&assets, &font, &hud, [width, 480.], |e, _, _| {
                    assert!(e.positions.iter().flatten().all(|n| n.is_finite()));
                    sprites.push((e.texture, (e.positions[0][0] + e.positions[2][0]) / 2.));
                });
                assert!(sprites.len() < MAX_QUADS);
                sprites
            };
            let chase = render(state);
            let contains =
                |frame: &[(usize, f32)], key| frame.iter().any(|&(t, _)| t == indices[&key]);
            assert!(contains(&chase, 0x3787231c)); // COPS_ICON
            assert!(contains(&chase, 0x13da8128)); // GENERIC_INFRACTION
            assert!(!contains(&chase, 0xf172b456)); // HIDE_CAR_ICON
            assert!(chase
                .iter()
                .any(|&(t, x)| t == indices[&0xbe8998da] && (x - width * 0.5).abs() < 4.));
            state.phase = PursuitPhase::Cooldown;
            state.hiding_rate = 3.;
            state.cooldown = 0.4;
            state.elapsed += 0.1;
            render(state);
            state.elapsed += 0.4;
            let hiding = render(state);
            assert!(contains(&hiding, 0xf172b456));
            assert!(!contains(&hiding, 0x3787231c));
            state.phase = PursuitPhase::Idle;
            assert!(render(state).is_empty());
        }
    }
}
