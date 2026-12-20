//! Chase gauges, scanner captions and results driven by a simulation snapshot.
use super::{HudBinding, HudElement, HudState, Texture};
mod arrest;
mod art;
mod live;
mod outcome;
pub use arrest::ArrestAssets;
pub(super) use live::Animation;
pub use live::PursuitAssets;
pub use outcome::OutcomeAssets;
mod results;
pub(crate) mod race;
pub(crate) mod nitrous;
pub(super) use art::atlas;
use art::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PursuitPhase {
    #[default]
    Idle,
    Chase,
    Cooldown,
    Escaped,
    Busted,
    Wrecked,
    Impounded,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PursuitState {
    pub phase: PursuitPhase,
    pub elapsed: f32,
    pub summary_age: f32,
    pub display_time: Option<f32>,
    pub damaged: u32,
    pub ticket_lines: [(&'static str, f32); 4],
    pub completed_goals: u32,
    pub goal_count: u32,
    pub goal_flags: u8,
    pub ticket_age: f32,
    pub authored: bool,
    pub heat: u8,
    pub units: usize,
    pub bust: f32,
    pub evade: f32,
    pub cooldown: f32,
    pub hiding_rate: f32,
    pub backup_in: Option<f32>,
    pub air: bool,
    pub spikes: bool,
    pub roadblock: bool,
    pub suv: bool,
    pub elite: bool,
    pub caption: &'static str,
    pub infraction_bits: u8,
    pub bounty: u32,
    pub cost_to_state: u32,
    pub disabled: u32,
    pub roadblocks: u32,
    pub spikes_dodged: u32,
    pub infractions: u32,
    pub last_infraction: &'static str,
    pub milestones: u32,
    pub objective: &'static str,
    pub total_bounty: u64,
    pub cash: i64,
    pub reward: u32,
    pub fine: u32,
    pub strikes: u8,
    pub release_in: u32,
    pub release_fee: i64,
    pub save_error: bool,
}

/// In the order used by the career's ticket bitset.
pub const INFRACTIONS: [&str; 8] = [
    "Excessive speeding",
    "Speeding",
    "Reckless driving",
    "Police collision",
    "Hit and run",
    "Property damage",
    "Resisting arrest",
    "Driving on sidewalk",
];

// Bounded by two quads per character, eight possible tickets, 52 radio
// characters and the fixed number of gauge segments and emblems.
pub(super) const MAX_QUADS: usize = 1280;

type Color = [f32; 4];
const IVORY: Color = [1., 0.98, 0.90, 1.];
const SILVER: Color = [0.77, 0.82, 0.85, 1.];
const GOLD: Color = [1., 0.77, 0.38, 1.];
const RED: Color = [1., 0.32, 0.21, 1.];
const GREEN: Color = [0.60, 0.95, 0.42, 1.];
const ICE: Color = [0.36, 0.85, 1., 1.];
const INK: Color = [0.041, 0.052, 0.06, 0.91];
const SHADOW: Color = [0.01, 0.015, 0.02, 0.9];
fn alpha(mut c: Color, a: f32) -> Color {
    c[3] *= a;
    c
}

#[derive(Default, Clone, Copy, Debug)]
struct Glyph {
    size: [f32; 2],
    bearing: [f32; 2],
    advance: f32,
    uv: [[f32; 2]; 4],
}

#[derive(Clone, Debug)]
pub struct PursuitFont {
    pub(super) texture: usize,
    glyphs: [Glyph; 95],
}

impl PursuitFont {
    pub fn new(texture: usize) -> Self {
        Self {
            texture,
            glyphs: [Glyph::default(); 95],
        }
    }
    pub fn insert(
        &mut self,
        code: u8,
        position: [u16; 2],
        size: [u8; 2],
        bearing: [i16; 2],
        advance: u16,
        atlas: [u32; 2],
    ) {
        if !(32..=126).contains(&code) {
            return;
        }
        let [x, y] = position.map(f32::from);
        let [w, h] = size.map(f32::from);
        self.glyphs[(code - 32) as usize] = Glyph {
            size: [w, h],
            bearing: bearing.map(f32::from),
            advance: advance as f32,
            uv: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
                .map(|[u, v]| [u / atlas[0] as f32, v / atlas[1] as f32]),
        };
    }
    fn get(&self, c: u8) -> Glyph {
        self.glyphs[(c.clamp(32, 126) - 32) as usize]
    }
}

fn number(n: impl Into<i128>) -> String {
    let n = n.into();
    let mut label = n.to_string();
    let mut end = label.len();
    while end > 3 + usize::from(n < 0) {
        end -= 3;
        label.insert(end, ',');
    }
    label
}

impl PursuitState {
    pub(super) fn draw(
        &self,
        hud: &HudState,
        viewport: [f32; 2],
        font: &PursuitFont,
        outcome: &OutcomeAssets,
        arrest: &ArrestAssets,
        texture: usize,
        mut emit: impl FnMut(&HudElement),
    ) {
        // Preserve the corners on wide screens and keep the entire instrument
        // cluster on screen when the editor viewport is narrower than 4:3.
        let scale = (viewport[0] / 640.).min(1.);
        let [w, h] = viewport.map(|v| v / scale);
        let mut canvas = Canvas {
            texture,
            font,
            scale,
            emit: &mut emit,
            w,
            h,
        };
        match self.phase {
            PursuitPhase::Chase | PursuitPhase::Cooldown => {
                // Keep the local scanner captions below the native meter.
                if !self.caption.is_empty() && !self.save_error {
                    canvas.text(
                        w * 0.5,
                        h - 15.,
                        CENTER,
                        8.,
                        (w - 334.).min(305.),
                        IVORY,
                        self.caption,
                    );
                }
            }
            PursuitPhase::Busted if self.summary_age < 1.6 && self.release_in == 0 => {
                arrest.draw(&mut canvas, self.summary_age)
            }
            PursuitPhase::Idle => {}
            _ => self.results(&mut canvas, hud, outcome),
        }
        if self.save_error {
            canvas.ribbon(w / 2., h - 15., 190., 15., RED, "CAREER SAVE UNAVAILABLE");
        }
    }
}

impl PursuitState {
    fn radio(&self, c: &mut Canvas, y: f32, time: f32) {
        if self.caption.is_empty() {
            return;
        }
        let width = (self.caption.len() as f32 * 5.6 + 43.).min(c.w - 334.);
        let cx = c.w * 0.5;
        c.stripe(
            cx - width * 0.62,
            y - 4.,
            width * 1.24,
            21.,
            alpha(INK, 0.94),
        );
        let x = cx - width * 0.5;
        for i in 0..7 {
            let h = 3. + (time * 15. + i as f32 * 1.19).sin().abs() * 8.;
            c.band(x + i as f32 * 2.5, y + 6. - h * 0.5, 1.5, h, ICE);
        }
        c.text(
            cx + 10.,
            y + 0.5,
            CENTER,
            10.,
            width - 24.,
            IVORY,
            self.caption,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> PursuitFont {
        let mut font = PursuitFont::new(1);
        for code in 32..=126 {
            font.insert(code, [1, 1], [12, 14], [1, 4], 13, [128, 128]);
        }
        font
    }

    #[test]
    fn formats_career_totals() {
        assert_eq!(number(-125_000), "-125,000");
        assert_eq!(number(u64::MAX), "18,446,744,073,709,551,615");
    }

    #[test]
    fn full_results_yield_to_driving_in_either_direction() {
        let mut s = PursuitState::default();
        for phase in [
            PursuitPhase::Busted,
            PursuitPhase::Wrecked,
            PursuitPhase::Escaped,
        ] {
            s.phase = phase;
            assert!(s.full_result(0.));
            assert!(!s.full_result(3.));
            assert!(!s.full_result(-3.));
        }
        s.phase = PursuitPhase::Busted;
        s.release_in = 30;
        assert!(s.full_result(10.));
        s.phase = PursuitPhase::Impounded;
        assert!(!s.full_result(0.));
    }

    #[test]
    fn idle_is_silent_but_reports_persistence_errors() {
        let mut s = PursuitState::default();
        let mut count = 0;
        let mut render = |s: &PursuitState| {
            s.draw(
                &HudState::default(),
                [640., 480.],
                &font(),
                &OutcomeAssets::default(),
                &ArrestAssets::default(),
                2,
                |_| count += 1,
            );
            count
        };
        assert_eq!(render(&s), 0);
        s.save_error = true;
        assert!(render(&s) > 0);
    }

    #[test]
    fn all_layouts_fit_the_vertex_budget_and_keep_text_on_screen() {
        use PursuitPhase::*;
        for w in [480., 640., 854., 1120.] {
            for phase in [Escaped, Busted, Wrecked, Impounded] {
                for (speed_mps, release_in) in [(0., 30), (52., 0)] {
                    let hud = HudState {
                        speed_mps,
                        police_damage: Some(1.),
                        ..Default::default()
                    };
                    let s = PursuitState {
                        phase,
                        summary_age: 2.,
                        release_in,
                        bust: 1.,
                        evade: 1.,
                        cooldown: 1.,
                        hiding_rate: 9.,
                        units: 12,
                        spikes: true,
                        suv: true,
                        air: true,
                        elite: true,
                        backup_in: Some(11.2),
                        roadblocks: u32::MAX,
                        spikes_dodged: u32::MAX,
                        cost_to_state: u32::MAX,
                        disabled: u32::MAX,
                        bounty: u32::MAX,
                        total_bounty: u64::MAX,
                        cash: i64::MAX,
                        fine: u32::MAX,
                        release_fee: 5000,
                        strikes: 3,
                        infractions: 8,
                        infraction_bits: 255,
                        last_infraction: INFRACTIONS[7],
                        milestones: 7,
                        save_error: true,
                        objective: "Escape with 4 infractions",
                        caption: "This is the longest scanner message on the radio.",
                        ..Default::default()
                    };
                    let mut count = 0;
                    s.draw(
                        &hud,
                        [w, 480.],
                        &font(),
                        &OutcomeAssets::default(),
                        &ArrestAssets::default(),
                        2,
                        |e| {
                            count += 1;
                            assert!(e
                                .color
                                .iter()
                                .chain(e.uv.iter().flatten())
                                .all(|n| (0.0..=1.).contains(n)));
                            for [x, y] in e.positions {
                                assert!(x.is_finite() && y.is_finite());
                                if e.texture == 1 {
                                    assert!(
                                        (0.0..=w).contains(&x) && (0.0..=480.).contains(&y),
                                        "{phase:?} {w} ({x},{y})"
                                    );
                                }
                            }
                        },
                    );
                    assert!(count > 0 && count <= MAX_QUADS, "{phase:?} {count}");
                }
            }
        }
    }
}
