//! Associations from the supplied PC speech and language tables. The slot
//! numbers survive gaps where the supplied text has no matching transcript.
use rockport_runtime::{
    career::{Book, Profile, Stage},
    racing::Mode,
};
use std::collections::BTreeSet;

// CellCall (chapter, slot). Chapter 16 slot 4 has a second reading of SMS 10.
// Speech-only slots remain individually playable in the developer library.
pub(super) const BANKS: &[&[u32]] = &[
    &[97, 98, 0, 100, 101, 102, 103, 104, 105],
    &[89, 90, 91, 92, 93, 94, 95, 96],
    &[85, 86, 87, 88],
    &[80, 81, 82, 83, 84],
    &[77, 78, 79],
    &[73, 74, 75, 76],
    &[70, 71, 72],
    &[64, 65, 66, 67, 68, 69],
    &[58, 59, 60, 61, 62, 63, 111],
    &[53, 54, 55, 56, 57],
    &[47, 48, 49, 50, 51, 52],
    &[42, 43, 44, 45, 46],
    &[37, 38, 39, 40, 41, 110],
    &[30, 31, 32, 33, 34, 35, 36],
    &[23, 24, 25, 26, 27, 28, 29],
    &[17, 18, 19, 20, 21, 22],
    &[10, 11, 12, 13, 14, 15, 16],
];

pub(super) fn cue(id: u32) -> Option<(u8, u8)> {
    if id == 0 {
        return None;
    }
    BANKS.iter().enumerate().find_map(|(bank, row)| {
        row.iter()
            .position(|n| *n == id)
            .map(|slot| (bank as u8, slot as u8))
    })
}

fn won_mode(book: &Book, profile: &Profile, mode: Mode) -> bool {
    profile
        .won
        .iter()
        .filter_map(|id| book.races.get(id))
        .any(|e| e.mode == mode)
}

/// Delivery is derived from committed progress, independent of UI frames.
/// Chapter and slot order are observed. Exact between-race timings are adapted.
pub fn delivered(book: &Book, profile: &Profile, bridge: bool) -> BTreeSet<u32> {
    let mut ids = profile.read_messages.clone();
    if let Stage::Intro(i) = profile.stage {
        for (n, id) in [(1, 10), (2, 11), (3, 12), (4, 13)] {
            if i >= n {
                ids.insert(id);
            }
        }
        return ids;
    }
    ids.extend([10, 11, 12, 13, 15, 16]);
    if profile.stage == Stage::Dealer {
        return ids;
    }
    ids.extend([123, 124]);
    for rank in &book.data.ranks {
        let n = rank.rank;
        if n < profile.rank {
            continue;
        }
        let past = n > profile.rank;
        let ready = past || profile.ready(rank);
        let (wins, _) = profile.counts(rank);
        for (index, &id) in BANKS[usize::from(n)].iter().enumerate() {
            let earned = match id {
                95 => profile.rank == 0,
                96 => bridge || profile.stage == Stage::Complete,
                20 | 29 | 36 | 41 | 46 | 52 | 57 | 63 | 69 | 72 | 76 | 79 | 84 | 88 | 93 | 94 => {
                    ready
                }
                22 => past || matches!(profile.stage, Stage::Markers(_)),
                _ => past || index * usize::from(rank.wins) / BANKS[usize::from(n)].len() <= wins,
            };
            if earned {
                ids.insert(id);
            }
        }
    }
    let stats = &profile.stats;
    for (earned, id) in [
        (stats.arrests > 0, 98),
        (
            profile.cars.iter().any(|c| c.held()) || stats.recovered > 0,
            97,
        ),
        (stats.peak_heat >= 3, 100),
        (stats.peak_heat >= 4, 101),
        (stats.peak_heat >= 5, 102),
        (
            !profile.parts.is_empty()
                || profile.rewards.iter().any(|(&rank, picks)| {
                    book.rank(rank).is_some_and(|r| {
                        picks.iter().any(|&i| {
                            matches!(
                                r.rewards.get(i),
                                Some(rockport_runtime::career::Reward::Part(_))
                            )
                        })
                    })
                }),
            105,
        ),
        (stats.recovered > 0, 120),
        (stats.recovered > 0, 122),
        (profile.rank < 15, 125),
        (profile.rank < 15, 126),
        (stats.peak_heat >= 2, 127),
        (stats.escapes > 0, 128),
        (profile.rank < 15, 129),
        (won_mode(book, profile, Mode::Speedtrap), 130),
        (stats.peak_heat >= 3, 132),
        (stats.roadblocks > 0, 133),
        (
            stats.fines > 0 || stats.spending > 0 && profile.cash < 1000,
            134,
        ),
        (stats.losses > 1, 135),
        (stats.peak_heat >= 4, 136),
    ] {
        if earned {
            ids.insert(id);
        }
    }
    ids
}

pub fn before(book: &Book, profile: &Profile, event: Option<&str>) -> Vec<String> {
    let mut list = Vec::new();
    let id = match event {
        Some(id) => id,
        None if profile.stage == Stage::Escape => &book.data.finale.id,
        None => return list,
    };
    if book
        .rank(profile.rank)
        .is_some_and(|r| r.showdown.first().is_some_and(|first| first == id))
    {
        list.push(format!("blacklist_{:02}", profile.rank));
    }
    if let Some(movie) = book.data.movies.get(id).filter(|name| name.as_str() != "0") {
        list.push(movie.clone());
    } else if let Some(race) = book.races.get(id) {
        if !won_mode(book, profile, race.mode) {
            match race.mode {
                Mode::Drag => list.push("drag_tutorial".into()),
                Mode::Tollbooth => list.push("tollbooth_tutorial".into()),
                Mode::Speedtrap => list.push("speedtrap_tutorial".into()),
                _ => {}
            }
        }
    }
    list
}

pub fn after(
    book: &Book,
    previous: &Profile,
    profile: &Profile,
    event: Option<&str>,
) -> Vec<String> {
    let mut list = Vec::new();
    if previous.stage != profile.stage {
        if let Some(movie) = event.and_then(|id| book.data.end_movies.get(id)) {
            list.push(movie.clone());
        }
        match (&previous.stage, &profile.stage) {
            (Stage::Dealer, Stage::Open) => list.push("storyfmv_saf25".into()),
            (Stage::Markers(_), Stage::Open) if previous.rank == 15 => {
                list.push("storyfmv_rap30".into());
                list.push("bounty_tutorial".into());
            }
            (Stage::Escape, Stage::Complete) => list.push("credits".into()),
            _ => {}
        }
    }
    if previous.stats.escapes == 0 && profile.stats.escapes > 0 && profile.rank > 0 {
        list.push("pursuit_tutorial".into());
    }
    list
}
