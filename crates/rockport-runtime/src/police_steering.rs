//! Police feedback channels shared by 0x42a390 and 0x42a0b0.

pub(crate) struct SignalHistory<const N: usize> {
    samples: [[f32; 3]; N],
    pub(crate) sums: [f32; 3],
    pub(crate) count: usize,
    next: usize,
    previous: f32,
}

impl<const N: usize> Default for SignalHistory<N> {
    fn default() -> Self {
        Self {
            samples: [[0.; 3]; N],
            sums: [0.; 3],
            count: 0,
            next: 0,
            previous: 0.,
        }
    }
}

impl<const N: usize> SignalHistory<N> {
    pub(crate) fn sample(&mut self, value: f32, dt: f32) -> [f32; 3] {
        let delta = f64::from(value) - f64::from(self.previous);
        let sample = [
            dt,
            ((f64::from(self.previous) + 0.5 * delta) * f64::from(dt)) as f32,
            (delta / f64::from(dt)) as f32,
        ];
        self.previous = value;
        for (i, input) in sample.iter().enumerate() {
            self.sums[i] = (f64::from(self.sums[i]) + f64::from(*input)
                - f64::from(self.samples[self.next][i])) as f32;
        }
        self.samples[self.next] = sample;
        self.next = (self.next + 1) % N;
        self.count = (self.count + 1).min(N);
        let count = self.count as f32;
        [
            value,
            (f64::from(count) * f64::from(self.sums[1]) / (30. * f64::from(self.sums[0]))) as f32,
            (self.sums[2] / count).clamp(-10., 10.),
        ]
    }
}

#[derive(Default)]
pub(crate) struct Steering {
    heading: SignalHistory<5>,
    gains: [f32; 3],
    // 0x65c5a0 allocates round(45 * 0.1) slots. 0x653d10 also expires
    // samples older than 0.1 seconds. All four channels have the same clock.
    history: [(f32, [f32; 4]); 5],
    next: usize,
    oldest: usize,
    count: usize,
    sums: [f32; 4],
    previous_error: f32,
}

impl Steering {
    pub(crate) fn step(
        &mut self,
        angle: f32,
        speed: f32,
        dt: f32,
        lock: f32,
        sim_time: f32,
    ) -> f32 {
        let [p, integral, d] = self.heading.sample(angle, dt);
        let inputs = [p, integral.clamp(-0.5, 0.5), d];
        // 0x8842e0 installs 10 equally spaced degree/gain knots at 0x8eb510.
        let targets = [
            0_f32, -1., -2.05, -3.5, -4.94, -6.14, -7.35, -8.55, -9.4, -10.,
        ];
        let degrees = angle.abs() * 57.295776;
        let x = (f64::from(degrees) / 3.).min(9.);
        let lo = x as usize;
        let target = (f64::from(targets[lo])
            + (x - lo as f64) * (f64::from(targets[(lo + 1).min(9)]) - f64::from(targets[lo])))
            as f32;
        let rate = if p * d < 0. { -d.abs() } else { d.abs() };
        let error = rate * 57.295776 - target;
        let ticks = (f64::from(sim_time) * 4000.).round();
        let now = (ticks * f64::from(0.00025_f32)) as f32;
        let channel = (ticks * f64::from(0.00025_f32) / f64::from(0.1_f32)) as usize % 3;
        let mut samples = [0.; 4];
        if inputs[channel].abs() >= 0.01 {
            let count = self.count.max(1) as f32;
            let adjustment = self.sums[channel] / count;
            let response = self.sums[3] / count;
            let sensitivity = if adjustment.abs() > 1e-9 {
                (response / adjustment).clamp(-1000., 1000.)
            } else if response.abs() > 0.001 {
                response.signum()
            } else {
                0.
            };
            // 0x417ee0 mode zero is the ordinary steering controller.
            samples[channel] =
                (-f64::from(sensitivity) * f64::from(1e-5_f32) * f64::from(error)) as f32;
            let bounds = [(0.4, 1.), (0.01, 0.1), (0.1, 0.4)][channel];
            self.gains[channel] = ((f64::from(self.gains[channel])
                + f64::from(samples[channel]) * f64::from(dt))
                as f32)
                .clamp(bounds.0, bounds.1);
        }
        samples[3] =
            ((f64::from(error) - f64::from(self.previous_error)) / f64::from(dt.max(0.001))) as f32;
        self.previous_error = error;
        let (old_time, old) = self.history[self.next];
        if old_time == 0. {
            self.count += 1;
        }
        for i in 0..4 {
            self.sums[i] = self.sums[i] - old[i] + samples[i];
        }
        self.history[self.next] = (now, samples);
        self.next = (self.next + 1) % self.history.len();
        while f64::from(now) - f64::from(self.history[self.oldest].0) > f64::from(0.1_f32) {
            let (stamp, removed) = self.history[self.oldest];
            if stamp > 0. {
                for (sum, value) in self.sums.iter_mut().zip(removed) {
                    *sum -= value;
                }
                self.count -= 1;
                self.history[self.oldest] = (0., [0.; 4]);
            }
            self.oldest = (self.oldest + 1) % self.history.len();
        }

        // Below 10 m/s 0x42a6cf replaces all three gains from tables
        // spanning 0..160 m/s. Only the first interval is reachable.
        if speed < 10. {
            let x = speed.max(0.) * (9. / 160.);
            self.gains = [
                0.328 + x * (0.220 - 0.328),
                0.210 + x * (0.244 - 0.210),
                x * 0.075829,
            ];
        }
        let command =
            inputs[0] * self.gains[0] + inputs[1] * self.gains[1] + inputs[2] * self.gains[2];
        (command / lock).clamp(-1., 1.)
    }
}

#[test]
fn steering_matches_native_speed_tables_and_adaptive_updates() {
    let mut controller = Steering::default();
    let source = include_str!(
        "../../../analysis/rockport-engine/police-pursuit/original-steering-filter.csv"
    );
    let mut max_error = 0_f32;
    assert_eq!(source.lines().skip(1).count(), 36);
    for line in source.lines().skip(1) {
        let fields: Vec<f32> = line.split(',').map(|x| x.parse().unwrap()).collect();
        let result = controller.step(fields[2], fields[1], 0.025, 1., (fields[0] + 1.) * 0.025);
        let [p, i, d] = controller.gains;
        let actual = [p, i, d, result];
        for (got, expected) in actual.iter().zip(&fields[3..]) {
            max_error = max_error.max((got - expected).abs());
            assert!((got - expected).abs() < 1e-4, "{line}: {actual:?}");
        }
    }
    eprintln!("Maximum absolute difference across 144 native steering values {max_error}");
}
