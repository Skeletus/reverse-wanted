//! Event-driven dispatch. Prompts and speech are local to this project.
//! Rebuild the mono 8 kHz PCM bank with tools/render-scanner.ps1.
use crate::pursuit_director::Phase;
use crossbeam_queue::ArrayQueue;
use std::sync::Arc;

macro_rules! lines {
    ($($id:ident => $text:literal,)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum Call { $($id,)+ }
        impl Call {
            pub fn caption(self) -> &'static str {
                match self { $(Self::$id => $text,)+ }
            }
            fn samples(self) -> &'static [u8] {
                match self { $(Self::$id => include_bytes!(concat!("scanner/", stringify!($id), ".pcm")),)+ }
            }
        }
    }
}

lines! {
    Start => "Patrol to dispatch. Driver refusing to stop.",
    Respond => "Copy patrol. Backup on the way.",
    Upgrade => "All units, increase response.",
    Block => "Roadblock ahead. Hold your position.",
    Spikes => "Spike strip ahead. Stay clear.",
    Air => "Air support is on station.",
    Suv => "Heavy units moving in.",
    Elite => "Meridian taking command.",
    Disabled => "Patrol disabled. Send assistance.",
    Breaker => "Patrol to dispatch. Road obstructed.",
    Lost => "Contact lost. Search the area.",
    Found => "Patrol has visual. Resuming chase.",
    Escaped => "End the search. Return to patrol.",
    Arrest => "Driver in custody. Clear the channel.",
    Wreck => "Vehicle disabled. Send recovery.",
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Events {
    pub active: bool,
    pub outcome: Option<Phase>,
    pub cooldown: bool,
    pub heat: u8,
    pub block: bool,
    pub spikes: bool,
    pub air: bool,
    pub suv: bool,
    pub elite: bool,
    pub breakers: u32,
    pub disabled: u32,
}

#[derive(Default)]
pub(crate) struct Dispatch {
    last: Events,
    speaking: Option<Call>,
    remaining: f32,
    pending: Option<Call>,
}

impl Dispatch {
    pub fn caption(&self) -> &'static str {
        self.speaking.map_or("", Call::caption)
    }

    pub fn update(&mut self, dt: f32, now: Events) -> Option<Call> {
        use Call::*;
        let old = std::mem::replace(&mut self.last, now);
        self.remaining -= dt;
        if self.remaining <= 0. {
            self.speaking = None;
        }
        let urgent = if old.active && !now.active {
            match now.outcome {
                Some(Phase::Escaped) => Some(Escaped),
                Some(Phase::Busted) => Some(Arrest),
                Some(Phase::Wrecked) => Some(Wreck),
                _ => None,
            }
        } else if !now.active {
            self.pending = None;
            return None;
        } else if !old.active {
            Some(Start)
        } else if now.cooldown != old.cooldown {
            Some(if now.cooldown { Lost } else { Found })
        } else if now.spikes && !old.spikes {
            Some(Spikes)
        } else if now.suv && !old.suv {
            Some(Suv)
        } else if now.block && !old.block {
            Some(Block)
        } else {
            None
        };
        if let Some(call) = urgent {
            self.pending = (call == Start).then_some(Respond);
        } else if now.active && !now.cooldown {
            if now.breakers > old.breakers {
                self.pending = Some(Breaker);
            } else if now.disabled > old.disabled {
                self.pending = Some(Disabled);
            } else if now.elite && !old.elite {
                self.pending = Some(Elite);
            } else if now.air && !old.air {
                self.pending = Some(Air);
            } else if now.heat > old.heat {
                self.pending = Some(Upgrade);
            }
        }
        let call = urgent.or_else(|| {
            if self.speaking.is_none() {
                self.pending.take()
            } else {
                None
            }
        })?;
        self.speaking = Some(call);
        self.remaining = (call.samples().len() as f32 / 16000. + 0.35).max(2.5);
        Some(call)
    }
}

pub(crate) type Mailbox = Arc<ArrayQueue<Call>>;

pub(crate) struct Receiver {
    pub mailbox: Mailbox,
    samples: &'static [u8],
    cursor: f64,
    step: f64,
    previous: f32,
    filtered: f32,
}

impl Receiver {
    pub fn new(rate: u32) -> Self {
        Self {
            mailbox: Arc::new(ArrayQueue::new(1)),
            samples: &[],
            cursor: 0.,
            step: 8000. / rate as f64,
            previous: 0.,
            filtered: 0.,
        }
    }

    pub fn begin(&mut self, reset: bool) {
        let call = self.mailbox.pop();
        if reset || call.is_some() {
            self.samples = if reset { &[] } else { call.unwrap().samples() };
            self.cursor = 0.;
            self.previous = 0.;
            self.filtered = 0.;
        }
    }

    pub fn next(&mut self) -> f32 {
        let i = self.cursor as usize * 2;
        if i + 1 >= self.samples.len() {
            return 0.;
        }
        let read = |offset| {
            i16::from_le_bytes([self.samples[offset], self.samples[offset + 1]]) as f32 / 32768.
        };
        let a = read(i);
        let b = if i + 3 < self.samples.len() {
            read(i + 2)
        } else {
            0.
        };
        let sample = a + (b - a) * self.cursor.fract() as f32;
        self.cursor += self.step;
        // Remove rumble and compress peaks for intelligibility over the engine.
        self.filtered = (self.filtered + sample - self.previous) * (1. - 0.15 * self.step as f32);
        self.previous = sample;
        (self.filtered * 1.9).clamp(-0.42, 0.42)
    }
}

#[test]
fn urgent_events_preempt_speech_and_cancel_stale_replies() {
    let mut radio = Dispatch::default();
    let mut now = Events {
        active: true,
        heat: 1,
        ..Default::default()
    };
    assert_eq!(radio.update(0.1, now), Some(Call::Start));
    assert_eq!(radio.update(0.1, now), None);
    now.block = true;
    now.spikes = true;
    assert_eq!(radio.update(0.1, now), Some(Call::Spikes));
    assert_eq!(radio.update(8., now), None);
    now.cooldown = true;
    assert_eq!(radio.update(0.1, now), Some(Call::Lost));
    now.active = false;
    now.outcome = Some(Phase::Escaped);
    assert_eq!(radio.update(0.1, now), Some(Call::Escaped));
    assert_eq!(radio.update(8., now), None);
    assert_eq!(radio.caption(), "");
}

#[test]
fn scanner_audio_plays_and_resets() {
    let mut receiver = Receiver::new(48000);
    receiver.mailbox.force_push(Call::Start);
    receiver.begin(false);
    assert!((0..48000).any(|_| receiver.next().abs() > 0.01));
    receiver.begin(true);
    assert_eq!(receiver.next(), 0.);
}
