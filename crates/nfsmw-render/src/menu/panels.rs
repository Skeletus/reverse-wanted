//! Screen-space artwork. The studio and its moving graphics remain visible
//! through the negative space between the header and action strip.
use super::{
    overlay::{Canvas, Color},
    *,
};

const PAPER: Color = [0.93, 0.965, 1., 1.];
const MIST: Color = [0.59, 0.66, 0.74, 1.];
const INK: Color = [0.003, 0.004, 0.009, 1.];
const LIME: Color = [0.81, 1., 0.012, 1.];
const BLACK: Color = [0.002, 0.003, 0.007, 0.86];
const EDGE: f32 = Layout::MARGIN;

fn number(value: impl Into<i128>) -> String {
    let n = value.into();
    let mut label = n.to_string();
    let mut end = label.len();
    while end > 3 + usize::from(n < 0) {
        end -= 3;
        label.insert(end, ',');
    }
    label
}

impl Canvas<'_> {
    pub(super) fn paint(&mut self, screen: Screen<'_>) {
        let (w, h) = (self.l.w, self.l.h);
        match screen {
            Screen::Loading {
                label,
                done,
                total,
                time,
            } => {
                self.gradient(h - 210., 210., 0., 0.92);
                // Traveling chevrons mark activity, independent of the counter.
                for i in 0..3 {
                    let mut shade = LIME;
                    shade[3] = 0.58 + 0.42 * (time * 5. - i as f32 * 1.7).cos();
                    self.band([EDGE + 6. + i as f32 * 19., h - 112., 12., 31.], 12., shade);
                }
                self.text([EDGE + 75., h - 112., 300., 31.], 0., PAPER, "ROCKPORT");
                self.text(
                    [EDGE + 390., h - 102., w - 2. * EDGE - 520., 19.],
                    1.,
                    PAPER,
                    label,
                );
                if total != 0 {
                    let value = done.min(total);
                    let percent = (value as u128 * 100) / total as u128;
                    self.text(
                        [w - EDGE - 104., h - 112., 104., 31.],
                        1.,
                        LIME,
                        &format!("{percent}%"),
                    );
                    self.band([EDGE, h - 56., w - EDGE * 2., 4.], 0., [1., 1., 1., 0.25]);
                    self.band(
                        [
                            EDGE,
                            h - 56.,
                            (w - EDGE * 2.) * value as f32 / total as f32,
                            4.,
                        ],
                        0.,
                        LIME,
                    );
                }
            }
            Screen::Pause(m, hud) => {
                self.gradient(0., 220., 0.8, 0.);
                self.gradient(h - 360., 360., 0., 0.9);
                self.header(m, hud);
                if m.confirm_quit {
                    self.band([0., 0., w, h], 0., [0., 0., 0., 0.82]);
                    self.text([0., h * 0.5 - 75., w, 48.], 0.5, PAPER, "QUIT TO DESKTOP?");
                    self.card(m, 0, "CANCEL", 32.);
                    self.card(m, 1, "QUIT GAME", 32.);
                } else {
                    let alpha = self.opacity;
                    self.opacity *= 0.25 + 0.75 * m.ease(m.tab_change, 0.22);
                    match m.tab {
                        Tab::Play => {
                            for (i, name) in
                                ["RESUME", "SETTINGS", "QUIT GAME"].into_iter().enumerate()
                            {
                                self.card(m, i, name, 44.);
                            }
                        }
                        Tab::Garage => {
                            for (i, name) in ["OVERHEAD", "FRONT", "REAR"].into_iter().enumerate() {
                                self.card(m, i, name, 22.);
                            }
                            let x = w - EDGE - 477.;
                            self.band([x, h - 282., 477., 106.], 12., BLACK);
                            self.text([x + 28., h - 260., 347., 33.], 0., MIST, "CUSTOMIZE");
                            self.text([x + 24., h - 212., 347., 16.], 0., MIST, "UNAVAILABLE");
                            self.text([x + 410., h - 244., 34., 31.], 0., MIST, "_");
                        }
                        Tab::Progression => self.record(m, hud),
                        Tab::Settings => {
                            self.card(m, 0, "DRIVING HUD", 31.);
                            self.card(m, 1, "MENU MOTION", 31.);
                        }
                    }
                    self.opacity = alpha;
                }
                self.prompts(m);
            }
        }
    }

    fn header(&mut self, m: &Menu, hud: &HudState) {
        let [x, y, tw, h] = self.l.tab(0);
        self.band([x, y, tw * 4., h], 6., BLACK);
        if let Some(tab) = m.hover {
            self.band(self.l.tab(tab as usize), 6., [1., 1., 1., 0.12]);
        }
        let offset = tw * m.tab_position();
        self.band([x + offset, y, tw, h], 6., PAPER);
        self.band([x + offset - 3., y + h, tw, 4.], 1., LIME);
        for (i, title) in ["PLAY", "GARAGE", "PROGRESSION", "SETTINGS"]
            .into_iter()
            .enumerate()
        {
            let [left, _, _, _] = self.l.tab(i);
            let near = (offset - i as f32 * tw).abs() < tw * 0.5;
            self.text(
                [left + 10., y + 13., tw - 20., 22.],
                0.5,
                if near { INK } else { PAPER },
                title,
            );
        }
        for (right, key, pad) in [(false, "Q", "LB"), (true, "E", "RB")] {
            let [x, y, _, _] = self.l.shoulder(right);
            self.band([x, y, 60., 48.], 6., BLACK);
            self.key(x + 10., y + 8., 40., if m.gamepad { pad } else { key });
        }
        let mut end = self.l.w - EDGE;
        let ledger = m
            .career
            .map(|s| s.cash)
            .or_else(|| hud.pursuit.filter(|p| !p.authored).map(|p| p.cash));
        if let Some(cash) = ledger {
            let value = format!("${}", number(cash));
            let width = (value.len() as f32 * 16. + 32.).clamp(106., 245.);
            self.band([end - width, 64., width, 44.], 7., LIME);
            self.text([end - width + 13., 74., width - 26., 24.], 0.5, INK, &value);
            end -= width + 20.;
        }
        if let Some(heat) = hud.heat {
            self.band([end - 115., 64., 115., 44.], 7., BLACK);
            self.text(
                [end - 105., 75., 95., 22.],
                0.5,
                LIME,
                &format!("HEAT {:.0}", heat.floor()),
            );
            end -= 135.;
        }
        self.band([end - 213., 64., 213., 44.], 7., BLACK);
        self.text(
            [end - 195., 75., 177., 22.],
            0.5,
            PAPER,
            m.player_name.unwrap_or("BMW M3 GTR"),
        );
    }

    fn card(&mut self, m: &Menu, index: usize, title: &str, height: f32) {
        let rect = self.l.card(m, index);
        let [x, y, w, h] = rect;
        let active = index == m.row;
        let color = if active { INK } else { PAPER };
        let inset = 30. + (1. - m.ease(m.tab_change, 0.27)) * 22.;
        self.band(rect, 12., if active { PAPER } else { BLACK });
        if active {
            let t = m.ease(m.focus_change, 0.18);
            self.band([x, y, 8., h], 12., LIME);
            self.band([x - 6., y + h, w * t, 4.], 0.5, LIME);
        }
        let ty = y + (h - height) * 0.5;
        if m.tab == Tab::Garage {
            self.text([x + 12., ty, w - 24., height], 0.5, color, title);
        } else {
            self.text(
                [x + inset, ty, w - 2. * inset - 74., height],
                0.,
                color,
                title,
            );
        }
        if m.tab == Tab::Settings {
            let enabled = if index == 0 {
                m.hud_visible()
            } else {
                m.motion()
            };
            self.text(
                [x + w - 109., y + 31., 79., 24.],
                1.,
                color,
                if enabled { "ON" } else { "OFF" },
            );
        } else if active && m.tab == Tab::Play && !m.confirm_quit {
            let nudge = if m.motion() {
                4. * (m.time * 4.).sin()
            } else {
                0.
            };
            for dx in [0., 16.] {
                let x = x + w - 65. + nudge + dx;
                self.band([x, y + h * 0.5 - 14., 8., 14.], -10., color);
                self.band([x, y + h * 0.5, 8., 14.], 10., color);
            }
        }
    }

    fn record(&mut self, m: &Menu, hud: &HudState) {
        let y = self.l.h - 538.;
        let x = EDGE + 25.;
        self.band([EDGE, y, 580., 362.], 0., BLACK);
        self.band([EDGE, y, 580., 5.], 0., LIME);
        self.text([x, y + 31., 500., 38.], 0., PAPER, "PURSUIT RECORD");
        let run = hud.pursuit.filter(|p| !p.authored);
        let career = m.career.or_else(|| {
            run.map(|p| Career {
                total_bounty: p.total_bounty,
                cash: p.cash,
                completed_goals: p.completed_goals,
                goal_count: p.goal_count,
                objective: p.objective,
                strikes: p.strikes,
            })
        });
        let Some(c) = career else {
            self.text([x, y + 131., 480., 24.], 0., MIST, "_   CAREER UNAVAILABLE");
            return;
        };
        let counter = if c.goal_count == 0 {
            "-".to_owned()
        } else {
            format!("{} / {}", c.completed_goals, c.goal_count)
        };
        for (i, (name, value)) in [
            ("TOTAL BOUNTY", number(c.total_bounty)),
            ("STRIKES", c.strikes.to_string()),
            ("OBJECTIVES", counter),
        ]
        .into_iter()
        .enumerate()
        {
            let top = y + 102. + 48. * i as f32;
            self.text([x, top, 220., 20.], 0., MIST, name);
            self.text([x + 240., top - 4., 285., 28.], 1., PAPER, &value);
        }
        self.band([x, y + 247., 530., 2.], 0., [1., 1., 1., 0.25]);
        if !c.objective.is_empty() {
            let label = if run.is_some_and(|p| p.milestones > 0) {
                "OBJECTIVE COMPLETED"
            } else if c.goal_count != 0 && c.goal_count == c.completed_goals {
                "OBJECTIVES"
            } else {
                "NEXT OBJECTIVE"
            };
            self.text([x, y + 273., 530., 16.], 0., LIME, label);
            self.text([x, y + 303., 530., 25.], 0., PAPER, c.objective);
        } else if let Some(p) = run {
            self.text(
                [x, y + 292., 530., 23.],
                0.,
                PAPER,
                &format!("PURSUIT BOUNTY  {}", number(p.bounty)),
            );
        }
    }

    fn key(&mut self, x: f32, y: f32, w: f32, label: &str) {
        self.band([x, y, w, 32.], 3., PAPER);
        self.text([x + 5., y + 8., w - 10., 16.], 0.5, INK, label);
    }
    fn prompts(&mut self, m: &Menu) {
        let [x, y, w, h] = self.l.back();
        self.band([x, y, w, h], 6., BLACK);
        let key = if m.gamepad { "B" } else { "ESC" };
        let back = if m.confirm_quit { "BACK" } else { "RESUME" };
        self.key(x + 10., y + 8., 48., key);
        self.text([x + 70., y + 15., w - 84., 18.], 0., PAPER, back);
        if m.tab != Tab::Progression {
            let [x, y, w, h] = self.l.select();
            self.band([x, y, w, h], 6., BLACK);
            self.key(x + 10., y + 8., 76., if m.gamepad { "A" } else { "ENTER" });
            let verb = match m.tab {
                Tab::Settings => "TOGGLE",
                Tab::Garage => "NEXT VIEW",
                _ => "SELECT",
            };
            self.text([x + 98., y + 15., 94., 18.], 0., PAPER, verb);
        }
    }
}
