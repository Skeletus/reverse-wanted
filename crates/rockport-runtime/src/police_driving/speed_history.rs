//! 0x41cf40 resamples Think observations into a 16-entry, 8 Hz ring.
//! 0x41d130 interpolates from the current observation back into that ring.
const STEP: f32 = 0.125;

#[derive(Default)]
pub(super) struct History {
    ring: [f32; 16],
    cursor: usize,
    latest: Option<f32>,
    residual: f32,
}

impl History {
    pub fn record(&mut self, speed: f32, elapsed: f32) {
        let Some(previous) = self.latest.replace(speed) else {
            // No observations before pursuit activation. Seed a constant history.
            self.ring.fill(speed);
            return;
        };
        let mut t = STEP - self.residual;
        while t <= elapsed {
            self.cursor = (self.cursor + 1) & 15;
            self.ring[self.cursor] = previous + (speed - previous) * (t / elapsed);
            t += STEP;
        }
        self.residual = (elapsed - (t - STEP)).max(0.);
    }

    pub fn delayed(&self, lag: f32) -> Option<f32> {
        let current = self.latest?;
        if lag <= self.residual {
            if self.residual < 0.0001 {
                return Some(current);
            }
            return Some(current + (self.ring[self.cursor] - current) * lag / self.residual);
        }
        let steps = (lag - self.residual) / STEP;
        let offset = (steps as usize).min(15);
        let index = (self.cursor + 16 - offset) & 15;
        let newer = self.ring[index];
        if offset == 15 {
            return Some(newer);
        }
        Some(newer + (self.ring[(index + 15) & 15] - newer) * steps.fract())
    }
}

#[test]
fn interpolates_across_multiple_samples_wrap_and_partial_step() {
    let mut history = History::default();
    assert_eq!(history.delayed(1.), None);
    history.record(10., 0.);
    history.record(30., 2.5);
    history.record(30.5, 0.0625);
    for lag in [0., 0.03, 0.1, 0.5, 0.75, 1.5, 1.75] {
        let expected = 30.5 - 8. * lag;
        assert!((history.delayed(lag).unwrap() - expected).abs() < 1e-5);
    }
    assert_eq!(history.delayed(10.), Some(15.));
}
