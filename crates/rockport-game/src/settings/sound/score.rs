//! The PC PathFinder score is a graph of short phrases. Read the installed
//! graph at each phrase boundary so the chosen arrangement stays in time.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cue {
    Chase(u8),
    Cornered(u8),
    /// Speed relative to the car's top speed, on the same 0..=127 scale.
    Cooldown(u8),
    Escape,
    Busted,
}

// speed.exe 0x8ee7e8, four 21-entry tables. The MusicFlow events 10..13
// request parts 4, 1, 3, 2 respectively. Events 14 and 15 request part 0
// or 8 depending on the playing part. Their actual endings are in the MPF.
// Columns in order: chase, cornered, moving cooldown, hiding, exits 0 and 8.
const SUITES: [[usize; 6]; 4] = [
    [0, 106, 213, 306, 409, 412],
    [427, 535, 613, 663, 737, 740],
    [755, 828, 889, 991, 1110, 1113],
    [1127, 1193, 1293, 1399, 1469, 1472],
];

// MPF event 0x90b6dc selects a bridge from chase or moving cooldown.
// The third suite uses the same bridge for both.
const BRIDGES: [[usize; 2]; 4] = [[415, 421], [743, 749], [1116, 1116], [1475, 1481]];
const SWAP_MS: usize = 600_000;

#[derive(Clone, Copy)]
pub(super) struct Score {
    suite: usize,
    playing: Option<usize>,
    elapsed_ms: usize,
}

impl Default for Score {
    fn default() -> Self {
        // 0x4f8a5d picks a random suite once. Later selections rotate.
        use std::hash::{BuildHasher, RandomState};
        Self {
            suite: RandomState::new().hash_one(()) as usize % SUITES.len(),
            playing: None,
            elapsed_ms: 0,
        }
    }
}

impl Score {
    pub(super) fn reset(&mut self) {
        if self.playing.take().is_some() {
            self.suite = (self.suite + 1) % SUITES.len();
        }
        self.elapsed_ms = 0;
    }

    /// Returns a one-based MUS sample. An ending is emitted once, then the
    /// next pursuit uses the next suite, as in the game's PursuitID rotation.
    pub(super) fn next(&mut self, map: &[u8], cue: Cue) -> Option<usize> {
        let [chase, cornered, moving, hiding, exit_a, exit_b] = SUITES[self.suite];
        let playing = self.playing.and_then(|id| node(map, id));
        let part = playing.and_then(|n| word(n, 8));
        let (entry, control) = match cue {
            Cue::Chase(value) => (chase, value),
            Cue::Cornered(value) => (cornered, value),
            Cue::Cooldown(speed) => {
                // MusicFlow uses different speed gates entering and leaving
                // the slow part. Keep hysteresis when sampling at phrase rate.
                let threshold = if part == Some(hiding) { 57 } else { 44 };
                (if speed <= threshold { hiding } else { moving }, speed)
            }
            Cue::Escape | Cue::Busted => {
                self.reset();
                let swap = (cue == Cue::Busted) ^ (part == Some(cornered));
                let target = if swap { exit_b } else { exit_a };
                let end = route(map, playing?, target)?;
                return sample(node(map, end)?);
            }
        };
        // The original 0x71b1a0 and 0x71b740 check for a swap after
        // ten minutes. Use the MPF phrase durations as the audio clock.
        let bridges = BRIDGES[self.suite];
        let bridge = part.filter(|p| bridges.contains(p));
        let entry = if let Some(bridge) = bridge {
            bridge
        } else if self.elapsed_ms >= SWAP_MS && (entry == chase || entry == moving) {
            bridges[usize::from(entry == moving)]
        } else {
            entry
        };
        let from = if part == Some(entry) {
            playing?
        } else {
            node(map, entry)?
        };
        let control = control.min(127);
        let mut id = branch(from, control)?;
        let mut next = node(map, id)?;
        if word(next, 0)? == 0xfffd {
            match dword(next, 12)? & 0xffffff {
                0x22e859 | 0x2bba48 => {
                    id = branch(next, control)?;
                    next = node(map, id)?;
                }
                0x6e7282 if bridge.is_some() => {
                    self.reset();
                    return self.next(map, cue);
                }
                _ => return None,
            }
        }
        if word(next, 8)? != entry {
            return None;
        }
        let stream = sample(next)?;
        let table = map.get(dword(map, 0x34)?..)?;
        self.elapsed_ms = self
            .elapsed_ms
            .saturating_add(dword(table, stream * 8 - 4)?);
        self.playing = Some(id);
        Some(stream)
    }
}

fn word(data: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize)
}

fn dword(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
}

fn node(map: &[u8], id: usize) -> Option<&[u8]> {
    if id >= 1487 || id >= word(map, 0x12)? {
        return None;
    }
    let offsets = map.get(dword(map, 0x14)?..)?;
    let start = word(offsets, 2 * id)? * 4;
    let end = word(offsets, 2 * id + 2)? * 4;
    map.get(start..end)
}

fn sample(node: &[u8]) -> Option<usize> {
    // Zero marks a part header and 0xfffd is an event-only node. Some
    // original releases deliberately go straight to InteractiveDone.
    let stream = word(node, 0)?;
    (1..=1314).contains(&stream).then_some(stream)
}

// 0x82fe00 and 0x82fd90: first inclusive range, then nearest endpoint
// if the requested layer is unavailable at this musical boundary.
fn branch(node: &[u8], control: u8) -> Option<usize> {
    let count = (dword(node, 4)? >> 12) & 31;
    let control = control as i8;
    let edge = node
        .get(16..16 + 4 * count)?
        .chunks_exact(4)
        .min_by_key(|edge| {
            let (lo, hi) = (edge[0] as i8, edge[1] as i8);
            if (lo..=hi).contains(&control) {
                0
            } else {
                lo.abs_diff(control).min(hi.abs_diff(control))
            }
        })?;
    word(edge, 2)
}

// 0x82ff00: the low twelve bits select a one-based list of substitutions
// for this phrase. Match against the requested exit, in authored order.
fn route(map: &[u8], node: &[u8], mut target: usize) -> Option<usize> {
    let selector = word(node, 4)? & 0xfff;
    if selector == 0 {
        return Some(target);
    }
    let offsets = map.get(dword(map, 0x28)?..)?;
    let start = dword(offsets, 4 * (selector - 1))?.checked_mul(4)?;
    let end = dword(offsets, 4 * selector)?.checked_mul(4)?;
    for pair in map.get(start..end)?.chunks_exact(4) {
        if word(pair, 2)? == target {
            target = word(pair, 0)?;
        }
    }
    Some(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inclusive_edges_and_missing_layers() {
        let mut data = [0; 28];
        data[5] = 0x30;
        data[16..].copy_from_slice(&[255, 20, 1, 0, 20, 65, 2, 0, 110, 127, 3, 0]);
        assert_eq!(branch(&data, 0), Some(1));
        assert_eq!(branch(&data, 20), Some(1));
        assert_eq!(branch(&data, 21), Some(2));
        assert_eq!(branch(&data, 87), Some(2));
        assert_eq!(branch(&data, 88), Some(3));
        assert_eq!(branch(&data[..26], 127), None);
        assert_eq!(Score::default().next(&[], Cue::Chase(1)), None);
    }

    #[test]
    fn exit_substitution_is_ordered_and_bounded() {
        let mut map = [0; 64];
        map[0x28] = 44;
        map[44] = 14; // Start at byte 56, in four-byte units.
        map[48] = 16;
        map[56..].copy_from_slice(&[17, 0, 9, 0, 32, 0, 17, 0]);
        let node = [0, 0, 0, 0, 1, 0x40];
        assert_eq!(route(&map, &node, 9), Some(32));
        assert_eq!(route(&map, &node, 8), Some(8));
        assert_eq!(route(&map[..63], &node, 9), None);
    }

    #[test]
    fn installed_pursuit_routes() {
        let Some(root) = std::env::var_os("NFS_MW_ROOT") else {
            return;
        };
        let path = std::path::Path::new(&root).join("SOUND/PFDATA/MW_Music.mpf");
        if !path.is_file() {
            return;
        }
        let map = std::fs::read(path).unwrap();
        let mut score = Score {
            suite: 0,
            playing: None,
            elapsed_ms: 0,
        };
        assert_eq!(score.next(&map, Cue::Chase(0)), Some(1));
        assert_eq!(score.next(&map, Cue::Chase(127)), Some(73));
        let mut bust = score;
        assert_eq!(bust.next(&map, Cue::Busted), Some(373));
        assert_eq!(score.next(&map, Cue::Cooldown(0)), Some(301));
        assert_eq!(score.next(&map, Cue::Escape), Some(378));
        assert_eq!(score.next(&map, Cue::Escape), None);
        assert_eq!(score.next(&map, Cue::Chase(0)), Some(386));
        for suite in 0..4 {
            for level in 0..=127 {
                let mut score = Score {
                    suite,
                    playing: None,
                    elapsed_ms: 0,
                };
                for cue in [
                    Cue::Chase(level),
                    Cue::Cornered(level),
                    Cue::Cooldown(level),
                ] {
                    for _ in 0..48 {
                        score.next(&map, cue).expect("broken pursuit branch");
                    }
                }
                assert!(score.next(&map, Cue::Escape).is_some());
            }
        }
        for (suite, expected) in [[382, 384], [666, 668], [994, 994], [1311, 1313]]
            .into_iter()
            .enumerate()
        {
            for (cue, first_bridge) in [Cue::Chase(80), Cue::Cooldown(90)]
                .into_iter()
                .zip(expected)
            {
                let mut score = Score {
                    suite,
                    playing: None,
                    elapsed_ms: 0,
                };
                for _ in 0..1_000 {
                    if score.elapsed_ms >= SWAP_MS {
                        break;
                    }
                    score.next(&map, cue).unwrap();
                }
                assert!(score.elapsed_ms >= SWAP_MS);
                assert_eq!(score.next(&map, cue), Some(first_bridge));
                if suite != 2 {
                    assert_eq!(score.next(&map, cue), Some(first_bridge + 1));
                }
                score.next(&map, cue).unwrap();
                assert_eq!(score.suite, (suite + 1) % 4);
                assert!(score.elapsed_ms < 10_000);
            }
        }
    }
}
