//! Decoding stays outside the render loop. Movies use two short-lived FFmpeg
//! processes. The video queue has room for just three frames. Voice clips are
//! single streams in the user's indexed EA speech bank.
use rockport_runtime::{AudioOutput, AudioRender, MasterGain};
use std::{
    env,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant},
};

fn executable(var: &str, name: &str) -> Result<PathBuf, String> {
    if let Some(path) = env::var_os(var).map(PathBuf::from) {
        if path.is_absolute() && path.is_file() {
            return Ok(path);
        }
        return Err(format!("{var} must point to a local executable"));
    }
    let binary = format!("{name}{}", env::consts::EXE_SUFFIX);
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .map(|p| p.join(&binary))
        .find(|p| p.is_file())
        .or_else(|| bundled_decoder(name))
        .ok_or_else(|| format!("Set {var} to the full path of {binary} for playback"))
}

// Match the optional local tools found by tools/career-media.cmd even when
// launching the game directly. Do not search the working directory for EXEs.
#[cfg(windows)]
fn bundled_decoder(name: &str) -> Option<PathBuf> {
    match name {
        "vgmstream-cli" => {
            let exe = env::current_exe().ok()?;
            let target = exe.ancestors().find(|p| p.file_name().is_some_and(|n| n == "target"))?;
            let tool = target.join("m11-media/vgmstream/vgmstream-cli.exe");
            tool.is_file().then_some(tool)
        }
        "ffmpeg" => {
            let dir = PathBuf::from(env::var_os("ProgramFiles")?).join("Lenovo/LegionSpace");
            fs::read_dir(dir).ok()?.flatten()
                .map(|entry| entry.path().join("gamingai/services/editor/ffmpeg.exe"))
                .find(|p| p.is_file())
        }
        _ => None,
    }
}
#[cfg(not(windows))]
fn bundled_decoder(_: &str) -> Option<PathBuf> { None }

fn command(tool: &Path) -> Command {
    let mut cmd = Command::new(tool);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    cmd
}

struct Pipe(Child);
impl Drop for Pipe {
    fn drop(&mut self) {
        // Skipping a clip also releases a child blocked on a full stdout pipe.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn read<const N: usize>(data: &[u8], offset: usize) -> Result<[u8; N], String> {
    data.get(offset..offset.saturating_add(N))
        .and_then(|d| d.try_into().ok())
        .ok_or_else(|| "Truncated media record".to_string())
}
fn u32le(data: &[u8], offset: usize) -> Result<u32, String> {
    Ok(u32::from_le_bytes(read(data, offset)?))
}
fn u16le(data: &[u8], offset: usize) -> Result<u16, String> {
    Ok(u16::from_le_bytes(read(data, offset)?))
}

pub(super) fn bounded(mut reader: impl Read, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err("Media input too large".into());
    }
    Ok(bytes)
}

struct Pcm {
    data: Vec<u8>,
    rate: u32,
    channels: usize,
}
impl Pcm {
    fn wav(bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.get(..4) != Some(b"RIFF")
            || bytes.get(8..16) != Some(b"WAVEfmt ")
            || u32le(&bytes, 16)? != 16
            || u16le(&bytes, 20)? != 1
            || !matches!(u16le(&bytes, 22)?, 1 | 2)
            || u16le(&bytes, 34)? != 16
            || bytes.get(36..40) != Some(b"data")
            || u32le(&bytes, 40)? as usize != bytes.len() - 44
        {
            return Err("Expected PCM16 from the EA audio decoder".into());
        }
        let rate = u32le(&bytes, 24)?;
        if !(8000..=96000).contains(&rate) {
            return Err("Invalid voice sample rate".into());
        }
        Ok(Self {
            data: bytes[44..].to_vec(),
            rate,
            channels: usize::from(u16le(&bytes, 22)?),
        })
    }
    fn sample(&self, frame: usize, channel: usize) -> f32 {
        let i = (frame * self.channels + channel.min(self.channels - 1)) * 2;
        self.data
            .get(i..i + 2)
            .map_or(0., |b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.)
    }
    fn start(self, master: MasterGain) -> Result<(AudioOutput, Duration), String> {
        let duration = Duration::from_secs_f64(
            (self.data.len() / (2 * self.channels)) as f64 / self.rate as f64,
        );
        let output = AudioOutput::start_with_master(
            |rate| {
                Ok(Mixer {
                    step: self.rate as f64 / rate as f64,
                    pcm: self,
                    position: 0.,
                })
            },
            master,
        )?;
        Ok((output, duration))
    }
}
struct Mixer {
    pcm: Pcm,
    position: f64,
    step: f64,
}
impl AudioRender for Mixer {
    fn begin_buffer(&mut self) {}
    fn next_stereo(&mut self) -> [f32; 2] {
        let i = self.position as usize;
        let f = self.position.fract() as f32;
        self.position += self.step;
        [0, 1].map(|c| self.pcm.sample(i, c) * (1. - f) + self.pcm.sample(i + 1, c) * f)
    }
}

/// Entry 0x1a9 in the installed PC CellCall table. Each row contains a
/// big-endian 512 byte sector number and a two-byte (chapter, slot) key.
fn speech_range(idx: &[u8], chapter: u8, slot: u8) -> Result<(u64, usize), String> {
    if u32le(idx, 0)? != 1 || u32le(idx, 4)? < 2 || u32le(idx, 0x58)? != 0x1000000 {
        return Err("Incompatible speech index".into());
    }
    let ptr = u32le(idx, 0x60)? as usize;
    let size = u32le(idx, 0x5c)? as usize;
    let group = idx
        .get(ptr..ptr.saturating_add(size))
        .ok_or("Invalid speech group offset")?;
    if u16le(group, 0)? != 0x1a9 || group.get(4) != Some(&2) {
        return Err("CellCall group missing".into());
    }
    let count = usize::from(group[5]);
    let rows = group
        .get(12..12 + 4 * count)
        .ok_or("Invalid CellCall entry count")?;
    let base = u64::from(u32le(idx, 0x64)?);
    let limit = u64::from(u32le(idx, 0x74)?);
    let sector = |row: &[u8]| base + u64::from(u16::from_be_bytes([row[0], row[1]])) * 512;
    for (n, row) in rows.chunks_exact(4).enumerate() {
        if row[2..] == [chapter, slot] {
            let start = sector(row);
            let end = rows.get(4 * n + 4..4 * n + 8).map_or(limit, sector);
            if !(start < end && end <= limit && end - start <= 1024 * 1024) {
                return Err("Invalid voice stream length".into());
            }
            return Ok((start, (end - start) as usize));
        }
    }
    Err("Voice cue missing in this speech bank".into())
}

fn voice_data(root: &Path, chapter: u8, slot: u8) -> Result<Vec<u8>, String> {
    let base = root.join("SOUND/SPEECH");
    let idx = bounded(
        File::open(base.join("copspeech.idx")).map_err(|e| e.to_string())?,
        1024 * 1024,
    )?;
    let (start, size) = speech_range(&idx, chapter, slot)?;
    let mut bank = File::open(base.join("copspeech.big")).map_err(|e| e.to_string())?;
    bank.seek(SeekFrom::Start(start))
        .map_err(|e| e.to_string())?;
    let mut bytes = vec![0; size];
    bank.read_exact(&mut bytes).map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"SCHl") {
        return Err("Voice stream header missing".into());
    }
    Ok(bytes)
}

struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

// vgmstream identifies EA streams by extension and requires a seekable file.
fn decode_call(tool: &Path, bytes: &[u8]) -> Result<Pcm, String> {
    let path = env::temp_dir().join(format!("rockport-{}.asf", uuid::Uuid::new_v4()));
    let mut file = File::create_new(&path).map_err(|e| e.to_string())?;
    let temp = Temporary(path);
    let wrote = file.write_all(bytes);
    drop(file);
    wrote.map_err(|e| e.to_string())?;
    let mut child = Pipe(
        command(tool)
            .args(["-i", "-p", "-D", "2"])
            .arg(&temp.0)
            .spawn()
            .map_err(|e| e.to_string())?,
    );
    let out = bounded(child.0.stdout.take().unwrap(), 8 * 1024 * 1024)?;
    if !child.0.wait().map_err(|e| e.to_string())?.success() {
        return Err("Could not decode this EA audio stream".into());
    }
    Pcm::wav(out)
}

pub(super) struct Call {
    data: Receiver<Result<Pcm, String>>,
    output: Option<(AudioOutput, Instant)>,
    master: MasterGain,
}
impl Call {
    /// End group 0x4024, selector 20. The speech bank has a different index
    /// stride and sector unit. The supplied six-channel track is downmixed.
    pub fn ending(root: &Path, master: MasterGain) -> Result<(Self, f32), String> {
        let base = root.join("SOUND/STREAMS");
        let idx = bounded(
            File::open(base.join("NISAudio.idx")).map_err(|e| e.to_string())?,
            1024 * 1024,
        )?;
        let ptr = u32le(&idx, 0x70)? as usize;
        let first = u64::from(u32le(&idx, 0x74)?);
        let limit = u64::from(u32le(&idx, 0x84)?);
        if u16le(&idx, ptr)? != 0x4024 || idx.get(ptr + 4) != Some(&3) {
            return Err("No ending audio group".into());
        }
        let count = usize::from(*idx.get(ptr + 5).ok_or("Missing NIS stream count")?);
        let rows = idx
            .get(ptr + 12..ptr + 12 + count * 5)
            .ok_or("Truncated NIS stream list")?;
        let pos = rows
            .chunks_exact(5)
            .position(|row| row[2..] == [20, 13, 0])
            .ok_or("Missing ending selector")?;
        let start_at = |row: &[u8]| first + u64::from(u16::from_be_bytes([row[0], row[1]])) * 1024;
        let offset = start_at(&rows[5 * pos..]);
        let end = rows.get(5 * pos + 5..5 * pos + 10).map_or(limit, start_at);
        if offset >= end || end > limit || end - offset > 4 * 1024 * 1024 {
            return Err("Invalid ending audio boundaries".into());
        }
        let mut file = File::open(base.join("NISAudio.big")).map_err(|e| e.to_string())?;
        file.seek(SeekFrom::Start(offset))
            .map_err(|e| e.to_string())?;
        let mut data = vec![0; (end - offset) as usize];
        file.read_exact(&mut data).map_err(|e| e.to_string())?;
        if !data.starts_with(b"SCHl")
            || data.get(22..24) != Some(&[0x85, 3])
            || data.get(27..35) != Some(&[0x82, 1, 6, 0x84, 3, 0, 0xac, 0x44])
        {
            return Err("Unexpected ending audio header".into());
        }
        let seconds = u32::from_be_bytes([0, data[24], data[25], data[26]]) as f32 / 44100.;
        if !(1.0..=45.0).contains(&seconds) {
            return Err("Invalid ending audio duration".into());
        }
        let tool = executable("ROCKPORT_VGMSTREAM", "vgmstream-cli")?;
        Ok((Self::decode(tool, data, master), seconds))
    }
    pub fn new(root: &Path, chapter: u8, slot: u8, master: MasterGain) -> Result<Self, String> {
        let tool = executable("ROCKPORT_VGMSTREAM", "vgmstream-cli")?;
        let bytes = voice_data(root, chapter, slot)?;
        Ok(Self::decode(tool, bytes, master))
    }
    fn decode(tool: PathBuf, bytes: Vec<u8>, master: MasterGain) -> Self {
        let (tx, data) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(decode_call(&tool, &bytes));
        });
        Self {
            data,
            master,
            output: None,
        }
    }
    pub fn active(&mut self) -> Result<bool, String> {
        if let Some((_, until)) = &self.output {
            return Ok(Instant::now() < *until);
        }
        match self.data.try_recv() {
            Ok(data) => {
                let (output, duration) = data?.start(self.master.clone())?;
                self.output = Some((output, Instant::now() + duration));
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => return Err("Voice decoder stopped".into()),
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_invalid_sizes_before_allocating() {
        for n in 0..48 {
            let d = vec![0; n];
            assert!(speech_range(&d, 0, 0).is_err());
            assert!(Header::load(&d).is_err());
            assert!(Pcm::wav(d).is_err());
        }
        assert!(bounded(&[0u8; 32][..], 31).is_err());
        let mut idx = vec![0; 256];
        idx[0] = 1;
        idx[4] = 2;
        idx[0x5b] = 1;
        idx[0x60..0x64].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(speech_range(&idx, 0, 0).is_err());
    }

    #[test]
    fn mono_resampling_and_end_of_clip_silence() {
        let pcm = Pcm {
            data: vec![0, 64, 0, 0],
            rate: 24000,
            channels: 1,
        };
        let mut mixer = Mixer {
            pcm,
            position: 0.,
            step: 0.5,
        };
        assert_eq!(mixer.next_stereo(), [0.5; 2]);
        assert_eq!(mixer.next_stereo(), [0.25; 2]);
        assert_eq!(mixer.next_stereo(), [0.; 2]);
        assert_eq!(mixer.next_stereo(), [0.; 2]);
        assert_eq!(mixer.next_stereo(), [0.; 2]);
    }

    #[test]
    #[ignore = "requires original PC bank and ROCKPORT_VGMSTREAM"]
    fn decode_all_phone_recordings() {
        let root = PathBuf::from(env::var_os("NFS_MW_ROOT").unwrap());
        let tool = executable("ROCKPORT_VGMSTREAM", "vgmstream-cli").unwrap();
        let mut count = 0;
        for (chapter, bank) in super::super::cues::BANKS.iter().enumerate() {
            for (slot, &id) in bank.iter().enumerate() {
                if id == 0 {
                    continue;
                }
                let input = voice_data(&root, chapter as u8, slot as u8).unwrap();
                let pcm = decode_call(&tool, &input).unwrap();
                assert_eq!(pcm.rate, 24000);
                assert!(pcm.data.len() > 48000);
                assert!(pcm.data.iter().any(|&b| b != 0));
                count += 1;
            }
        }
        assert_eq!(count, 97);
    }

    #[test]
    #[ignore = "requires original PC movies and ROCKPORT_FFMPEG"]
    fn decode_movie_frames_and_soundtracks() {
        let root = PathBuf::from(env::var_os("NFS_MW_ROOT").unwrap());
        let media = super::super::Media::load(&root, MasterGain::new(0.));
        assert_eq!(media.movies.len(), 32);
        for (name, path) in &media.movies {
            let movie = Movie::new(path, media.master.clone()).unwrap();
            assert_eq!(movie.header.size, [1024, 512]);
            assert_eq!(movie.header.fps, 25.);
            let frame = movie
                .frames
                .recv_timeout(Duration::from_secs(15))
                .unwrap()
                .unwrap();
            assert_eq!(frame.len(), 1024 * 512 * 4);
            let pcm = movie
                .audio
                .recv_timeout(Duration::from_secs(15))
                .unwrap()
                .unwrap();
            let duration = pcm.data.len() as f64 / 192000.;
            let expected = movie.header.count as f64 / movie.header.fps;
            assert!(
                duration > 0. && (duration - expected).abs() < 3.0,
                "{name}: {duration} vs {expected}"
            );
        }
    }
}

struct Header {
    size: [usize; 2],
    fps: f64,
    count: usize,
}
impl Header {
    fn load(data: &[u8]) -> Result<Self, String> {
        if !data.starts_with(b"MVhd") || data.get(8..12) != Some(b"06PV") || u32le(data, 4)? != 32 {
            return Err("Unsupported movie header".into());
        }
        let size = [u16le(data, 12)? as usize, u16le(data, 14)? as usize];
        let count = u32le(data, 16)? as usize;
        let fps = f64::from(u32le(data, 24)?) / f64::from(u32le(data, 28)?);
        if size.iter().any(|n| !(1..=2048).contains(n))
            || !(1.0..=60.0).contains(&fps)
            || count == 0
            || count as f64 / fps > 300.
        {
            return Err("Invalid movie dimensions or timing".into());
        }
        Ok(Self { size, count, fps })
    }
}

pub(super) struct Movie {
    header: Header,
    frames: Receiver<Result<Vec<u8>, String>>,
    audio: Receiver<Result<Pcm, String>>,
    start: Option<Instant>,
    master: MasterGain,
    next: usize,
    _workers: [Pipe; 2],
    output: Option<AudioOutput>,
    pub texture: Option<egui::TextureHandle>,
    pub audio_error: Option<String>,
}

fn launch(tool: &Path, path: &Path, args: &[&str]) -> Result<Pipe, String> {
    command(tool)
        .args(["-v", "error", "-nostdin", "-threads", "2", "-f", "ea", "-i"])
        .arg(path)
        .args(args)
        .arg("pipe:1")
        .spawn()
        .map(Pipe)
        .map_err(|e| e.to_string())
}

impl Movie {
    pub fn new(path: &Path, master: MasterGain) -> Result<Self, String> {
        let tool = executable("ROCKPORT_FFMPEG", "ffmpeg")?;
        let mut data = [0; 32];
        File::open(path)
            .and_then(|mut file| file.read_exact(&mut data))
            .map_err(|e| e.to_string())?;
        let header = Header::load(&data)?;
        let mut v = launch(
            &tool,
            path,
            &["-an", "-pix_fmt", "rgba", "-threads", "1", "-f", "rawvideo"],
        )?;
        let mut a = launch(
            &tool,
            path,
            &["-vn", "-ac", "2", "-ar", "48000", "-f", "s16le"],
        )?;
        let mut pixels = v.0.stdout.take().unwrap();
        let samples = a.0.stdout.take().unwrap();
        let (tx, frames) = mpsc::sync_channel(3);
        let (atx, audio) = mpsc::channel();
        let len = 4 * header.size[0] * header.size[1];
        let count = header.count;
        thread::spawn(move || {
            for _ in 0..count {
                let mut data = vec![0; len];
                if let Err(e) = pixels.read_exact(&mut data) {
                    let _ = tx.send(Err(format!("Video stream ended early ({e})")));
                    break;
                }
                if tx.send(Ok(data)).is_err() {
                    break;
                }
            }
        });
        thread::spawn(move || {
            let pcm = bounded(samples, 60 * 1024 * 1024).and_then(|data| {
                if data.is_empty() || data.len() % 4 != 0 {
                    return Err("Movie audio decoder failed".into());
                }
                Ok(Pcm {
                    data,
                    rate: 48000,
                    channels: 2,
                })
            });
            let _ = atx.send(pcm);
        });
        Ok(Self {
            header,
            frames,
            audio,
            start: None,
            master,
            next: 0,
            _workers: [v, a],
            output: None,
            texture: None,
            audio_error: None,
        })
    }
    pub fn seconds(&self) -> f64 {
        self.start.map_or(0., |t| t.elapsed().as_secs_f64())
    }
    pub fn advance(&mut self, ctx: &egui::Context) -> Result<bool, String> {
        let frame = (self.seconds() * self.header.fps) as usize;
        if frame >= self.header.count {
            return Ok(false);
        }
        let mut newest = None;
        while self.next <= frame {
            match self.frames.try_recv() {
                Ok(data) => {
                    newest = Some(data?);
                    self.next += 1
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Err("Video decoder stopped".into()),
            }
        }
        if let Some(bytes) = newest {
            let image = egui::ColorImage::from_rgba_unmultiplied(self.header.size, &bytes);
            if let Some(texture) = &mut self.texture {
                texture.set(image, egui::TextureOptions::LINEAR)
            } else {
                self.texture =
                    Some(ctx.load_texture("Career movie", image, egui::TextureOptions::LINEAR))
            }
        }
        if self.texture.is_some() && self.start.is_none() {
            let pcm = match self.audio.try_recv() {
                Ok(pcm) => pcm,
                Err(TryRecvError::Empty) => return Ok(true),
                Err(TryRecvError::Disconnected) => Err("Audio decoder stopped".into()),
            };
            match pcm.and_then(|pcm| pcm.start(self.master.clone())) {
                Ok((output, _)) => self.output = Some(output),
                Err(e) => self.audio_error = Some(e),
            }
            self.start = Some(Instant::now());
        }
        Ok(true)
    }
}
