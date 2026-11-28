//! Collision state admission (4d9960/4d9a30). An event owns any number
//! of active Stitch layers. Actor pairs are canonical for the two live
//! contact producers, BMW-to-prop and prop-to-static-world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pair {
    Bmw(u64),
    World(u64),
}

#[derive(Clone, Copy, Default)]
pub(super) struct Event {
    pub flags: u32,
    pub intensity: u8,
    pub pair: Option<Pair>,
    pub started: u64,
}
impl Event {
    fn priority(self) -> u8 {
        let high = u8::from(self.intensity > 100);
        if self.flags & 0x400 != 0 {
            return 10;
        }
        if self.flags & 1 != 0 {
            if self.flags & 12 != 0 {
                return 8 + high;
            }
            return if self.flags & 2 != 0 { 6 + high } else { 7 };
        }
        if self.flags & 0x10 != 0 {
            if self.flags & 12 != 0 {
                return 5 + high;
            }
            return if self.flags & 2 != 0 { 4 + high } else { 4 };
        }
        if self.flags & 6 == 6 {
            3 + high
        } else {
            3
        }
    }
    pub fn choose_slot(self, states: &[Event; 10], used: u16, sample_rate: u32) -> Option<usize> {
        let mut free = None;
        let mut lowest = None;
        let mut priority = 11;
        for (index, old) in states.iter().enumerate() {
            if used & (1 << index) == 0 {
                free.get_or_insert(index);
                continue;
            }
            if self.flags & 2 != 0
                && old.flags & 0x202 == 2
                && self.pair.is_some()
                && self.pair == old.pair
                && self.started.saturating_sub(old.started) * 4 <= u64::from(sample_rate)
                && (self.intensity <= 70 || old.intensity >= 70)
            {
                return None;
            }
            let score = old.priority();
            if score < priority {
                priority = score;
                lowest = Some(index);
            }
        }
        free.or_else(|| lowest.filter(|_| self.priority() > priority))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_contact_age_severity_and_priority_boundaries() {
        let low = Event {
            flags: 6,
            intensity: 69,
            pair: Some(Pair::World(12)),
            started: 0,
        };
        let states = [low; 10];
        let mut incoming = Event {
            started: 12000,
            ..low
        };
        assert_eq!(incoming.choose_slot(&states, 1, 48000), None);
        incoming.intensity = 71;
        assert_eq!(incoming.choose_slot(&states, 1, 48000), Some(1));
        incoming.intensity = 70;
        incoming.started += 1;
        assert_eq!(incoming.choose_slot(&states, 1, 48000), Some(1));
        assert_eq!(incoming.choose_slot(&states, 1023, 48000), None);
        incoming.intensity = 101;
        assert_eq!(incoming.choose_slot(&states, 1023, 48000), Some(0));
        assert_eq!(
            Event {
                flags: 0x13,
                intensity: 100,
                ..low
            }
            .priority(),
            6
        );
        assert_eq!(
            Event {
                flags: 0x13,
                intensity: 101,
                ..low
            }
            .priority(),
            7
        );
        assert_eq!(
            Event {
                flags: 0x402,
                ..low
            }
            .priority(),
            10
        );
    }
}
