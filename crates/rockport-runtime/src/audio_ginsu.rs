//! Original Ginsu seek/cycle and phase-aligned splice scheduler.
//! Sources:4e1350,4e1410,4e14c0,4e15e0,4e17f0,4e1c10,4e1cd0,4e8ca0.
//! Predecoding and the output-device resampler are host adapters, not EA SDK ports.
use crate::audio_assets::Gin;
use std::sync::Arc;

fn nearest(value: f32) -> i32 {
    value.round_ties_even() as i32
}

fn seek(table: &[u32], coordinate: f32) -> i32 {
    let n = table.len() - 1;
    if coordinate <= 0. {
        return table[0] as i32;
    }
    if coordinate >= n as f32 {
        return table[n] as i32;
    }
    let i = coordinate.floor() as usize;
    nearest(
        (table[i + 1] as i32 - table[i] as i32) as f32 * (coordinate - i as f32) + table[i] as f32,
    )
}

pub fn rpm_position(gin: &Gin, rpm: f32) -> i32 {
    let n = gin.rpm_sample_positions.len() - 1;
    if rpm <= gin.min_rpm {
        return gin.rpm_sample_positions[0] as i32;
    }
    if rpm >= gin.max_rpm {
        return gin.rpm_sample_positions[n] as i32;
    }
    seek(
        &gin.rpm_sample_positions,
        ((rpm - gin.min_rpm) * n as f32) / (gin.max_rpm - gin.min_rpm),
    )
}

///4e15e0: monotone table inverse. Binary bracketing replaces its interpolation
///search acceleration; the selected integer interval and final formula agree.
pub fn cycle_position(gin: &Gin, sample: i32) -> f32 {
    let table = &gin.cycle_sample_positions;
    if sample <= table[0] as i32 {
        return 0.;
    }
    let n = table.len() - 1;
    if sample >= table[n] as i32 {
        return n as f32;
    }
    let upper = table.partition_point(|&p| (p as i32) <= sample);
    let i = upper - 1;
    // The original final quotient is x87 extended before its f32 store.
    (f64::from(sample - table[i] as i32) / f64::from(table[i + 1] - table[i]) + i as f64) as f32
}

///4e14c0: interpolate the original endpoint/centered period differences.
pub fn cycle_period(gin: &Gin, mut cycle: f32) -> f32 {
    let table = &gin.cycle_sample_positions;
    let n = table.len() - 1;
    let mut i = cycle.floor() as i32;
    let (a, b) = if i < 1 {
        if i < 0 {
            cycle = 0.;
            i = 0;
        }
        (
            (table[1] - table[0]) as f64,
            f64::from(table[2] - table[0]) * 0.5,
        )
    } else if i >= n as i32 - 1 {
        if i >= n as i32 {
            cycle = n as f32;
            i = n as i32 - 1;
        }
        (
            f64::from(table[n] - table[n - 2]) * 0.5,
            f64::from(table[n] - table[n - 1]),
        )
    } else {
        let p = i as usize;
        (
            f64::from(table[p + 1] - table[p - 1]) * 0.5,
            f64::from(table[p + 2] - table[p]) * 0.5,
        )
    };
    ((b - a) * f64::from(cycle - i as f32) + a) as f32
}

pub struct Ginsu {
    pub gin: Arc<Gin>,
    block: usize,
    crossfade: usize,
    cursor: i32,    //2c: current source read head
    current: i32,   //30: smoothed RPM seek
    target: i32,    //34
    intervals: i32, //38
    remaining: i32, //3c: no-splice interval
    pub cycle: f32, //40: current smoothed phase
    output: Vec<i16>,
    scratch: Vec<i16>,
    pub valid: usize,
    pub splices: u64,
    pub rejected_regions: u64,
}

impl Ginsu {
    pub fn new(gin: Arc<Gin>, rpm: f32) -> Result<Self, String> {
        if gin.cycle_sample_positions.len() < 3
            || gin.cycle_sample_positions.windows(2).any(|p| p[0] >= p[1])
        {
            return Err("Ginsu requires at least two strictly increasing cycle intervals".into());
        }
        let block = nearest(gin.sample_rate as f32 * f32::from_bits(0x3c34_3958)) as usize;
        let crossfade = nearest(gin.sample_rate as f32 * f32::from_bits(0x3a03_126f)) as usize;
        if block == 0 || crossfade == 0 || crossfade > 256 {
            return Err("Ginsu original buffer dimensions outside supported contract".into());
        }
        let position = rpm_position(&gin, rpm);
        let cycle = cycle_position(&gin, position);
        Ok(Self {
            gin,
            block,
            crossfade,
            cursor: position,
            current: position,
            target: position,
            intervals: 1,
            remaining: block as i32,
            cycle,
            output: vec![0; block + crossfade],
            scratch: vec![0; crossfade],
            valid: block,
            splices: 0,
            rejected_regions: 0,
        })
    }
    pub fn set_rpm(&mut self, rpm: f32) {
        self.target = rpm_position(&self.gin, rpm);
        //4eea00 passes literal60;4e1cd0 stores floor(x)+1 after898b98.
        self.intervals = ((60. * f32::from_bits(0x3dba_2e8c)).floor() + 1.) as i32;
    }
    pub fn reset(&mut self, rpm: f32) {
        self.cursor = rpm_position(&self.gin, rpm);
        self.current = self.cursor;
        self.target = self.cursor;
        self.intervals = 1;
        self.remaining = self.block as i32;
        self.cycle = cycle_position(&self.gin, self.cursor);
        self.output.fill(0);
        self.scratch.fill(0);
        self.valid = self.block;
    }
    ///4eea00 observes the synth's smoothed phase, offset by half a cycle.
    pub fn reported_rpm(&self, pitch_ratio: f32) -> f32 {
        (f64::from(self.gin.sample_rate) / f64::from(cycle_period(&self.gin, self.cycle + 0.5))
            * f64::from(pitch_ratio)
            * 120.) as f32
    }
    pub fn samples(&self) -> &[i16] {
        &self.output[..self.valid]
    }

    pub fn render_block(&mut self) {
        self.cycle = cycle_position(&self.gin, self.current);
        let delta = (self.target - self.current) as f32 / self.intervals as f32;
        let mut shift = 0;
        let mut fraction = 1.;
        if self.remaining < self.block as i32 {
            let read_cycle = cycle_position(&self.gin, self.cursor);
            let start_difference = self.cycle - read_cycle;
            //4e1865..1870 spills this quotient to f32 before subtraction.
            let read_rate = (f64::from(self.block as f32)
                / f64::from(cycle_period(&self.gin, read_cycle)))
                as f32;
            let slope = (f64::from(delta) / f64::from(cycle_period(&self.gin, self.cycle))
                - f64::from(read_rate)) as f32;
            let allowed = self.remaining as f32 / self.block as f32;
            let at_allowed = allowed * slope + start_difference;
            let at_end = slope + start_difference;
            if at_allowed.floor() != at_end.floor() {
                shift = if at_end > at_allowed {
                    at_allowed.ceil()
                } else {
                    at_allowed.floor()
                } as i32;
                fraction = (shift as f32 - start_difference) / slope;
            } else if at_allowed.abs() > slope.abs().ceil() {
                shift = if at_allowed >= 0. {
                    at_allowed.floor()
                } else {
                    at_allowed.ceil()
                } as i32;
                fraction = allowed;
            }
            if shift == 0 {
                fraction = 1.;
            }
        }
        let prefix = nearest(self.block as f32 * fraction).max(0) as usize;
        // The native queue may receive block+crossfade samples when a splice
        // starts near the end. Do not force that queue back to a fixed block.
        if prefix > self.block || prefix + self.crossfade > self.output.len() {
            self.rejected_regions += 1;
            self.output.fill(0);
            self.valid = self.block;
            return;
        }
        self.rejected_regions +=
            u64::from(!read(&self.gin, self.cursor, &mut self.output[..prefix]));
        self.cursor += prefix as i32;
        self.remaining = (self.remaining - prefix as i32).max(0);
        let mut produced = prefix;
        if shift != 0 {
            self.rejected_regions += u64::from(!read(
                &self.gin,
                self.cursor,
                &mut self.output[prefix..prefix + self.crossfade],
            ));
            let new_cycle =
                (f64::from(cycle_position(&self.gin, self.cursor)) + f64::from(shift)) as f32;
            self.cursor = seek(&self.gin.cycle_sample_positions, new_cycle);
            self.rejected_regions += u64::from(!read(&self.gin, self.cursor, &mut self.scratch));
            let step = 1. / self.crossfade as f32;
            let mut weight = 0.;
            for (old, new) in self.output[prefix..prefix + self.crossfade]
                .iter_mut()
                .zip(&self.scratch)
            {
                *old =
                    nearest((i32::from(*new) - i32::from(*old)) as f32 * weight + f32::from(*old))
                        as i16;
                weight += step;
            }
            produced += self.crossfade;
            self.cursor += self.crossfade as i32;
            self.remaining = self.block as i32 - self.crossfade as i32;
            if produced < self.block {
                let tail = self.block - produced;
                self.rejected_regions += u64::from(!read(
                    &self.gin,
                    self.cursor,
                    &mut self.output[produced..self.block],
                ));
                self.cursor += tail as i32;
                self.remaining -= tail as i32;
                produced = self.block;
            }
            self.splices += 1;
        }
        self.valid = produced;
        self.current = nearest(self.current as f32 + delta);
        if self.intervals > 1 {
            self.intervals -= 1;
        }
    }
}

///4e1740 rejects a complete region outside the recording. It does not invent
///wrapping/loop points in an acceleration ramp. Keep a diagnostic failure count.
fn read(gin: &Gin, start: i32, output: &mut [i16]) -> bool {
    if start < 0 {
        return false;
    }
    let Some(source) = gin.pcm.get(start as usize..start as usize + output.len()) else {
        return false;
    };
    for (sample, value) in output.iter_mut().zip(source) {
        *sample = nearest(value * 32768.).clamp(-32768, 32767) as i16;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires the original installed engine recordings"]
    fn installed_ramps_splice_continuously_at_the_original_rpm_endpoints() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT"));
        let profile = crate::audio_assets::load_bmw_profile(&root).unwrap();
        for (name, recording) in [
            ("accel", profile.acceleration),
            ("decel", profile.deceleration),
        ] {
            let recording = Arc::new(recording);
            for rpm in [
                recording.min_rpm,
                (recording.min_rpm + recording.max_rpm) * 0.5,
                recording.max_rpm,
            ] {
                let mut synth = Ginsu::new(recording.clone(), rpm).unwrap();
                let mut peak = 0;
                for tick in 0..1000 {
                    if tick % 2 == 0 {
                        synth.set_rpm(rpm);
                    }
                    synth.render_block();
                    assert!(!synth.samples().is_empty());
                    peak = peak.max(
                        synth
                            .samples()
                            .iter()
                            .map(|x| i32::from(*x).abs())
                            .max()
                            .unwrap(),
                    );
                }
                println!(
                    "{name} rpm{rpm}: splices{} rejected{} peak{peak}",
                    synth.splices, synth.rejected_regions
                );
                assert!(synth.splices > 0);
                assert_eq!(synth.rejected_regions, 0, "{name} rpm{rpm}");
                assert!(peak > 0);
            }
        }
    }
}
