//! Player preferences live outside career save data. Build the controls and
//! handle edits through the same table so a row cannot drift from its target.
mod language;
mod sound;
pub use language::translate;
pub use sound::{Cue, Scene, TRACKS};
use sound::Usage;

use nfsmw_render::{graphics::Quality, hud::HudState, ColorGrading, DrivingFrame, Renderer};
use rockport_desktop::driving::Controller;
use rockport_document::Document;
use rockport_runtime::{drive::Drive, racing, session::RuntimeSession, MasterGain};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use winit::{
    dpi::PhysicalSize,
    keyboard::KeyCode,
    window::{Fullscreen, Window},
};

pub const CATEGORIES: &[&str] = &[
    "Game",
    "Driving",
    "Controls",
    "Graphics",
    "Audio",
    "Accessibility",
    "Language",
    "EA Trax",
];
pub const TRAX: usize = 7;
const SIZES: &[(u32, u32)] = &[
    (960, 540),
    (1280, 720),
    (1440, 900),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3440, 1440),
    (3840, 2160),
];
const FPS: &[u64] = &[0, 30, 60, 90, 120, 144, 165, 240];
const DISTANCE: &[f32] = &[180., 300., 500., 850., f32::INFINITY];
const KEYS: [(&str, KeyCode); 11] = {
    use KeyCode::*;
    [
        ("Accelerate", KeyW),
        ("Brake / Reverse", KeyS),
        ("Steer left", KeyA),
        ("Steer right", KeyD),
        ("Handbrake", Space),
        ("Shift down", KeyQ),
        ("Shift up", KeyE),
        ("Look left", KeyJ),
        ("Look back", KeyK),
        ("Look right", KeyL),
        ("Nitrous", ShiftLeft),
    ]
};

// Keep the previous ten bindings, including players who already assigned Shift.
fn read_bindings<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[KeyCode; KEYS.len()], D::Error> {
    let mut keys = Vec::<KeyCode>::deserialize(d)?;
    if keys.len() == KEYS.len() - 1 {
        let next = [KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::KeyN]
            .into_iter()
            .chain(KEYS.map(|(_, k)| k))
            .find(|k| !keys.contains(k))
            .unwrap();
        keys.push(next);
    }
    keys.try_into()
        .map_err(|_| serde::de::Error::custom("Unexpected key binding count"))
}

pub struct Row {
    pub label: &'static str,
    pub value: String,
    pub slider: Option<f32>,
    pub help: &'static str,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Preferences {
    difficulty: usize,
    hud: bool,
    map: bool,
    subtitles: bool,
    modern: bool,
    automatic: bool,
    steering: u16,
    deadzone: u16,
    vibration: bool,
    swap: bool,
    #[serde(deserialize_with = "read_bindings")]
    bindings: [KeyCode; KEYS.len()],
    fullscreen: bool,
    resolution: usize,
    fps: usize,
    vsync: bool,
    texture: usize,
    quality: usize,
    color_grading: usize,
    grading_intensity: u16,
    rain: usize,
    wet_reflections: usize,
    spray: usize,
    shadows: u16,
    reflections: u16,
    lighting: u16,
    vegetation: u16,
    distance: usize,
    preset: usize,
    streaming: usize,
    detail: usize,
    fog: bool,
    particles: bool,
    bloom: u16,
    occlusion: u16,
    exposure: u16,
    master: u16,
    engine: u16,
    effects: u16,
    music: u16,
    playlist: [Usage; TRACKS.len()],
    speech: u16,
    scanner: u16,
    motion: bool,
    shake: bool,
    blur: bool,
    text: u16,
    spanish: bool,
    language: String,
    voices: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            difficulty: 1,
            hud: true,
            map: true,
            subtitles: true,
            modern: true,
            automatic: true,
            steering: 100,
            deadzone: 15,
            vibration: true,
            swap: false,
            bindings: KEYS.map(|(_, key)| key),
            fullscreen: false,
            resolution: 1,
            fps: 2,
            vsync: true,
            texture: 2,
            quality: 1,
            color_grading: 0,
            grading_intensity: 100,
            rain: 1,
            wet_reflections: 1,
            spray: 1,
            shadows: 280,
            reflections: 100,
            lighting: 360,
            vegetation: 100,
            distance: DISTANCE.len() - 1,
            preset: 1,
            streaming: 1,
            detail: 1,
            fog: true,
            particles: true,
            bloom: 12,
            occlusion: 80,
            exposure: 100,
            master: 55,
            engine: 100,
            effects: 100,
            music: 50,
            playlist: TRACKS.map(|t| t.usage),
            speech: 100,
            scanner: 100,
            motion: true,
            shake: true,
            blur: true,
            text: 100,
            spanish: false,
            language: "English".to_string(),
            voices: "English".to_string(),
        }
    }
}

#[derive(Default)]
struct Locales {
    text: Vec<&'static str>,
    voices: Vec<&'static str>,
}

#[derive(Default)]
struct Panel {
    rows: Vec<Row>,
    edit: Option<(usize, i32)>,
    capture: Option<usize>,
}
impl Panel {
    fn direction(&self) -> Option<i32> {
        self.edit
            .filter(|(i, _)| *i == self.rows.len())
            .map(|(_, d)| if d < 0 { -1 } else { 1 })
    }
    fn select(
        &mut self,
        label: &'static str,
        index: &mut usize,
        labels: &[&str],
        help: &'static str,
    ) {
        if labels.len() < 2 {
            return;
        }
        *index = (*index).min(labels.len() - 1);
        if let Some(d) = self.direction() {
            *index = (*index as i32 + d).rem_euclid(labels.len() as i32) as usize;
        }
        self.rows.push(Row {
            label,
            value: labels[*index].to_string(),
            slider: None,
            help,
        });
    }
    fn toggle(&mut self, label: &'static str, field: &mut bool, help: &'static str) {
        self.switch(label, field, ["Off", "On"], help)
    }
    fn switch(
        &mut self,
        label: &'static str,
        field: &mut bool,
        values: [&str; 2],
        help: &'static str,
    ) {
        let mut i = usize::from(*field);
        self.select(label, &mut i, &values, help);
        *field = i != 0;
    }
    fn language(
        &mut self,
        label: &'static str,
        field: &mut String,
        values: &[&str],
        help: &'static str,
    ) {
        if values.is_empty() {
            return;
        }
        let mut i = values.iter().position(|v| *v == *field).unwrap_or(0);
        self.select(label, &mut i, values, help);
        *field = values[i].to_owned();
    }
    fn slider(
        &mut self,
        label: &'static str,
        field: &mut u16,
        [lo, hi, step]: [u16; 3],
        unit: &str,
        help: &'static str,
    ) {
        *field = (*field).clamp(lo, hi);
        if let Some(direction) = self.direction() {
            *field = (*field as i32 + direction * step as i32).clamp(lo as i32, hi as i32) as u16;
        }
        self.rows.push(Row {
            label,
            value: format!("{field}{unit}"),
            slider: Some((*field - lo) as f32 / (hi - lo) as f32),
            help,
        });
    }
    fn mix(&mut self, label: &'static str, field: &mut u16, help: &'static str) {
        self.slider(label, field, [0, 100, 5], "%", help)
    }
}

impl Preferences {
    fn panel(
        &mut self,
        tab: usize,
        edit: Option<(usize, i32)>,
        capture: Option<usize>,
        locales: &Locales,
    ) -> Panel {
        let mut p = Panel {
            edit,
            ..Default::default()
        };
        match tab {
            0 => {
                p.select(
                    "Difficulty",
                    &mut self.difficulty,
                    &["Easy", "Normal", "Hard"],
                    "Opponent skill from the next race onward.",
                );
                p.toggle(
                    "HUD",
                    &mut self.hud,
                    "Show instruments, event information and pursuit alerts while driving.",
                );
                p.toggle(
                    "Minimap",
                    &mut self.map,
                    "Show the radar and route while the HUD is visible.",
                );
                p.toggle(
                    "Subtitles",
                    &mut self.subtitles,
                    "Display timed text for story movies with installed captions.",
                );
            }
            1 => {
                p.switch("Chase camera",&mut self.modern,["Classic","Modern"],"Classic follows the original rig. Modern smooths turns and follows the road grade.");
                p.switch(
                    "Transmission",
                    &mut self.automatic,
                    ["Manual", "Automatic"],
                    "Applies on the next drive. Drag races always use manual shifting.",
                );
                #[cfg(windows)]
                p.slider(
                    "Steering sensitivity",
                    &mut self.steering,
                    [50, 150, 5],
                    "%",
                    "Higher sensitivity turns faster near the center of the left stick.",
                );
            }
            2 => {
                #[cfg(windows)]
                {
                    p.switch(
                        "Controller pedals",
                        &mut self.swap,
                        ["RT gas", "LT gas"],
                        "Swap pedals. Hold B for nitrous, X for handbrake, Y to look back. LB / RB shift.",
                    );
                    p.slider(
                        "Stick deadzone",
                        &mut self.deadzone,
                        [0, 45, 1],
                        "%",
                        "Ignore small left-stick inputs when steering.",
                    );
                    p.toggle(
                        "Vibration",
                        &mut self.vibration,
                        "Feel impacts and handbrake slides on supported gamepads.",
                    );
                }
                for (i, (label, _)) in KEYS.iter().enumerate() {
                    if p.direction().is_some() {
                        p.capture = Some(i);
                    }
                    let value = if capture == Some(i) {
                        "Press key".to_owned()
                    } else {
                        format!("{:?}", self.bindings[i])
                            .trim_start_matches("Key")
                            .trim_start_matches("Digit")
                            .to_owned()
                    };
                    p.rows.push(Row {
                        label,
                        value,
                        slider: None,
                        help: if capture == Some(i) {
                            "Press a keyboard key or Esc to cancel. An existing binding will swap."
                        } else {
                            "Select to rebind. Arrow keys remain available for driving."
                        },
                    });
                }
            }
            3 => {
                p.switch(
                    "Display mode",
                    &mut self.fullscreen,
                    ["Windowed", "Borderless"],
                    "Borderless uses your desktop resolution.",
                );
                let options = SIZES
                    .iter()
                    .map(|(w, h)| format!("{w} x {h}"))
                    .collect::<Vec<_>>();
                if p.direction().is_some() {
                    self.fullscreen = false;
                }
                p.select(
                    "Window resolution",
                    &mut self.resolution,
                    &options.iter().map(String::as_str).collect::<Vec<_>>(),
                    "Set the window size in physical pixels. Changing it returns to windowed mode.",
                );
                p.select(
                    "Frame limit",
                    &mut self.fps,
                    &["Unlimited", "30", "60", "90", "120", "144", "165", "240"],
                    "Limit presentation frames per second without changing simulation timing.",
                );
                p.toggle(
                    "VSync",
                    &mut self.vsync,
                    "Synchronize presentation to the display to prevent tearing.",
                );
                let tiers = ["Balanced", "High", "Ultra"];
                let apply = p.direction().is_some();
                p.select(
                    "Graphics preset",
                    &mut self.preset,
                    &tiers,
                    "Apply a starting point for scenery, lighting and streaming.",
                );
                if apply {
                    let i = self.preset;
                    self.quality = [1, 1, 2][i];
                    self.texture = 2;
                    self.shadows = [200, 280, 400][i];
                    self.lighting = [260, 360, 480][i];
                    self.wet_reflections = i;
                    self.vegetation = [80, 100, 130][i];
                    self.distance = i + 2;
                    self.streaming = i;
                    self.detail = i;
                    self.fog = true;
                }
                p.select(
                    "World detail",
                    &mut self.detail,
                    &tiers,
                    "Set the distance for small architectural details.",
                );
                p.select(
                    "Streaming quality",
                    &mut self.streaming,
                    &tiers,
                    "Predict roads three, four or five seconds ahead.",
                );
                p.toggle(
                    "Atmospheric fog",
                    &mut self.fog,
                    "Blend distant scenery into the sky and weather.",
                );
                p.select(
                    "Texture quality",
                    &mut self.texture,
                    &["Low", "Medium", "High"],
                    "Set base texture detail for road and vehicle surfaces.",
                );
                p.select(
                    "Lighting quality",
                    &mut self.quality,
                    &["Low", "Balanced", "High"],
                    "Low disables sun shadows, ambient occlusion and bloom.",
                );
                p.select(
                    "Color grading",
                    &mut self.color_grading,
                    &ColorGrading::ALL.map(ColorGrading::label),
                    "Classic adds golden light. Remastered keeps more of the natural colors.",
                );
                p.mix(
                    "Grading intensity",
                    &mut self.grading_intensity,
                    "Adjust the strength of either 2005 preset. At 0%, colors match Modern.",
                );
                p.slider(
                    "Shadow range",
                    &mut self.shadows,
                    [80, 400, 20],
                    " m",
                    "Distance to the end of sunlight shadows on Balanced or High.",
                );
                p.slider(
                    "Reflections",
                    &mut self.reflections,
                    [0, 200, 10],
                    "%",
                    "Intensity of reflected light on world and vehicle surfaces.",
                );
                p.slider(
                    "Light range",
                    &mut self.lighting,
                    [100, 480, 20],
                    " m",
                    "Set the distance at which street lights activate.",
                );
                p.slider(
                    "Vegetation",
                    &mut self.vegetation,
                    [0, 200, 10],
                    "%",
                    "Change the density of ground cover along the road.",
                );
                p.select(
                    "Render distance",
                    &mut self.distance,
                    &["180 m", "300 m", "500 m", "850 m", "Full"],
                    "Limit visible streamed scenery. Road physics and traffic stay active.",
                );
                p.toggle(
                    "Particles",
                    &mut self.particles,
                    "Show rain, tire spray, smoke, sparks and impact effects.",
                );
                p.select(
                    "Rain quality",
                    &mut self.rain,
                    &["Low", "Balanced", "High"],
                    "Set the number of falling drops without changing rainfall or surface wetness.",
                );
                p.select(
                    "Wet reflections",
                    &mut self.wet_reflections,
                    &["Low", "Balanced", "High"],
                    "Set the detail of wet road reflections. Screen reflections require Balanced or High lighting.",
                );
                p.select(
                    "Spray quality",
                    &mut self.spray,
                    &["Low", "Balanced", "High"],
                    "Set the number of tire spray particles and raindrop splashes.",
                );
                p.slider(
                    "Bloom",
                    &mut self.bloom,
                    [0, 50, 2],
                    "%",
                    "Adjust the glow of bright lights on Balanced or High.",
                );
                p.slider(
                    "Ambient occlusion",
                    &mut self.occlusion,
                    [0, 150, 5],
                    "%",
                    "Contact shading in the driving view on Balanced or High.",
                );
                p.slider(
                    "Exposure",
                    &mut self.exposure,
                    [50, 175, 5],
                    "%",
                    "Set overall brightness in the driving view.",
                );
            }
            4 => {
                p.mix(
                    "Master volume",
                    &mut self.master,
                    "Adjust all sound, including movies and menu audio.",
                );
                p.mix(
                    "Engine",
                    &mut self.engine,
                    "Adjust engine and transmission volume.",
                );
                p.mix(
                    "Effects",
                    &mut self.effects,
                    "Adjust rain, tires, impacts, traffic and menu feedback.",
                );
                p.mix(
                    "Music",
                    &mut self.music,
                    "Adjust EA Trax and the pursuit score. Press F8 to skip a song.",
                );
                p.mix(
                    "Dialogue",
                    &mut self.speech,
                    "Adjust phone calls and the full soundtrack of story movies.",
                );
                p.mix(
                    "Police scanner",
                    &mut self.scanner,
                    "Set police radio volume independently of the car.",
                );
            }
            5 => {
                p.slider(
                    "Text size",
                    &mut self.text,
                    [90, 120, 5],
                    "%",
                    "Adjust menu text for easier reading.",
                );
                p.toggle(
                    "Menu motion",
                    &mut self.motion,
                    "Enable animated menu transitions.",
                );
                p.toggle(
                    "Camera shake",
                    &mut self.shake,
                    "Disable banking, road bounce and acceleration jolts on the Modern camera.",
                );
                p.toggle(
                    "Motion blur",
                    &mut self.blur,
                    "Apply high-speed motion blur to scenery in Modern chase view.",
                );
            }
            6 => {
                p.switch(
                    "Menu language",
                    &mut self.spanish,
                    ["English", "Español"],
                    "Change the menu labels. Career text and movie audio are separate.",
                );
                p.language(
                    "Career text",
                    &mut self.language,
                    &locales.text,
                    "Choose the installed text for inbox messages, movie subtitles and credits.",
                );
                p.language("Movie audio",&mut self.voices,&locales.voices,"Choose the soundtrack for upcoming movies. Phone calls use the installed speech bank.");
            }
            TRAX => {
                const MODES: [Usage; 4] = [Usage::Menu, Usage::Game, Usage::Both, Usage::Off];
                for (track, usage) in TRACKS.iter().zip(&mut self.playlist) {
                    let mut index = *usage as usize;
                    p.select(track.title, &mut index, &["Menus", "Driving", "Both", "Off"],
                        "Select a song to listen. Use left and right to choose where it plays.");
                    *usage = MODES[index];
                }
            }
            _ => {}
        }
        p
    }

    fn read(path: &Path) -> Result<Self, String> {
        let bytes = match fs::read(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result.map_err(|e| e.to_string())?,
        };
        let mut p: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        for tab in 0..CATEGORIES.len() {
            p.panel(tab, None, None, &Locales::default());
        }
        if p.bindings
            .iter()
            .enumerate()
            .any(|(i, k)| reserved(*k) || p.bindings[..i].contains(k))
        {
            p.bindings = Self::default().bindings;
        }
        Ok(p)
    }

    fn write(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = fs::File::create(&temp)?;
        f.write_all(&serde_json::to_vec_pretty(self)?)?;
        f.sync_all()?;
        drop(f);
        fs::rename(temp, path)
    }
}

fn reserved(key: KeyCode) -> bool {
    use KeyCode::*;
    matches!(
        key,
        Escape
            | F12
            | F8
            | MediaTrackNext
            | Enter
            | Backspace
            | KeyR
            | KeyM
            | ArrowUp
            | ArrowDown
            | ArrowLeft
            | ArrowRight
            | F35
    )
}
fn fraction(v: u16) -> f32 {
    v as f32 / 100.
}

pub struct Settings {
    prefs: Preferences,
    path: PathBuf,
    locales: Locales,
    capture: Option<usize>,
    display: Option<(bool, usize)>,
    master: MasterGain,
    dialogue: MasterGain,
    sound: Option<sound::Sound>,
    pub error: Option<String>,
}
impl Settings {
    pub fn load(root: &Path) -> Self {
        let path = std::env::var_os("ROCKPORT_PROFILE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".rockport"))
            .join("settings.json");
        let mut s = Self::read(path);
        match sound::Sound::start(s.master.clone(), root) {
            Ok(sound) => s.sound = Some(sound),
            Err(e) => eprintln!("Menu audio unavailable: {e}"),
        }
        s.levels();
        s
    }
    pub(super) fn read(path: PathBuf) -> Self {
        let mut error = None;
        let prefs = Preferences::read(&path).unwrap_or_else(|e| {
            error = Some(format!("Could not read player preferences. {e}"));
            Preferences::default()
        });
        let master = MasterGain::new(fraction(prefs.master));
        let dialogue = MasterGain::new(master.get() * fraction(prefs.speech));
        Self {
            prefs,
            path,
            locales: Locales::default(),
            capture: None,
            display: None,
            master,
            dialogue,
            sound: None,
            error,
        }
    }
    pub fn locales(&mut self, root: &Path) {
        let (text, voices) = rockport_media::locales(root);
        self.locales = Locales { text, voices };
        self.prefs.panel(6, None, None, &self.locales);
    }
    pub fn language(&self) -> &str {
        &self.prefs.language
    }
    pub fn spanish(&self) -> bool {
        self.prefs.spanish
    }
    pub fn voices(&self) -> &str {
        &self.prefs.voices
    }
    pub fn rows(&self, tab: usize) -> Vec<Row> {
        self.prefs
            .clone()
            .panel(tab, None, self.capture, &self.locales)
            .rows
    }
    pub fn adjust(&mut self, tab: usize, row: usize, delta: i32) {
        if self.binding() {
            return;
        }
        let previous = self.prefs.clone();
        self.capture = self
            .prefs
            .panel(tab, Some((row, delta)), None, &self.locales)
            .capture;
        if self.prefs != previous {
            self.commit();
        }
    }
    pub fn binding(&self) -> bool {
        self.capture.is_some()
    }
    pub fn capture(&mut self, key: KeyCode) {
        let Some(i) = self.capture.take() else { return };
        if key == KeyCode::Escape {
            return;
        }
        if reserved(key) {
            self.error = Some("That key is reserved for navigation or driving.".to_owned());
            return;
        }
        let keys = &mut self.prefs.bindings;
        if let Some(j) = keys.iter().position(|k| *k == key) {
            keys.swap(i, j);
        } else {
            keys[i] = key;
        }
        self.commit();
    }
    pub fn key(&self, key: KeyCode) -> KeyCode {
        if let Some(i) = self.prefs.bindings.iter().position(|k| *k == key) {
            KEYS[i].1
        } else if KEYS.iter().any(|(_, k)| *k == key) {
            KeyCode::F35 // inert in the shared driving input adapter
        } else {
            key
        }
    }
    pub fn nitrous_key(&self) -> String {
        let index = KEYS
            .iter()
            .position(|(_, key)| *key == KeyCode::ShiftLeft)
            .unwrap();
        match self.prefs.bindings[index] {
            KeyCode::ShiftLeft => "Left Shift".into(),
            KeyCode::ShiftRight => "Right Shift".into(),
            key => format!("{key:?}")
                .trim_start_matches("Key")
                .trim_start_matches("Digit")
                .to_owned(),
        }
    }
    fn commit(&mut self) {
        self.levels();
        if let Err(e) = self.prefs.write(&self.path) {
            self.error = Some(format!("Could not save preferences. {e}"));
        }
    }
    fn levels(&self) {
        self.master.set(fraction(self.prefs.master));
        self.dialogue
            .set(self.master.get() * fraction(self.prefs.speech));
        if let Some(sound) = &self.sound {
            sound.levels(fraction(self.prefs.music), fraction(self.prefs.effects), self.prefs.playlist);
        }
    }
    pub fn master(&self) -> MasterGain {
        self.master.clone()
    }
    pub fn dialogue(&self) -> MasterGain {
        self.dialogue.clone()
    }
    pub fn cue(&self, cue: Cue) {
        if let Some(sound) = &self.sound {
            sound.cue(cue);
        }
    }
    pub fn music(&self, active: bool) {
        if let Some(sound) = &self.sound {
            sound.music(active);
        }
    }
    pub fn update_music(&mut self, scene: Scene, session: Option<&RuntimeSession<Drive>>, trax: bool, duck: bool) {
        if let Some(sound) = &mut self.sound {
            sound.update(scene, session, trax, duck);
        }
    }
    pub fn skip_song(&self) {
        if let Some(sound) = &self.sound {
            sound.skip();
        }
    }
    pub fn listen(&self, index: usize) {
        if let Some(sound) = &self.sound {
            sound.listen(index);
        }
    }
    pub fn now_playing(&self) -> Option<usize> {
        self.sound.as_ref().and_then(sound::Sound::current)
    }
    pub fn music_available(&self) -> bool {
        self.sound.as_ref().is_some_and(|s| !s.failed())
    }
    #[cfg(debug_assertions)]
    pub fn music_stats(&self) -> String {
        self.sound.as_ref().map_or_else(|| "No audio device".into(), sound::Sound::stats)
    }
    pub fn motion(&self) -> bool {
        self.prefs.motion
    }
    pub fn text_scale(&self) -> f32 {
        fraction(self.prefs.text)
    }
    pub fn automatic(&self) -> bool {
        self.prefs.automatic
    }
    pub fn hud_visible(&self) -> bool {
        self.prefs.hud
    }
    pub fn subtitles(&self) -> bool {
        self.prefs.subtitles
    }
    pub fn frame_interval(&self) -> Option<Duration> {
        let limit = FPS[self.prefs.fps];
        (limit > 0).then(|| Duration::from_nanos(1_000_000_000 / limit))
    }
    pub fn controller(&self, controller: &mut Controller) {
        let p = &self.prefs;
        controller.configure(
            fraction(p.deadzone),
            1. / fraction(p.steering),
            p.swap,
            p.vibration,
        );
    }
    pub fn document(&self, document: &mut Document) {
        if let Some(race) = document
            .project
            .extra
            .get_mut(racing::FIELD)
            .and_then(serde_json::Value::as_object_mut)
        {
            let difficulty = [
                racing::Difficulty::Easy,
                racing::Difficulty::Normal,
                racing::Difficulty::Hard,
            ][self.prefs.difficulty];
            race.insert("difficulty".into(), serde_json::json!(difficulty));
        }
    }
    pub fn session(&self, s: &mut RuntimeSession<Drive>) {
        let p = &self.prefs;
        s.set_stream_horizon(3. + p.streaming as f32);
        s.set_modern_chase(p.modern);
        s.stabilize_camera(!p.shake);
        s.set_submix(fraction(p.engine), fraction(p.effects), fraction(p.scanner));
    }
    pub fn hud(&self, h: &mut HudState) {
        if !self.prefs.map {
            h.map = None;
        }
    }
    pub fn frame(&self, frame: &mut DrivingFrame) {
        if !self.prefs.blur {
            frame.camera_motion = None;
        }
    }
    pub fn apply(&mut self, window: &Window, renderer: &mut Renderer) {
        let p = &self.prefs;
        let display = (p.fullscreen, p.resolution);
        if self.display != Some(display) {
            if p.fullscreen {
                window.set_fullscreen(Some(Fullscreen::Borderless(window.current_monitor())));
            } else {
                if window.fullscreen().is_some() {
                    window.set_fullscreen(None);
                }
                let (w, h) = SIZES[p.resolution];
                let _ = window.request_inner_size(PhysicalSize::new(w, h));
            }
            self.display = Some(display);
        }
        renderer.set_hud_visible(p.hud);
        renderer.set_vsync(p.vsync);
        // A cold title screen can start before the world shaders finish.
        // The host reapplies settings on world activation.
        if let Some(g) = renderer.graphics_if_ready() {
            renderer.set_graphics(self.graphics(g));
        }
    }
    fn graphics(
        &self,
        mut g: nfsmw_render::graphics::GraphicsSettings,
    ) -> nfsmw_render::graphics::GraphicsSettings {
        let p = &self.prefs;
        let levels = [Quality::Low, Quality::Balanced, Quality::High];
        g.quality = levels[p.quality];
        g.color_grading = ColorGrading::ALL[p.color_grading];
        g.grading_intensity = fraction(p.grading_intensity);
        g.weather.rain_quality = levels[p.rain];
        g.weather.reflection_quality = levels[p.wet_reflections];
        g.weather.particle_quality = levels[p.spray];
        g.atmospheric_fog = p.fog;
        g.detail_distance = [95., 145., 200.][p.detail];
        g.texture_bias = [2., 1., 0.][p.texture];
        g.shadow_distance = p.shadows as f32;
        g.reflections = fraction(p.reflections);
        g.lighting_distance = p.lighting as f32;
        g.vegetation_density = fraction(p.vegetation);
        g.scenery_distance = DISTANCE[p.distance];
        g.particles = p.particles;
        g.bloom = fraction(p.bloom);
        g.occlusion = fraction(p.occlusion);
        g.exposure = fraction(p.exposure);
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rockport_desktop::InputState;
    fn scratch() -> PathBuf {
        std::env::temp_dir().join(format!("rockport-settings-{}.json", uuid::Uuid::new_v4()))
    }
    fn index(settings: &Settings, tab: usize, label: &str) -> usize {
        settings
            .rows(tab)
            .iter()
            .position(|row| row.label == label)
            .unwrap()
    }

    #[test]
    fn every_option_edits_the_persisted_field_and_survives_restart() {
        let path = scratch();
        let mut s = Settings::read(path.clone());
        s.locales = Locales {
            text: vec!["English", "German"],
            voices: vec!["English", "Spanish"],
        };
        for tab in 0..CATEGORIES.len() {
            let rows = s.rows(tab);
            assert!(!rows.is_empty());
            for (i, row) in rows.iter().enumerate() {
                assert!(!row.help.is_empty() && !row.value.is_empty());
                assert!(row.slider.is_none_or(|v| (0.0..=1.0).contains(&v)));
                let before = s.prefs.clone();
                // A preset can change the remaining sliders during this loop.
                s.adjust(
                    tab,
                    i,
                    if s.rows(tab)[i].slider == Some(1.) {
                        -1
                    } else {
                        1
                    },
                );
                if s.binding() {
                    s.capture(KeyCode::KeyO);
                }
                assert_ne!(before, s.prefs, "{}", row.label);
                assert_eq!(Preferences::read(&path).unwrap(), s.prefs, "{}", row.label);
            }
        }
        let restored = Settings::read(path.clone());
        assert_eq!(restored.prefs, s.prefs);
        assert_eq!(restored.master().get(), s.master().get());
        assert_eq!(restored.dialogue().get(), s.dialogue().get());
        assert_eq!(restored.language(), "German");
        assert_eq!(restored.voices(), "Spanish");
        assert!(restored.spanish());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn previous_controls_keep_their_assignments_and_get_a_free_nitrous_key() {
        let mut previous = serde_json::to_value(Preferences::default()).unwrap();
        let bindings = previous["bindings"].as_array_mut().unwrap();
        bindings.pop();
        bindings[0] = serde_json::json!(KeyCode::ShiftLeft);
        let restored: Preferences = serde_json::from_value(previous).unwrap();
        assert_eq!(restored.bindings[0], KeyCode::ShiftLeft);
        assert_eq!(restored.bindings[10], KeyCode::ShiftRight);
        let mut input = InputState::default();
        input.key(KeyCode::ShiftLeft, true, false);
        assert!(input.driving(true).nitrous);
        input.clear();
        assert!(!input.driving(true).nitrous);
    }

    #[test]
    fn rebind_swaps_duplicates_preserves_navigation_and_clears_old_actions() {
        use KeyCode::*;
        let path = scratch();
        let mut s = Settings::read(path.clone());
        let i = index(&s, 2, "Accelerate");
        s.adjust(2, i, 0);
        s.capture(KeyS);
        assert_eq!((s.key(KeyW), s.key(KeyS)), (KeyS, KeyW));
        s.adjust(2, i, 0);
        s.capture(KeyP);
        let mut controls = InputState::default();
        controls.key(s.key(KeyS), true, false);
        let old = controls.driving(true);
        assert_eq!((old.throttle, old.brake), (0., 0.));
        controls.key(s.key(KeyP), true, false);
        assert_eq!(controls.driving(true).throttle, 1.);
        for key in [Escape, Enter, Backspace, ArrowUp, KeyM, F12] {
            s.adjust(2, i, 0);
            s.capture(key);
            assert_eq!(s.key(key), key);
            assert_eq!(s.key(KeyP), KeyW);
            assert!(!s.binding());
        }
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn hud_difficulty_graphics_and_gain_apply_to_live_targets() {
        let path = scratch();
        let mut s = Settings::read(path.clone());
        let mut doc = Document::default();
        doc.project.extra.insert(
            racing::FIELD.into(),
            serde_json::json!(racing::Settings::default()),
        );
        s.adjust(0, index(&s, 0, "Difficulty"), 1);
        s.document(&mut doc);
        assert_eq!(doc.project.extra[racing::FIELD]["difficulty"], "Hard");
        s.adjust(0, index(&s, 0, "Minimap"), 1);
        let mut hud = HudState {
            map: Some(Default::default()),
            ..Default::default()
        };
        s.hud(&mut hud);
        assert!(hud.map.is_none());
        s.adjust(3, index(&s, 3, "Particles"), 1);
        s.adjust(3, index(&s, 3, "Rain quality"), -1);
        s.adjust(3, index(&s, 3, "Wet reflections"), 1);
        s.adjust(3, index(&s, 3, "Spray quality"), 1);
        s.adjust(3, index(&s, 3, "Render distance"), -1);
        let initial = nfsmw_render::graphics::GraphicsSettings {
            hour: 21.5,
            ..Default::default()
        };
        let applied = s.graphics(initial);
        assert!(!applied.particles);
        assert_eq!(applied.weather.rain_quality, Quality::Low);
        assert_eq!(applied.weather.reflection_quality, Quality::High);
        assert_eq!(applied.weather.particle_quality, Quality::High);
        assert_eq!(applied.scenery_distance, 850.);
        assert_eq!(applied.hour, initial.hour);
        let master = s.master();
        let voice = s.dialogue();
        s.adjust(4, index(&s, 4, "Master volume"), -1);
        s.adjust(4, index(&s, 4, "Dialogue"), -1);
        assert_eq!((master.get(), voice.get()), (0.5, 0.475));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn old_profiles_start_neutral_and_keep_intensity_across_presets() {
        let path = scratch();
        fs::write(&path, br#"{"exposure":85}"#).unwrap();
        let mut s = Settings::read(path.clone());
        let preset = index(&s, 3, "Color grading");
        let amount = index(&s, 3, "Grading intensity");
        let initial = s.graphics(Default::default());
        assert_eq!(initial.color_grading, ColorGrading::Modern);
        assert_eq!(initial.grading_intensity, 1.);
        assert_eq!(initial.exposure, 0.85);
        s.adjust(3, amount, -1);
        for grade in [
            ColorGrading::Classic2005,
            ColorGrading::Remastered2005,
            ColorGrading::Modern,
        ] {
            s.adjust(3, preset, 1);
            let rows = s.rows(3);
            assert_eq!(rows[preset].value, grade.label());
            assert_eq!(rows[amount].slider, Some(0.95));
            let g = s.graphics(initial);
            assert_eq!(g.color_grading, grade);
            assert_eq!(g.grading_intensity, 0.95);
        }
        s.prefs.grading_intensity = 5;
        s.adjust(3, amount, -1);
        let restored = Settings::read(path.clone());
        assert_eq!(restored.rows(3)[amount].value, "0%");
        assert_eq!(restored.graphics(initial).grading_intensity, 0.);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn invalid_settings_recover_without_out_of_range_values_or_clobbering_the_file() {
        let path = scratch();
        fs::write(
            &path,
            br#"{"resolution":999,"quality":999,"fps":999,"master":400,"color_grading":999,"grading_intensity":999}"#,
        )
        .unwrap();
        let restored = Settings::read(path.clone());
        assert_eq!(restored.master().get(), 1.);
        assert!(restored.frame_interval().is_some());
        let graphics = restored.graphics(Default::default());
        assert_eq!(graphics.quality, Quality::High);
        assert_eq!(graphics.color_grading, ColorGrading::Remastered2005);
        assert_eq!(graphics.grading_intensity, 1.);
        fs::write(&path, b"bad").unwrap();
        let fallback = Settings::read(path.clone());
        assert!(fallback.error.is_some());
        assert_eq!(fallback.prefs, Preferences::default());
        assert_eq!(fs::read(&path).unwrap(), b"bad");
        fs::remove_file(path).unwrap();
    }
}
