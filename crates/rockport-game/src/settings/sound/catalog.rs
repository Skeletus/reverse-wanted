//! PC EA Trax in the order of the 0x737714de array in GLOBAL/attributes.bin.
//! Each entry references a 0x565465f8 record with a title, artist and mode.
//! Keep this order stable for the saved playlist. The installed MPF contains
//! alternate endings between songs, so the next start cannot define the end.

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Usage {
    Menu,
    Game,
    Both,
    Off,
}

#[derive(Clone, Copy, Debug)]
pub struct Track {
    pub artist: &'static str,
    pub title: &'static str,
    /// First and last one-based MPF streams, inclusive.
    pub stream: usize,
    pub last: usize,
    pub usage: Usage,
}

const fn song(
    artist: &'static str,
    title: &'static str,
    stream: usize,
    last: usize,
    usage: Usage,
) -> Track {
    Track {
        artist,
        title,
        stream,
        last,
        usage,
    }
}

pub const TRACKS: [Track; 26] = [
    song(
        "Styles Of Beyond",
        "Nine Thou (Superstars Remix)",
        2482,
        2533,
        Usage::Both,
    ),
    song(
        "T.I. Presents The P$$C",
        "Do Ya Thang",
        2351,
        2431,
        Usage::Menu,
    ),
    song("Rock", "I Am Rock", 1951, 2000, Usage::Menu),
    song("Suni Clay", "In A Hood Near You", 2295, 2348, Usage::Menu),
    song("The Perceptionists", "Let's Move", 1381, 1417, Usage::Menu),
    song("Juvenile", "Sets Go Up", 2534, 2618, Usage::Menu),
    song("Hush", "Fired Up", 1316, 1379, Usage::Menu),
    song(
        "DJ Spooky and Dave Lombardo",
        "B-Side Wins Again feat. Chuck D",
        1419,
        1522,
        Usage::Menu,
    ),
    song(
        "Celldweller feat. Styles Of Beyond",
        "Shapeshifter",
        2433,
        2479,
        Usage::Both,
    ),
    song("Lupe Fiasco", "Tilted", 1599, 1676, Usage::Menu),
    song("Ils", "Feed The Addiction", 2769, 2833, Usage::Game),
    song("Celldweller", "One Good Reason", 1789, 1942, Usage::Game),
    song("Hyper", "We Control", 2206, 2253, Usage::Game),
    song("Static-X", "Skinnyman", 2256, 2293, Usage::Game),
    song(
        "Diesel Boy + Kaos",
        "Barrier Break",
        2836,
        2916,
        Usage::Game,
    ),
    song("Disturbed", "Decadence", 2135, 2203, Usage::Game),
    song(
        "The Prodigy",
        "You'll Be Under My Wheels",
        1678,
        1787,
        Usage::Game,
    ),
    song(
        "The Roots and BT",
        "Tao Of The Machine (Scott Humphrey's Remix)",
        2714,
        2767,
        Usage::Game,
    ),
    song(
        "Stratus",
        "You Must Follow (Evol Intent VIP)",
        3049,
        3129,
        Usage::Game,
    ),
    song("Mastodon", "Blood And Thunder", 2620, 2667, Usage::Game),
    song(
        "Evol Intent, Mayhem & Thinktank",
        "Broken Sword",
        2922,
        3047,
        Usage::Game,
    ),
    song(
        "Bullet For My Valentine",
        "Hand Of Blood",
        1524,
        1597,
        Usage::Game,
    ),
    song(
        "Paul Linford and Chris Vrenna",
        "The Mann",
        3185,
        3239,
        Usage::Game,
    ),
    song(
        "Avenged Sevenfold",
        "Blinded In Chains",
        2003,
        2130,
        Usage::Game,
    ),
    song(
        "Jamiroquai",
        "Feels Just Like It Should (Timo Maas Remix)",
        2668,
        2711,
        Usage::Game,
    ),
    song(
        "Paul Linford and Chris Vrenna",
        "Most Wanted Mash Up",
        3131,
        3184,
        Usage::Game,
    ),
];

#[test]
#[ignore = "requires the original PC attributes and music map"]
fn installed_trax_match_music_events() {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    // The packaged-player checks also run ignored tests. They use the packed
    // data root, which deliberately omits the original music bank.
    if root.join("GLOBAL/player.tbl").is_file() && !root.join("SOUND/PFDATA/MW_Music.mpf").is_file()
    {
        return;
    }
    let attrs = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
    let mpf = std::fs::read(root.join("SOUND/PFDATA/MW_Music.mpf")).unwrap();
    let word = |bytes: &[u8], pos: usize| {
        u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize
    };
    let short = |pos: usize| u16::from_le_bytes(mpf[pos..pos + 2].try_into().unwrap()) as usize;

    // Resolve binary-section string pointers through the VPAK relocation chunk.
    let data = &attrs[word(&attrs, 28)..];
    let vlt = &attrs[word(&attrs, 32)..];
    let mut chunk = 0;
    while &vlt[chunk..chunk + 4] != b"NrtP" {
        let length = word(vlt, chunk + 4);
        assert!(length >= 8);
        chunk += length;
    }
    let mut pointers = std::collections::HashMap::new();
    let mut binary = false;
    for row in vlt[chunk + 8..chunk + word(vlt, chunk + 4)].chunks_exact(12) {
        match word(row, 4) {
            0x00002 => binary = false,
            0x10002 => binary = true,
            0x10003 if binary => {
                pointers.insert(word(row, 0), word(row, 8));
            }
            _ => {}
        }
    }
    let string = |ptr: usize| {
        let tail = &data[pointers[&ptr]..];
        std::str::from_utf8(&tail[..tail.iter().position(|&x| x == 0).unwrap()])
            .unwrap()
            .trim()
    };
    let node = |id| short(word(&mpf, 0x14) + 2 * id) * 4;
    let events = word(&mpf, 0x1c);
    // The 12-byte references in the installed 0x7d7d256a collection preserve
    // UI order. The song layouts and MPF audio are each in a different order.
    let list = 0x20e20;
    assert_eq!(word(data, list) & 0xffff, TRACKS.len());
    assert_eq!(word(data, list + 4), 12);
    for (i, track) in TRACKS.iter().enumerate() {
        let entry = list + 8 + 12 * i;
        assert_eq!(word(data, entry), 0x565465f8);
        let record = word(data, entry + 4);
        let row = (0..TRACKS.len())
            .find(|j| word(vlt, 0x104d8 + 0x38 * j) == record)
            .unwrap();
        // Each 0x34-byte layout is followed by padding and its sparse default.
        let at = 0x21660 + 0x48 * row;
        let key = word(data, at + 0x30) & 0xffffff;
        let event = (0..mpf[15] as usize)
            .map(|j| short(events + 2 * j) * 4)
            .find(|&e| word(&mpf, e + 12) & 0xffffff == key)
            .unwrap();
        let start = node(short(event + 40));
        let mut segment = node(short(start + 18));
        assert_eq!(track.artist, string(at + 12));
        assert_eq!(track.title, string(at + 28));
        assert_eq!(
            string(at + 68),
            match track.usage {
                Usage::Menu => "FE",
                Usage::Game => "IG",
                Usage::Both => "AL",
                Usage::Off => unreachable!(),
            }
        );
        for id in track.stream..=track.last {
            assert_eq!(short(segment), id, "{}", track.title);
            segment = node(short(segment + 18));
        }
        assert_eq!(short(segment), 0xfffd);
        assert_eq!(word(&mpf, segment + 12), 0x641f27);
    }
}
