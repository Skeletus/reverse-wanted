//! PC MW_Music, MPF v5.1 with GSTR v3 (EA-XA v2) audio. The worker keeps
//! the small map and opens independent, range-limited cursors for crossfades.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Take},
    path::{Path, PathBuf},
};

const STREAMS: usize = 3257;
const RATE: u32 = 36_000;
const GROUP: usize = 28;
const MAX_BLOCK: usize = 16 * 1024;
const INVALID: &str = "Invalid or unsupported MW_Music bank";

pub(super) struct Bank {
    map: Box<[u8]>,
    table: usize,
    path: PathBuf,
    size: u64,
}

fn le(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().unwrap())
}
fn be(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes[..4].try_into().unwrap())
}

impl Bank {
    pub(super) fn open(root: &Path) -> Result<Self, String> {
        let path = root.join("SOUND/PFDATA/MW_Music.mus");
        let mut map = Vec::new();
        File::open(path.with_extension("mpf"))
            .and_then(|f| f.take(512 * 1024 + 1).read_to_end(&mut map))
            .map_err(|e| format!("MW_Music.mpf: {e}"))?;
        let mut mus = File::open(&path).map_err(|e| format!("MW_Music.mus: {e}"))?;
        let size = mus.metadata().map_err(|e| e.to_string())?.len();
        let mut id = [0; 4];
        mus.read_exact(&mut id).map_err(|e| e.to_string())?;
        if !(0x48..=512 * 1024).contains(&map.len()) || !map.starts_with(b"xDFP\x05\x01") {
            return Err(INVALID.into());
        }
        let table = le(&map[0x34..]) as usize;
        let tracks = le(&map[0x30..]) as usize;
        // One track file. Its bank identifier must match the MUS prologue.
        if le(&map[0x38..]) as usize != map.len()
            || table.checked_add(STREAMS * 8) != Some(map.len())
            || tracks < 0x48
            || tracks.checked_add(20) != Some(table)
            || map[tracks + 8..tracks + 12] != id
        {
            return Err(INVALID.into());
        }
        let mut end = size;
        for pair in map[table..].rchunks_exact(8) {
            let start = u64::from(le(pair)) * 128;
            if start < 4 || start + 64 > end {
                return Err(INVALID.into());
            }
            end = start;
        }
        Ok(Self {
            map: map.into_boxed_slice(),
            table,
            path,
            size,
        })
    }

    pub(super) fn mpf(&self) -> &[u8] {
        &self.map
    }

    /// MPF sample numbers start at one. The next entry bounds every read,
    /// even when a malformed SCHl chunk claims a much larger length.
    pub(super) fn stream(&self, index: usize) -> Result<Stream, String> {
        if !(1..=STREAMS).contains(&index) {
            return Err(format!("Invalid MW_Music sample {index}"));
        }
        let row = &self.map[self.table + 8 * (index - 1)..];
        let start = u64::from(le(row)) * 128;
        let end = if index == STREAMS {
            self.size
        } else {
            u64::from(le(&row[8..])) * 128
        };
        let mut file = File::open(&self.path).map_err(|e| e.to_string())?;
        file.seek(SeekFrom::Start(start))
            .map_err(|e| e.to_string())?;
        Stream::open(file.take(end - start), le(&row[4..]))
    }
}

fn chunk<'a>(source: &mut impl Read, tag: &[u8; 4], buf: &'a mut [u8]) -> Result<&'a [u8], String> {
    let mut header = [0; 8];
    source.read_exact(&mut header).map_err(|e| e.to_string())?;
    if &header[..4] != tag {
        return Err(INVALID.into());
    }
    let len = le(&header[4..]).checked_sub(8).ok_or(INVALID)? as usize;
    let bytes = buf.get_mut(..len).ok_or(INVALID)?;
    source.read_exact(bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn format(header: &[u8]) -> Result<(usize, usize), String> {
    // GSTR patch 85 is the sample count, 82 the channel count and 84 the
    // sample rate. Only these two layouts occur in the supplied PC map.
    if !matches!(header.len(), 28 | 32)
        || !header.starts_with(b"GSTR")
        || header[8..16] != [6, 1, 101, 0xfd, 0x80, 1, 3, 0x85]
    {
        return Err(INVALID.into());
    }
    let width = header[16] as usize;
    if !matches!(width, 2 | 3) {
        return Err(INVALID.into());
    }
    let frames = header[17..17 + width]
        .iter()
        .fold(0usize, |n, &b| n * 256 + b as usize);
    let fields = &header[17 + width..];
    let channels = fields[2] as usize;
    if frames == 0
        || !matches!(channels, 2 | 4)
        || !fields.starts_with(&[0x82, 1, channels as u8, 0x84, 3, 0, 0x8c, 0xa0, 0xff])
    {
        return Err(INVALID.into());
    }
    Ok((frames, channels))
}

pub(super) struct Stream {
    file: Take<File>,
    frames: usize,
    remaining: usize,
    blocks: u32,
    channels: usize,
    data: Vec<u8>,
    block_left: usize,
    stride: usize,
    lane: [Channel; 4],
    pos: usize,
}

impl Stream {
    fn open(mut file: Take<File>, duration_ms: u32) -> Result<Self, String> {
        let mut data = vec![0; MAX_BLOCK];
        let (frames, channels) = format(chunk(&mut file, b"SCHl", &mut data)?)?;
        let count = chunk(&mut file, b"SCCl", &mut data)?;
        if frames / (RATE / 1000) as usize != duration_ms as usize
            || count.len() != 4
            || be(count) == 0
            || be(count) as usize > frames
        {
            return Err(INVALID.into());
        }
        Ok(Self {
            file,
            frames,
            remaining: frames,
            blocks: be(count),
            channels,
            data,
            block_left: 0,
            stride: 0,
            lane: Default::default(),
            pos: 0,
        })
    }

    pub(super) fn rate(&self) -> u32 {
        RATE
    }
    pub(super) fn frames(&self) -> usize {
        self.frames
    }

    fn block(&mut self) -> Result<(), String> {
        let block = chunk(&mut self.file, b"SCDl", &mut self.data)?;
        let base = 4 + self.channels * 4;
        if block.len() <= base || (block.len() - base) % self.channels != 0 {
            return Err(INVALID.into());
        }
        self.block_left = be(block) as usize;
        self.stride = (block.len() - base) / self.channels;
        self.blocks = self.blocks.checked_sub(1).ok_or(INVALID)?;
        if self.block_left == 0
            || self.block_left > self.remaining
            || self.block_left.div_ceil(GROUP) * 15 > self.stride
            || (self.blocks == 0) != (self.block_left == self.remaining)
        {
            return Err(INVALID.into());
        }
        for c in 0..self.channels {
            let offset = be(&block[4 + c * 4..]) as usize;
            if offset != c * self.stride {
                return Err(INVALID.into());
            }
            // Predictor history carries across blocks, but not across streams.
            self.lane[c].cursor = base + offset;
        }
        if self.blocks == 0 {
            chunk(&mut self.file, b"SCEl", &mut [])?;
        }
        Ok(())
    }

    pub(super) fn next_frame(&mut self) -> Result<Option<[f32; 2]>, String> {
        if self.remaining == 0 {
            return Ok(None);
        }
        if self.block_left == 0 {
            self.block()?;
            self.pos = GROUP;
        }
        if self.pos == GROUP {
            for c in 0..self.channels {
                let end = 4 + self.channels * 4 + (c + 1) * self.stride;
                self.lane[c].decode(&self.data[..end])?;
            }
            self.pos = 0;
        }
        let p = self.pos;
        self.pos += 1;
        self.remaining -= 1;
        self.block_left -= 1;
        let sample = |c: usize| f32::from(self.lane[c].pcm[p]) / 32768.;
        Ok(Some(if self.channels == 2 {
            [sample(0), sample(1)]
        } else {
            [(sample(0) + sample(2)) * 0.5, (sample(1) + sample(3)) * 0.5]
        }))
    }
}

#[derive(Default)]
struct Channel {
    cursor: usize,
    history: [i32; 2],
    pcm: [i16; GROUP],
}

impl Channel {
    fn decode(&mut self, data: &[u8]) -> Result<(), String> {
        let bytes = data.get(self.cursor..).ok_or(INVALID)?;
        let tag = *bytes.first().ok_or(INVALID)?;
        if tag == 0xee {
            // A PCM escape explicitly supplies both next ADPCM histories.
            let group = bytes.get(..61).ok_or(INVALID)?;
            let word = |p| i16::from_be_bytes([group[p], group[p + 1]]);
            self.history = [i32::from(word(1)), i32::from(word(3))];
            for (i, out) in self.pcm.iter_mut().enumerate() {
                *out = word(5 + i * 2);
            }
            self.cursor += 61;
        } else {
            let coefs = [[0, 0], [240, 0], [460, -208], [392, -220]];
            let [a, b] = *coefs.get((tag >> 4) as usize).ok_or(INVALID)?;
            let shift = 8 + (tag & 15);
            let [mut last, mut prev] = self.history;
            let mut i = 0;
            for byte in bytes.get(1..15).ok_or(INVALID)? {
                for nibble in [byte >> 4, byte & 15] {
                    let residual = (i32::from(nibble) << 28) >> shift;
                    let decoded = ((residual + a * last + b * prev) >> 8).clamp(-32768, 32767);
                    self.pcm[i] = decoded as i16;
                    i += 1;
                    prev = last;
                    last = decoded;
                }
            }
            self.history = [last, prev];
            self.cursor += 15;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcm_escape_sets_predictor_history_and_signed_nibbles_are_high_first() {
        let mut bytes = [0; 76];
        bytes[..7].copy_from_slice(&[0xee, 0, 16, 0xff, 0xe0, 0xf0, 0x00]);
        bytes[61] = 0x1c;
        bytes[62] = 0x1f;
        let mut c = Channel::default();
        c.decode(&bytes).unwrap();
        assert_eq!(c.history, [16, -32]);
        assert_eq!(c.pcm[0], -4096);
        c.decode(&bytes).unwrap();
        assert_eq!(c.pcm[..3], [16, 14, 13]);
        assert_eq!(c.cursor, bytes.len());
    }

    #[test]
    fn corrupt_chunks_and_partial_groups_are_rejected() {
        for len in [7u32, 24, u32::MAX] {
            let bytes = [b"SCDl".as_slice(), &len.to_le_bytes()].concat();
            assert!(chunk(&mut &bytes[..], b"SCDl", &mut [0; 16]).is_err());
        }
        let mut c = Channel::default();
        assert!(c.decode(&[0xee; 60]).is_err());
        assert!(c.decode(&[0; 14]).is_err());
        assert!(c.decode(&[0x40; 15]).is_err());
    }

    #[test]
    #[ignore = "requires the original PC MW_Music bank in NFS_MW_ROOT"]
    fn installed_streams_match_reference_pcm() {
        let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        // player-check runs ignored tests against a packed data root. It
        // deliberately omits the licensed bank from the player distribution.
        if root.join("GLOBAL/player.tbl").is_file()
            && !root.join("SOUND/PFDATA/MW_Music.mus").is_file()
        {
            assert!(Bank::open(&root).is_err());
            return;
        }
        let bank = Bank::open(&root).unwrap();
        assert!(bank.stream(0).is_err());
        assert!(bank.stream(STREAMS + 1).is_err());
        // Whole-stream checksums from vgmstream r2168 PCM16 output. Each
        // value hashes twice the sample to preserve the half-bit of a quad mix.
        for (index, frames, expected) in [
            (1, 54_000, 0x3583_0de0),
            (1317, 96_000, 0x020b_29c8),
            (1789, 26_897, 0x8504_bd56),
            (3240, 110_729, 0xc65a_b8d4),
            (3241, 5_554_010, 0xf2aa_5e90),
            (3244, 4_181_761, 0x6d8c_6f8a),
            (3257, 4_649_660, 0xc7ca_0b55),
        ] {
            let mut s = bank.stream(index).unwrap();
            assert_eq!(s.frames(), frames);
            assert_eq!(s.rate(), 36_000);
            let mut hash = 0u32;
            for _ in 0..frames {
                for sample in s.next_frame().unwrap().unwrap() {
                    hash = hash
                        .wrapping_mul(31)
                        .wrapping_add((sample * 65536.) as i32 as u32);
                }
            }
            assert!(s.next_frame().unwrap().is_none());
            assert_eq!(hash, expected, "MPF sample {index}");
        }
    }
}
