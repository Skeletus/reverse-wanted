//! Isolated original storefront sequence contract, not generic destruction.
//!
//! 697050 dispatches WORLD_DETACHED after native contact pin release. 644c80
//! starts the original action immediately; 645bc0 commits the target state on
//! action end. Source teardown can cancel the sequence sooner. Commands retain
//! original resource IDs; this module does not invent audio, particles or debris
//! lifetimes, and never edits a document or asset.
use nfsmw_vehicle::native_prop_release::{self, PinState, Release};
use rockport_assets::{destruction::StorefrontResources, props::NativePropIdentity};
use std::sync::Arc;

pub const WORLD_DETACHED: u32 = 0xc91b_90d9;
const START: u32 = 0x669c_6d75;
const END: u32 = 0x4cf5_d439;
const DEFAULT: u32 = 0xea4f_1c8f;
const DAMAGED: u32 = 0x819d_f67c;
const HZ: u32 = 120;
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestructionCommand {
    Effect {
        action_index: usize,
        resource_name: String,
        marker_key: u32,
        raw_words: [u32; 8],
    },
    Fragment {
        action_index: usize,
        fragment_index: usize,
        marker_key: u32,
        solid_key: u32,
        attribute_key: u32,
        raw_words: [u32; 12],
    },
    /// Original script references a marker absent from this particular model.
    MissingFragmentMarker {
        action_index: usize,
        marker_key: u32,
    },
    /// Issued only after the flagged original fragment successfully spawned.
    HideSource { marker_key: u32 },
}
#[derive(Debug, Clone)]
pub struct StorefrontProgram {
    mass: f32,
    release_threshold: f32,
    duration_ticks: u32,
    duration_seconds: f32,
    action_key: u32,
    commands: Vec<DestructionCommand>,
    fragment_markers: Vec<u32>,
    hide_after_fragment: usize,
}
fn word(bytes: &[u8], at: usize) -> Result<u32> {
    let end = at.checked_add(4).ok_or("sequence offset overflow")?;
    Ok(u32::from_le_bytes(
        bytes
            .get(at..end)
            .ok_or("truncated sequence word")?
            .try_into()
            .map_err(|_| "sequence word width")?,
    ))
}
impl StorefrontProgram {
    pub fn from_resources(resources: &StorefrontResources) -> Result<Self> {
        let hierarchy = &resources.hierarchy;
        if hierarchy.root_solid_key != rockport_assets::destruction::STOREFRONT_SOLID
            || hierarchy.parts.len() != 8
            || hierarchy.parts[0].marker_key != 0x9756_df79
            || hierarchy.parts[0].raw_hierarchy_word != 0x0107_ff00
            || hierarchy.parts.iter().any(|p| p.raw_word_08 != 0)
            || hierarchy.parts[1..]
                .iter()
                .any(|p| p.raw_hierarchy_word != 0x0800_0001)
        {
            return Err("unsupported nonflat storefront hierarchy");
        }
        if resources.fragments.len() != 6
            || !resources.source.mass.is_finite()
            || resources.source.mass <= 0.
            || !resources.source.contact_release.is_finite()
            || resources.source.contact_release <= 0.
        {
            return Err("invalid storefront release profile");
        }
        let entry = |tag| {
            let mut matching = resources.sequence_entries.iter().filter(|e| e.tag == tag);
            let first = matching
                .next()
                .ok_or("required storefront sequence entry missing")?;
            if matching.next().is_some() {
                return Err("duplicate storefront sequence entry");
            }
            Ok(first)
        };
        let state = entry(0x6553_0000)?;
        if state.payload.len() != 28
            || word(&state.payload, 0)? != DEFAULT
            || word(&state.payload, 4)? != DEFAULT
            || word(&state.payload, 8)? != 2
            || word(&state.payload, 12)? != DAMAGED
            || word(&state.payload, 16)? != DEFAULT
            || word(&state.payload, 20)? != 0x6554_0000
            || word(&state.payload, 24)? != 0x6554_0001
        {
            return Err("unsupported storefront state table");
        }
        let transition = entry(0x6554_0001)?;
        if transition.key != DEFAULT
            || transition.payload.len() != 32
            || word(&transition.payload, 0)? != 2
            || word(&transition.payload, 4)? != 0
            || word(&transition.payload, 8)? != 0xab55_6d39
            || word(&transition.payload, 12)? != WORLD_DETACHED
            || word(&transition.payload, 16)? != DAMAGED
            || word(&transition.payload, 20)? != 0x6541_0000
            || word(&transition.payload, 24)? != DAMAGED
            || word(&transition.payload, 28)? != 0x6541_0000
        {
            return Err("unsupported storefront detach transition");
        }
        let terminal = entry(0x6554_0000)?;
        if terminal.key != DAMAGED || terminal.payload != [0; 8] {
            return Err("unsupported storefront terminal state");
        }
        let action = entry(0x6541_0000)?;
        if action.payload.len() != 24
            || word(&action.payload, 0)? != action.key
            || word(&action.payload, 4)? != 1
            || word(&action.payload, 8)? != 0
            || word(&action.payload, 16)? != START
        {
            return Err("unsupported storefront start action");
        }
        let duration_seconds = f32::from_bits(word(&action.payload, 12)?);
        let ticks = duration_seconds * HZ as f32;
        if !ticks.is_finite() || ticks < 1. || ticks > u32::MAX as f32 || ticks.fract() != 0. {
            return Err("unsupported storefront action duration");
        }
        let list = entry(word(&action.payload, 20)?)?;
        let native = nfsmw_formats::prop_sequence::Entry {
            tag: list.tag,
            key: list.key,
            file_offset: list.source_offset,
            payload: &list.payload,
        };
        let actions = native
            .actions()
            .map_err(|_| "invalid storefront action list")?;
        if actions.len() != 20 {
            return Err("unsupported storefront action count");
        }
        let mut commands = Vec::new();
        let mut fragment_markers = Vec::new();
        let mut hide_after_fragment = None;
        for (action_index, native) in actions.into_iter().enumerate() {
            match native.type_key {
                0xc1af_4fdd => {
                    if native.payload.len() != 32 {
                        return Err("unsupported original effect command");
                    }
                    let mut raw_words = [0; 8];
                    for (i, w) in raw_words.iter_mut().enumerate() {
                        *w = word(native.payload, i * 4)?;
                    }
                    if raw_words[0] != native.type_key {
                        return Err("effect action type mismatch");
                    }
                    let name = entry(raw_words[1])?;
                    if name.tag >> 16 != 0x6353 {
                        return Err("effect name is not an original string constant");
                    }
                    let nul = name
                        .payload
                        .iter()
                        .position(|b| *b == 0)
                        .ok_or("unterminated effect name")?;
                    let text = std::str::from_utf8(&name.payload[..nul])
                        .map_err(|_| "invalid effect name")?;
                    if text.is_empty() || !text.is_ascii() {
                        return Err("invalid original effect name");
                    }
                    commands.push(DestructionCommand::Effect {
                        action_index,
                        resource_name: text.to_owned(),
                        marker_key: raw_words[2],
                        raw_words,
                    });
                }
                0x2554_c48a => {
                    if native.payload.len() != 48 {
                        return Err("unsupported original fragment command");
                    }
                    let mut raw_words = [0; 12];
                    for (i, w) in raw_words.iter_mut().enumerate() {
                        *w = word(native.payload, i * 4)?;
                    }
                    if raw_words[0] != native.type_key || raw_words[1] != raw_words[2] {
                        return Err("fragment action binding mismatch");
                    }
                    let Some((fragment_index, fragment)) = resources
                        .fragments
                        .iter()
                        .enumerate()
                        .find(|(_, f)| f.marker_key == raw_words[1])
                    else {
                        if hierarchy.parts.iter().any(|p| p.marker_key == raw_words[1]) {
                            return Err("present fragment marker has no resource");
                        }
                        commands.push(DestructionCommand::MissingFragmentMarker {
                            action_index,
                            marker_key: raw_words[1],
                        });
                        continue;
                    };
                    if fragment_index != fragment_markers.len()
                        || fragment.action_words != raw_words
                        || raw_words[6] != 0
                    {
                        return Err("unsupported fragment execution order or launch request");
                    }
                    if raw_words[7] != 0 && hide_after_fragment.replace(fragment_index).is_some() {
                        return Err("multiple source hide requests");
                    }
                    fragment_markers.push(fragment.marker_key);
                    commands.push(DestructionCommand::Fragment {
                        action_index,
                        fragment_index,
                        marker_key: fragment.marker_key,
                        solid_key: fragment.solid_key,
                        attribute_key: raw_words[3],
                        raw_words,
                    });
                }
                _ => return Err("unsupported storefront command type"),
            }
        }
        if fragment_markers.len() != 6 || hide_after_fragment != Some(5) {
            return Err("unsupported storefront source hide order");
        }
        Ok(Self {
            mass: resources.source.mass,
            release_threshold: resources.source.contact_release,
            duration_ticks: ticks as u32,
            duration_seconds,
            action_key: action.key,
            commands,
            fragment_markers,
            hide_after_fragment: 5,
        })
    }
    pub fn duration_seconds(&self) -> f32 {
        self.duration_seconds
    }
    pub fn duration_ticks(&self) -> u32 {
        self.duration_ticks
    }
    pub fn action_key(&self) -> u32 {
        self.action_key
    }
    pub fn fragment_count(&self) -> usize {
        self.fragment_markers.len()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequencePhase {
    Default,
    Transitioning,
    Damaged,
    OwnerRemoved,
}
#[derive(Debug)]
pub struct ContactResult {
    pub release: Release,
    pub commands: Vec<DestructionCommand>,
}
#[derive(Debug)]
pub struct StorefrontSequence {
    pub identity: NativePropIdentity,
    program: Arc<StorefrontProgram>,
    phase: SequencePhase,
    pin: PinState,
    initial_pin: bool,
    elapsed_ticks: u32,
    spawn_results: Vec<Option<bool>>,
    source_hide_requested: bool,
}
impl StorefrontSequence {
    /// Initial pinning is supplied by the verified source registration/owner path,
    /// not inferred from appearance or from a positive threshold alone.
    pub fn new(
        identity: NativePropIdentity,
        program: Arc<StorefrontProgram>,
        initially_pinned: bool,
    ) -> Self {
        Self {
            identity,
            pin: PinState {
                pinned: initially_pinned,
                threshold: program.release_threshold,
            },
            initial_pin: initially_pinned,
            spawn_results: vec![None; program.fragment_count()],
            program,
            phase: SequencePhase::Default,
            elapsed_ticks: 0,
            source_hide_requested: false,
        }
    }
    pub fn phase(&self) -> SequencePhase {
        self.phase
    }
    pub fn pinned(&self) -> bool {
        self.pin.pinned
    }
    pub fn elapsed_ticks(&self) -> u32 {
        self.elapsed_ticks
    }
    pub fn source_hide_requested(&self) -> bool {
        self.source_hide_requested
    }
    pub fn successful_fragment_spawns(&self) -> usize {
        self.spawn_results
            .iter()
            .filter(|r| **r == Some(true))
            .count()
    }
    /// Relative normal velocity uses native vehicle-minus-prop point velocity.
    /// The native release gate is separate from any subsequent impulse solver.
    pub fn consider_contact(
        &mut self,
        other_mass: f32,
        relative_normal_velocity: f32,
        other_pin: &mut PinState,
    ) -> Result<ContactResult> {
        if self.phase == SequencePhase::OwnerRemoved {
            return Err("sequence owner has been removed");
        }
        let mut pins = [*other_pin, self.pin];
        let release = native_prop_release::evaluate(
            [other_mass, self.program.mass],
            relative_normal_velocity,
            &mut pins,
        )
        .ok_or("invalid original contact release input")?;
        *other_pin = pins[0];
        self.pin = pins[1];
        let commands = if release.released[1] {
            self.world_detached()
        } else {
            Vec::new()
        };
        Ok(ContactResult { release, commands })
    }
    /// Native 697050's once-only event. Repeated/persistent contacts cannot replay
    /// action commands. General native message queueing is intentionally absent.
    pub fn world_detached(&mut self) -> Vec<DestructionCommand> {
        if self.phase != SequencePhase::Default {
            return Vec::new();
        }
        self.pin.pinned = false;
        self.phase = SequencePhase::Transitioning;
        self.elapsed_ticks = 0;
        self.program.commands.clone()
    }
    /// A command consumer acknowledges actual creation. A failed final creation
    /// must not hide the source, and duplicate acknowledgements never replay it.
    pub fn fragment_spawn_result(
        &mut self,
        marker: u32,
        success: bool,
    ) -> Result<Option<DestructionCommand>> {
        if self.phase != SequencePhase::Transitioning {
            return Err("fragment result outside active sequence");
        }
        let i = self
            .program
            .fragment_markers
            .iter()
            .position(|m| *m == marker)
            .ok_or("unknown fragment result marker")?;
        if self.spawn_results[i].is_some() {
            return Ok(None);
        }
        self.spawn_results[i] = Some(success);
        if success && i == self.program.hide_after_fragment && !self.source_hide_requested {
            self.source_hide_requested = true;
            return Ok(Some(DestructionCommand::HideSource { marker_key: marker }));
        }
        Ok(None)
    }
    /// One fixed 120 Hz tick. Pausing simply does not call this; neutral Step calls
    /// it once. The duration schedules sequence end, never fragment cleanup.
    pub fn tick(&mut self) -> Option<u32> {
        if self.phase != SequencePhase::Transitioning {
            return None;
        }
        self.elapsed_ticks += 1;
        if self.elapsed_ticks >= self.program.duration_ticks {
            self.phase = SequencePhase::Damaged;
            Some(END)
        } else {
            None
        }
    }
    /// Original source hiding can tear down its sequence immediately. Fragments
    /// have separate ownership; this method neither deletes nor extends them.
    pub fn owner_teardown(&mut self) {
        self.phase = SequencePhase::OwnerRemoved;
    }
    /// New isolated Play session/restored source; never writes the source asset.
    pub fn reset(&mut self) {
        self.phase = SequencePhase::Default;
        self.pin.pinned = self.initial_pin;
        self.elapsed_ticks = 0;
        self.spawn_results.fill(None);
        self.source_hide_requested = false;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> StorefrontSequence {
        let program = StorefrontProgram {
            mass: 100.,
            release_threshold: 150.,
            duration_ticks: 360,
            duration_seconds: 3.,
            action_key: 0xf108dff3,
            commands: vec![DestructionCommand::Fragment {
                action_index: 0,
                fragment_index: 0,
                marker_key: 7,
                solid_key: 8,
                attribute_key: 9,
                raw_words: [0; 12],
            }],
            fragment_markers: vec![7],
            hide_after_fragment: 0,
        };
        StorefrontSequence::new(
            NativePropIdentity {
                disk_section: 757,
                scene_id: 1,
                placement_index: 0,
                registration_offset: 0,
                registration_index: 0,
                scenery_handle: 1,
            },
            Arc::new(program),
            true,
        )
    }
    #[test]
    fn native_release_momentum_dispatches_once_and_preserves_nonqualifying_state() {
        let mut s = fixture();
        let mut other = PinState {
            pinned: false,
            threshold: 0.,
        };
        let low = s.consider_contact(1300., -0.1, &mut other).unwrap();
        assert!(low.commands.is_empty());
        assert!(s.pinned());
        let high = s.consider_contact(1300., -0.2, &mut other).unwrap();
        assert!(high.release.released[1]);
        assert_eq!(high.commands.len(), 1);
        for _ in 0..500 {
            assert!(s
                .consider_contact(1300., -70., &mut other)
                .unwrap()
                .commands
                .is_empty());
        }
        assert!(s.world_detached().is_empty());
        assert_eq!(s.phase(), SequencePhase::Transitioning);
    }
    #[test]
    fn fixed_ticks_pause_step_end_and_reset_have_separate_ownership() {
        let mut s = fixture();
        s.world_detached();
        for _ in 0..359 {
            assert_eq!(s.tick(), None);
        }
        assert_eq!(s.phase(), SequencePhase::Transitioning);
        assert_eq!(s.elapsed_ticks(), 359);
        // Paused state remains unchanged until exactly one neutral tick is run.
        assert_eq!(s.tick(), Some(END));
        assert_eq!(s.phase(), SequencePhase::Damaged);
        assert_eq!(s.tick(), None);
        s.reset();
        assert_eq!(s.phase(), SequencePhase::Default);
        assert!(s.pinned());
        assert_eq!(s.elapsed_ticks(), 0);
        assert_eq!(s.world_detached().len(), 1);
    }
    #[test]
    fn failed_spawn_does_not_hide_and_successful_hide_tears_down_without_debris_timer() {
        let mut s = fixture();
        s.world_detached();
        assert_eq!(s.fragment_spawn_result(7, false).unwrap(), None);
        assert!(!s.source_hide_requested());
        assert_eq!(s.fragment_spawn_result(7, true).unwrap(), None);
        s.reset();
        s.world_detached();
        assert!(matches!(
            s.fragment_spawn_result(7, true).unwrap(),
            Some(DestructionCommand::HideSource { .. })
        ));
        assert_eq!(s.fragment_spawn_result(7, true).unwrap(), None);
        assert_eq!(s.successful_fragment_spawns(), 1);
        s.owner_teardown();
        for _ in 0..500 {
            assert_eq!(s.tick(), None);
        }
        assert_eq!(s.phase(), SequencePhase::OwnerRemoved);
        assert_eq!(s.successful_fragment_spawns(), 1);
        assert!(s.fragment_spawn_result(7, true).is_err());
    }
    #[test]
    #[ignore = "requires installed original game and NFS_MW_ROOT"]
    fn original_program_validates_sequence_and_rejects_profile_mutation() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let attrs = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let mut resources = StorefrontResources::from_sources(&track, &attrs).unwrap();
        let p = StorefrontProgram::from_resources(&resources).unwrap();
        assert_eq!(p.commands.len(), 20);
        assert_eq!(p.duration_ticks(), 360);
        assert_eq!(p.fragment_count(), 6);
        assert_eq!(
            p.commands
                .iter()
                .filter(|c| matches!(c, DestructionCommand::MissingFragmentMarker { .. }))
                .count(),
            4
        );
        resources.hierarchy.parts[1].raw_hierarchy_word ^= 0x100;
        assert!(StorefrontProgram::from_resources(&resources).is_err());
        resources.hierarchy.parts[1].raw_hierarchy_word ^= 0x100;
        let action = resources
            .sequence_entries
            .iter_mut()
            .find(|e| e.tag == 0x65410000)
            .unwrap();
        action.payload[12..16].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(StorefrontProgram::from_resources(&resources).is_err());
    }
}
