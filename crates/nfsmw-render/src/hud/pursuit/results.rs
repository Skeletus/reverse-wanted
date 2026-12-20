//! Outcome and garage overlays. These never pause or capture input.
use super::*;

impl PursuitState {
    pub(in crate::hud) fn full_result(&self, speed: f32) -> bool {
        matches!(
            self.phase,
            PursuitPhase::Escaped | PursuitPhase::Wrecked | PursuitPhase::Busted
        ) && (speed.abs() < 3. || self.release_in > 0)
    }

    pub(super) fn results(&self, c: &mut Canvas, hud: &HudState, outcome: &OutcomeAssets) {
        let cx = c.w * 0.5;
        let escaped = self.phase == PursuitPhase::Escaped;
        let title = match self.phase {
            PursuitPhase::Escaped => "PURSUIT EVADED",
            PursuitPhase::Busted => "BUSTED",
            PursuitPhase::Wrecked => "WRECKED",
            PursuitPhase::Impounded => "CAR IMPOUNDED",
            _ => return,
        };
        let tint = if escaped { GREEN } else { RED };
        let full = self.full_result(hud.speed_mps);
        if full {
            c.poly(
                [[0., 0.], [c.w, 0.], [c.w, c.h], [0., c.h]],
                [0.02, 0.02, 0.03, if escaped { 0.78 } else { 0.51 }],
            );
            if escaped {
                outcome.draw(c, self);
                return;
            }
        }
        self.radio(c, c.h - 34., hud.time_seconds);
        if self.phase == PursuitPhase::Impounded {
            let y = c.h * 0.5 - 55.;
            c.stripe(cx - 213., y - 8., 426., 111., INK);
            if let Some(badge) = &outcome.badge {
                let x = cx - 127.;
                c.image(
                    badge.texture,
                    [
                        [x - 16., y],
                        [x + 16., y],
                        [x + 16., y + 32.],
                        [x - 16., y + 32.],
                    ],
                    badge.color,
                    badge.uv,
                );
            }
            c.text(cx - 101., y + 4., LEFT, 22., 194., tint, title);
            self.strikes(c, cx + 130., y + 15.);
            c.text(
                cx,
                y + 38.,
                CENTER,
                11.,
                260.,
                IVORY,
                &format!("CASH   ${}", number(self.cash)),
            );
            self.release_prompt(c, cx, y + 60.);
            return;
        }
        let slide = 10. * (1. - self.summary_age * 4.).clamp(0., 1.).powi(2);
        if !full {
            // Keep the road and the navigation instruments clear while driving.
            let y = 17. - slide;
            c.stripe(cx - 184., y, 368., 64., INK);
            if !outcome.stamp(c, self, cx - 40., y - 1., 140.) {
                c.text(cx - 40., y + 8., CENTER, 18., 154., tint, title);
            }
            c.text(
                cx + 127.,
                y + 12.,
                RIGHT,
                12.,
                67.,
                IVORY,
                &live::timer(self.display_time.unwrap_or(self.elapsed)),
            );
            let line = if escaped {
                format!(
                    "+{} BOUNTY     /     +${} CASH",
                    number(self.bounty),
                    number(self.reward)
                )
            } else {
                format!(
                    "FINE  ${}     /     {} OF 3 STRIKES",
                    number(self.fine),
                    self.strikes
                )
            };
            c.text(cx, y + 39., CENTER, 11., 250., GOLD, &line);
            return;
        }
        let y = c.h * 0.5 - 169. - slide;
        let left = cx - 185.;
        let right = cx + 185.;
        c.stripe(cx - 281., y - 1., 562., 60., INK);
        c.stripe(cx - 284., y + 51., 568., 188., INK);
        c.stripe(cx - 281., y + 234., 562., 65., INK);
        c.glow(left + 64., y + 26., 317., 142., alpha(tint, 0.25));
        c.band(left - 10., y + 50., 390., 2., tint);
        for i in 0..4 {
            c.band(
                left - 23. + i as f32 * 5.,
                y + 13.,
                3.,
                27.,
                alpha(tint, 0.23 + i as f32 * 0.16),
            );
        }
        if !outcome.stamp(c, self, cx - 65., y, 190.) {
            c.text(cx - 65., y + 13., CENTER, 25., 210., tint, title);
        }
        c.text(
            right,
            y + 10.,
            RIGHT,
            9.,
            90.,
            GOLD,
            &format!("PEAK HEAT   {}", self.heat),
        );
        c.text(
            right,
            y + 24.,
            RIGHT,
            14.,
            94.,
            IVORY,
            &live::timer(self.display_time.unwrap_or(self.elapsed)),
        );

        c.text(left, y + 65., LEFT, 10., 160., GOLD, "PURSUIT STATS");
        c.poly(
            [
                [cx + 30., y + 65.],
                [cx + 31., y + 65.],
                [cx + 14., y + 224.],
                [cx + 13., y + 224.],
            ],
            alpha(SILVER, 0.32),
        );
        let x = cx + 39.;
        c.text(
            x,
            y + 65.,
            LEFT,
            10.,
            146.,
            GOLD,
            &format!("INFRACTIONS    {:02}", self.infractions),
        );
        if self.infraction_bits == 0 {
            c.text(x, y + 85., LEFT, 10., 140., SILVER, "None");
        }
        let mut row = y + 85.;
        for (i, label) in INFRACTIONS.iter().enumerate() {
            if self.infraction_bits & (1 << i) == 0 {
                continue;
            }
            c.band(x, row + 2., 4., 6., GOLD);
            c.text(x + 10., row, LEFT, 10., 135., IVORY, label);
            row += 18.;
        }
        let metrics = [
            (
                if escaped {
                    "Bounty earned"
                } else {
                    "Bounty lost"
                },
                number(self.bounty),
            ),
            ("Cost to state", format!("${}", number(self.cost_to_state))),
            ("Police cars disabled", number(self.disabled)),
            ("Roadblocks dodged", number(self.roadblocks)),
            ("Spike strips dodged", number(self.spikes_dodged)),
            ("Total bounty", number(self.total_bounty)),
            (
                if escaped { "Cash earned" } else { "Fine" },
                format!("${}", number(if escaped { self.reward } else { self.fine })),
            ),
        ];
        for (i, (label, value)) in metrics.iter().enumerate() {
            let y = y + 85. + i as f32 * 21.;
            c.text(left, y, LEFT, 10.5, 118., SILVER, label);
            c.text(
                cx + 4.,
                y - 1.,
                RIGHT,
                11.5,
                66.,
                if i == 0 || i == 6 { tint } else { IVORY },
                value,
            );
        }
        c.band(left - 10., y + 237., 390., 1., alpha(SILVER, 0.67));
        let goal = match self.milestones {
            0 => "NEXT MILESTONE".to_string(),
            1 => "MILESTONE ACHIEVED".to_string(),
            n => format!("{} MILESTONES ACHIEVED", n),
        };
        c.text(left, y + 248., LEFT, 9., 190., GOLD, &goal);
        c.text(left, y + 266., LEFT, 11., 197., IVORY, self.objective);
        c.text(
            right,
            y + 246.,
            RIGHT,
            12.,
            142.,
            IVORY,
            &format!("CASH   ${}", number(self.cash)),
        );
        c.text(right - 56., y + 268., RIGHT, 9., 84., SILVER, "STRIKES");
        self.strikes(c, right - 21., y + 272.);
        if self.release_in > 0 {
            self.release_prompt(c, cx, y + 303.);
        }
    }

    fn strikes(&self, c: &mut Canvas, x: f32, y: f32) {
        for i in 0..3 {
            c.strike(
                x + 16. * (i as f32 - 1.),
                y,
                5.,
                if i < self.strikes {
                    RED
                } else {
                    alpha(SILVER, 0.35)
                },
            );
        }
    }

    fn release_prompt(&self, c: &mut Canvas, cx: f32, y: f32) {
        let msg = if self.cash >= self.release_fee {
            format!(
                "E   PAY ${}    /    FREE RELEASE IN {}s",
                number(self.release_fee),
                self.release_in
            )
        } else {
            format!("FREE RELEASE IN {}s", self.release_in)
        };
        c.stripe(cx - 244., y, 488., 40., INK);
        c.text(cx, y + 4., CENTER, 10., 310., RED, "IMPOUND LOT");
        c.text(cx, y + 21., CENTER, 11., 362., GOLD, &msg);
    }
}
