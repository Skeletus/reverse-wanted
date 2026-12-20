//! Fixed-size race snapshot. Reuses the driving font and overlay batch.
use super::*;

pub(crate) const MAX_QUADS: usize = 1536;
#[derive(Clone, Copy, Default, Debug)]
pub struct RaceRow {
    pub car: &'static str,
    pub player: bool,
    pub rank: usize,
    pub score: f32,
    pub finish: Option<f32>,
    pub retired: Option<&'static str>,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct RaceHud {
    pub mode: &'static str,
    pub lap: u8,
    pub laps: u8,
    pub elapsed: f32,
    pub remaining: Option<f32>,
    pub countdown: f32,
    pub progress: f32,
    pub next: usize,
    pub gates: usize,
    pub metres: f32,
    pub bearing: f32,
    pub wrong_way: bool,
    pub results: bool,
    pub phase: &'static str,
    pub notice: &'static str,
    pub value: f32,
    pub rows: [RaceRow; 4],
    pub count: usize,
    pub cameras: usize,
    pub passed: usize,
    pub drag: bool,
    pub heat: f32,
    pub rpm_fraction: f32,
    pub best_lap: f32,
    pub debug: Option<(&'static str, f32)>,
}
fn clock(value: f32) -> String {
    let ticks = (value.max(0.) * 100.).round() as u32;
    format!(
        "{}:{:02}.{:02}",
        ticks / 6000,
        ticks / 100 % 60,
        ticks % 100
    )
}
impl RaceHud {
    pub(crate) fn draw(
        &self,
        viewport: [f32; 2],
        font: &PursuitFont,
        texture: usize,
        pursuit: bool,
        mut emit: impl FnMut(&HudElement),
    ) {
        let scale = (viewport[0] / 640.).min(1.);
        let [w, h] = viewport.map(|v| v / scale);
        let mut c = Canvas {
            texture,
            font,
            scale,
            emit: &mut emit,
            w,
            h,
        };
        let x = w * 0.5;
        let count = self.count.min(4);
        let p = self.rows[0];
        if self.results {
            let y = h * 0.5 - 88.;
            c.band(x - 152., y, 304., 179., alpha(INK, 1.07));
            c.band(x - 132., y, 264., 2., GOLD);
            c.text(
                x,
                y + 12.,
                CENTER,
                20.,
                245.,
                if p.rank == 1 && p.retired.is_none() {
                    GOLD
                } else {
                    IVORY
                },
                &self.phase.to_ascii_uppercase(),
            );
            c.text(
                x,
                y + 41.,
                CENTER,
                10.,
                247.,
                SILVER,
                &format!(
                    "{}    /    {}",
                    self.mode.to_ascii_uppercase(),
                    clock(self.elapsed)
                ),
            );
            for row in &self.rows[..count] {
                let top = y + 58. + (row.rank.saturating_sub(1) as f32) * 20.;
                let color = if row.player { GOLD } else { IVORY };
                if row.player {
                    c.band(x - 126., top, 252., 18., alpha(GOLD, 0.15));
                }
                c.text(
                    x - 119.,
                    top + 4.,
                    LEFT,
                    10.,
                    17.,
                    color,
                    &row.rank.to_string(),
                );
                c.text(
                    x - 96.,
                    top + 4.,
                    LEFT,
                    10.,
                    119.,
                    color,
                    if row.player { "YOU" } else { row.car },
                );
                let result = if let Some(reason) = row.retired {
                    reason.to_uppercase()
                } else if self.cameras > 0 {
                    format!("{:.0} KM/H", row.score)
                } else {
                    row.finish.map(clock).unwrap_or_else(|| "RACING".into())
                };
                c.text(x + 118., top + 4., RIGHT, 10., 95., color, &result);
            }
            if self.laps > 1 && self.best_lap > 0. {
                c.text(
                    x,
                    y + 142.,
                    CENTER,
                    9.,
                    200.,
                    ICE,
                    &format!("BEST LAP   {}", clock(self.best_lap)),
                );
            }
            c.text(
                x,
                y + 160.,
                CENTER,
                8.,
                248.,
                SILVER,
                "RESTART TO RACE AGAIN",
            );
            return;
        }
        c.band(18., 15., 142., 53., INK);
        c.band(17., 15., 3., 53., GOLD);
        let heading = if self.remaining.is_some() {
            self.mode.to_uppercase()
        } else {
            format!("{}    {}/{}", self.mode.to_uppercase(), p.rank, count)
        };
        c.text(29., 21., LEFT, 12., 120., IVORY, &heading);
        let secondary = if self.cameras > 0 {
            format!("{} / {}    {:.0} KM/H", self.passed, self.cameras, p.score)
        } else if self.laps > 1 {
            format!("LAP  {} / {}", self.lap, self.laps)
        } else {
            format!("COURSE   {:.0}%", self.progress * 100.)
        };
        c.text(29., 41., LEFT, 10., 121., GOLD, &secondary);
        c.band(28., 58., 119., 3., alpha(SILVER, 0.4));
        c.band(28., 58., 119. * self.progress, 3., GOLD);
        c.band(w - 157., 15., 139., 44., INK);
        let t = self.remaining.unwrap_or(self.elapsed);
        c.text(
            w - 28.,
            20.,
            RIGHT,
            8.,
            110.,
            SILVER,
            if self.remaining.is_some() {
                "TIME LEFT"
            } else {
                "RACE TIME"
            },
        );
        c.text(
            w - 28.,
            33.,
            RIGHT,
            16.,
            110.,
            if self.remaining.is_some() && t < 10. {
                RED
            } else {
                IVORY
            },
            &clock(t),
        );
        let base = if pursuit { 105. } else { 25. };
        let a = self.bearing;
        let (sin, cos) = a.sin_cos();
        let rotate = |u: f32, v: f32| [x + cos * u - sin * v, base + sin * u + cos * v];
        for side in [-1., 1.] {
            c.poly(
                [
                    rotate(0., -10.),
                    rotate(side * 14., 7.),
                    rotate(side * 3., 3.),
                    rotate(0., 6.),
                ],
                if self.wrong_way { RED } else { GOLD },
            );
        }
        c.ribbon(
            x,
            base + 14.,
            132.,
            16.,
            IVORY,
            &format!(
                "{}   {:.0} M",
                if self.wrong_way {
                    "WRONG WAY".into()
                } else if self.next == self.gates {
                    "FINISH".into()
                } else {
                    format!("GATE {}/{}", self.next, self.gates)
                },
                self.metres
            ),
        );
        if self.drag {
            c.band(x - 68., h - 58., 136., 32., INK);
            c.band(x - 60., h - 34., 120., 3., alpha(IVORY, 0.4));
            c.band(x - 60., h - 34., 120. * self.heat, 3., RED);
            let (msg, col) = if self.heat > 0.4 {
                ("OVERHEATING", RED)
            } else if self.rpm_fraction >= 0.94 {
                ("E   SHIFT NOW", GREEN)
            } else {
                ("Q / E   SHIFT", IVORY)
            };
            c.text(x, h - 52., CENTER, 10., 110., col, msg);
        }
        if let Some((mode, speed)) = self.debug {
            c.ribbon(
                88.,
                74.,
                135.,
                15.,
                ICE,
                &format!("AI 1   {mode}   {speed:.0} KM/H"),
            );
        }
        if self.countdown > 0. || self.elapsed < 0.9 {
            let msg = if self.countdown > 0. {
                self.countdown.ceil().to_string()
            } else {
                "GO".into()
            };
            c.stripe(x - 69., h * 0.40, 138., 50., INK);
            c.text(x, h * 0.40 + 7., CENTER, 32., 105., GOLD, &msg);
        } else if !self.notice.is_empty() {
            let msg = match self.notice {
                "Time bonus" => format!("+{:.0} SEC", self.value),
                "Camera" => format!("CAMERA    {:.0} KM/H", self.value),
                "Score penalty" => format!("HURRY    -{:.0} KM/H PER SEC", self.value),
                "Lap time" => format!("LAP    {}", clock(self.value)),
                _ => self.notice.to_uppercase(),
            };
            c.ribbon(x, h * 0.38, 170., 22., GOLD, &msg);
        }
    }
}
