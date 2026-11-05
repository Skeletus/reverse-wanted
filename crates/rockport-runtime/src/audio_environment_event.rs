//! Source-backed Stitch item controls (4c7a00/4ad8a0) and RNG (45d9a0).
//! Selection, source collision eligibility and spatial owner controls are inputs,
//! not guessed from prop appearance or host impact speed.
use nfsmw_formats::effect_registry::Descriptor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvironmentOwnerControls {
    pub gain_q15: i32,
    /// Original owner control subtracted from 4096 before scaling item pitch.
    pub pitch_offset_q12: i32,
    pub pan_offset: i32,
    pub raw_control7: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvironmentRandom {
    state: u32,
}
impl EnvironmentRandom {
    /// Explicit seed: original global RNG sharing/order is not reproduced here.
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }
    pub fn state(&self) -> u32 {
        self.state
    }
    pub fn below(&mut self, range: u32) -> u32 {
        if range == 0 {
            return 0;
        }
        let result = self.state % range;
        let s = self.state ^ 0x1d87_2b41;
        let t = s ^ (s >> 5);
        self.state = t.wrapping_shl(27) ^ t ^ s;
        result
    }
}
/// Build the exact ten integer fields accepted by native4ad8a0, category0 only.
/// No voice is started and RNG is unchanged on an unsupported descriptor/item.
pub fn collision_packet(
    descriptor: &Descriptor,
    item: usize,
    owner: EnvironmentOwnerControls,
    rng: &mut EnvironmentRandom,
) -> Result<[i32; 10], String> {
    let row = descriptor
        .items
        .get(item)
        .ok_or("Missing original Stitch item")?;
    if descriptor.category != 0 || row[0] >> 8 != 0 {
        return Err("Unsupported Stitch sound category".into());
    }
    let gain = i32::from(row[1]) - rng.below(u32::from(row[5])) as i32;
    let pitch = i32::from(row[2]) - rng.below(i32::from(row[6] as i16).unsigned_abs()) as i32;
    //7c4b80 is truncation toward zero, unlike AEMS primitive rounding.
    let pitch = ((f64::from(4096i32.wrapping_sub(owner.pitch_offset_q12)) / 4096.)
        * f64::from(pitch))
    .trunc() as i32;
    let pan = i32::from(row[4])
        .wrapping_add(65536)
        .wrapping_add(owner.pan_offset)
        % 65536;
    Ok([
        0,
        i32::from(row[0] & 255),
        (owner.gain_q15.wrapping_mul(gain) >> 15).clamp(0, 32767),
        pitch.clamp(0, 8192),
        pan.clamp(0, 65536),
        i32::from(row[3]).clamp(0, 4000),
        32767,
        owner.raw_control7.clamp(0, 32767),
        25000,
        0,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn descriptor(row: [u16; 8]) -> Descriptor {
        Descriptor {
            file_offset: 0,
            category: 0,
            ordinal: 167,
            raw_header: [0; 20],
            items: vec![row],
        }
    }
    #[test]
    fn zero_range_does_not_advance_native_rng() {
        let mut r = EnvironmentRandom::new(7);
        assert_eq!(r.below(0), 0);
        assert_eq!(r.state(), 7);
        assert_eq!(r.below(3), 1);
        let s = 7 ^ 0x1d87_2b41u32;
        let t = s ^ (s >> 5);
        assert_eq!(r.state(), (t << 27) ^ t ^ s);
    }
    #[test]
    fn original_cone_item_fields_and_rng_are_deterministic() {
        let d = descriptor([67, 16383, 4096, 19, 0, 4800, 64884, 259]);
        let o = EnvironmentOwnerControls {
            gain_q15: 23000,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        let mut r = EnvironmentRandom::new(0);
        let a = collision_packet(&d, 0, o, &mut r).unwrap();
        let mut repeat = EnvironmentRandom::new(0);
        assert_eq!(a, collision_packet(&d, 0, o, &mut repeat).unwrap());
        assert_eq!(a[1], 67);
        assert_eq!(a[2], (23000 * 16383) >> 15);
        assert!((3445..=4096).contains(&a[3]));
        assert_eq!(a[5], 19);
    }
    #[test]
    fn native_packet_clamps_and_truncates() {
        let d = descriptor([61, 32767, 3, 5000, 65535, 0, 0, 0]);
        let mut r = EnvironmentRandom::new(1);
        let a = collision_packet(
            &d,
            0,
            EnvironmentOwnerControls {
                gain_q15: 32767,
                pitch_offset_q12: 2048,
                pan_offset: 2,
                raw_control7: 40000,
            },
            &mut r,
        )
        .unwrap();
        assert_eq!(a[3], 1);
        assert_eq!(a[4], 1);
        assert_eq!(a[5], 4000);
        assert_eq!(a[7], 32767);
        assert_eq!(r.state(), 1);
    }
    #[test]
    fn unsupported_categories_do_not_consume_randomness() {
        let d = descriptor([0x13d, 1, 1, 1, 1, 1, 1, 1]);
        let mut r = EnvironmentRandom::new(1);
        let o = EnvironmentOwnerControls {
            gain_q15: 1,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        assert!(collision_packet(&d, 0, o, &mut r).is_err());
        assert_eq!(r.state(), 1);
    }
}
