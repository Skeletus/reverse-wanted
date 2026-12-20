//! Isolated original storefront sequence contract, not generic destruction.
//!
//! 697050 dispatches WORLD_DETACHED after native contact pin release. 644c80
//! starts the original action immediately; 645bc0 commits the target state on
//! action end. Source teardown can cancel the sequence sooner. Commands retain
//! original resource IDs; this module does not invent audio, particles or debris
//! lifetimes, and never edits a document or asset.
use nfsmw_vehicle::native_prop_release::{self, PinState, Release};
use rockport_assets::{
    destruction::{
        AttributeProfile, BarrelResources, FragmentResource, SequenceEntry, StorefrontResources,
    },
    props::NativePropIdentity,
};
use std::sync::Arc;

pub const WORLD_DETACHED: u32 = 0xc91b_90d9;
pub(crate) const POLE_FALLEN: u32 = 0xdd34_d8c8;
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
    WakeOwner,
    AreaStimulus {
        system: u32,
        stimulus: u32,
        radius_bits: u32,
    },
    Explosion {
        marker_key: u32,
        words: [u32; 12],
    },
    /// Original script references a marker absent from this particular model.
    MissingFragmentMarker {
        action_index: usize,
        marker_key: u32,
    },
    /// Issued only after the flagged original fragment successfully spawned.
    HideSource {
        marker_key: u32,
    },
}
#[derive(Debug, Clone)]
pub struct StorefrontProgram {
    mass: f32,
    release_threshold: f32,
    trigger: u32,
    accepts_explosion: bool,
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
        Self::compile(
            &resources.source,
            &resources.sequence_entries,
            &resources.fragments.iter().collect::<Vec<_>>(),
            &hierarchy
                .parts
                .iter()
                .map(|p| p.marker_key)
                .collect::<Vec<_>>(),
            20,
            Some(5),
            None,
        )
    }
    /// Same verified Default/WORLD_DETACHED state machine, with the barrel's
    /// own ordered commands and only actually bound original fragments.
    pub fn from_barrel_resources(resources: &BarrelResources) -> Result<Self> {
        let markers = resources
            .hierarchy
            .as_ref()
            .map(|h| h.parts.iter().map(|p| p.marker_key).collect::<Vec<_>>())
            .unwrap_or_default();
        let fragments: Vec<_> = resources.fragments.iter().map(|f| &f.resource).collect();
        let hide = fragments.iter().position(|f| f.action_words[7] != 0);
        Self::compile(
            &resources.source,
            &resources.sequence_entries,
            &fragments,
            &markers,
            if let Some(n) =
                rockport_assets::impact_fragments::street_actions(resources.source.sequence_key)
            {
                n
            } else if resources.source.sequence_key == rockport_assets::thin_props::HEAD_SEQUENCE {
                3
            } else if resources.source.sequence_key == rockport_assets::thin_props::LIGHT_SEQUENCE {
                13
            } else if matches!(
                resources.source.sequence_key,
                rockport_assets::thin_props::TREE_SEQUENCE
                    | rockport_assets::thin_props::SHRUB_SEQUENCE
            ) {
                12
            } else if resources.source.sequence_key == rockport_assets::thin_props::CABLE_SEQUENCE {
                7
            } else if let Some(count) =
                rockport_assets::wood_impact::action_count(resources.source.sequence_key)
            {
                count
            } else if rockport_assets::impact_fragments::is_detach_program(resources)
                || rockport_assets::destruction::uses_coin_release(resources.source.key)
            {
                15
            } else if resources.source.sequence_key == rockport_assets::impact_fragments::SEQUENCE {
                13
            } else if resources.source.key == rockport_assets::destruction::GLASS_ATTRIBUTE {
                20
            } else if resources.source.key == rockport_assets::destruction::CHEVRON_SIGN_ATTRIBUTE {
                12
            } else {
                8
            },
            hide,
            Some(resources),
        )
    }
    pub(crate) fn fragment_effects(
        fragment: &rockport_assets::destruction::BarrelFragmentResource,
    ) -> Result<crate::fragment_effects::FragmentEffectProgram> {
        let panel = fragment.profile.sequence_key == 0xc8873d22;
        let count = if panel {
            1
        } else {
            rockport_assets::wood_impact::action_count(fragment.profile.sequence_key)
                .ok_or("unknown fragment sequence")?
        };
        let program = Self::compile(
            &fragment.profile,
            &fragment.sequence_entries,
            &[],
            &[],
            count,
            None,
            None,
        )?;
        let actions = program
            .commands
            .into_iter()
            .filter_map(|cmd| match cmd {
                DestructionCommand::Effect {
                    action_index,
                    resource_name,
                    marker_key,
                    raw_words,
                } if panel || marker_key == 0 => {
                    Some(crate::fragment_effects::FragmentEffectAction {
                        action_index,
                        resource_name,
                        marker_key,
                        raw_words,
                    })
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let expected = if panel {
            [0xc1af4fdd, 0x63530001, 0xed9dbd4d, 0x3f800000, 0, 1, 0, 0]
        } else {
            rockport_assets::wood_impact::SOUND_ACTION
        };
        if actions.len() != 1
            || actions[0].raw_words != expected
            || (panel && actions[0].resource_name != "glasstrail1")
        {
            return Err("unexpected secondary fragment effect");
        }
        Ok(crate::fragment_effects::FragmentEffectProgram {
            actions,
            duration_ticks: program.duration_ticks,
        })
    }
    fn compile(
        source: &AttributeProfile,
        entries: &[SequenceEntry],
        fragments: &[&FragmentResource],
        hierarchy_markers: &[u32],
        expected_actions: usize,
        expected_hide: Option<usize>,
        owner: Option<&BarrelResources>,
    ) -> Result<Self> {
        let thin = rockport_assets::thin_props::is_sequence(source.sequence_key);
        let head = source.sequence_key == rockport_assets::thin_props::HEAD_SEQUENCE;
        let cable = source.sequence_key == rockport_assets::thin_props::CABLE_SEQUENCE;
        let detach_fragments =
            owner.is_some_and(rockport_assets::impact_fragments::is_detach_program);
        let impact_dust = owner.is_some_and(|resources| {
            rockport_assets::impact_fragments::uses_impact_dust(resources.collision_key)
        });
        let wood = rockport_assets::wood_impact::action_count(source.sequence_key).is_some();
        let shelter = source.sequence_key == rockport_assets::impact_fragments::SHELTER;
        let booth = source.sequence_key == rockport_assets::impact_fragments::BOOTH;
        let panel = source.sequence_key == 0xc8873d22;
        let impact_trigger = shelter
            || panel
            || source.sequence_key == rockport_assets::impact_fragments::SEQUENCE
            || wood
            || head;
        if !source.mass.is_finite()
            || source.mass <= 0.
            || !source.contact_release.is_finite()
            || source.contact_release < 0.
            || (!impact_trigger && !cable && source.contact_release == 0.)
        {
            return Err("invalid original release profile");
        }
        let entry = |tag| {
            let mut matching = entries.iter().filter(|e| e.tag == tag);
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
        let chevron = source.key == rockport_assets::destruction::CHEVRON_SIGN_ATTRIBUTE;
        let transition_words: &[u32] = if head || shelter || panel {
            &[1, 0, crate::fragment_effects::IMPACT_1, DAMAGED, 0x65410000]
        } else if impact_trigger {
            &[
                2,
                0,
                crate::fragment_effects::IMPACT_1,
                0xab55_6d39,
                DAMAGED,
                0x6541_0000,
                DAMAGED,
                0x6541_0000,
            ]
        } else if cable {
            &[1, 0, POLE_FALLEN, DAMAGED, 0x6541_0000]
        } else if chevron || thin || booth {
            &[1, 0, WORLD_DETACHED, DAMAGED, 0x6541_0000]
        } else {
            &[
                2,
                0,
                0xab55_6d39,
                WORLD_DETACHED,
                DAMAGED,
                0x6541_0000,
                DAMAGED,
                0x6541_0000,
            ]
        };
        if transition.key != DEFAULT
            || transition.payload.len() != transition_words.len() * 4
            || !transition
                .payload
                .chunks_exact(4)
                .map(|bytes| u32::from_le_bytes(bytes.try_into().expect("four-byte chunk")))
                .eq(transition_words.iter().copied())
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
        if actions.len() != expected_actions {
            return Err("unsupported storefront action count");
        }
        let mut commands = Vec::new();
        let mut fragment_markers = Vec::new();
        let mut hide_after_fragment = None;
        for (action_index, native) in actions.into_iter().enumerate() {
            // Asset binding has verified that only the hitcoin1 marker can dispatch.
            if !thin
                && !detach_fragments
                && rockport_assets::destruction::uses_coin_release(source.key)
                && !(native.type_key == 0xc1af4fdd && word(native.payload, 8)? == 0xa51326af)
            {
                continue;
            }
            match native.type_key {
                // Both booth explosion actions were checked against the immediate children.
                0x31bb_bae2 if booth => continue,
                // The asset binder verified that every effect and explosion marker is
                // absent from this particular source's immediate collision children.
                0xc1af_4fdd | 0x31bb_bae2
                    if !thin
                        && !shelter
                        && !panel
                        && (impact_trigger || detach_fragments)
                        && !(impact_dust && matches!(action_index, 3 | 4))
                        && !(wood
                            && (action_index == 0
                                || (source.sequence_key == 0xd7115df4
                                    && matches!(action_index, 1 | 2))
                                || (source.sequence_key == 0x4f57926a
                                    && matches!(action_index, 2 | 3)))) =>
                {
                    continue
                }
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
                    // 63aa10 exits before lookup when the effect-name pointer is null.
                    if raw_words[1] == 0 && (chevron || thin) {
                        continue;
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
                    let Some((fragment_index, fragment)) = fragments
                        .iter()
                        .enumerate()
                        .find(|(_, f)| f.marker_key == raw_words[1])
                    else {
                        if hierarchy_markers.contains(&raw_words[1])
                            && !thin
                            && !impact_trigger
                            && !detach_fragments
                            && source.key != rockport_assets::destruction::GLASS_ATTRIBUTE
                        {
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
                        || (raw_words[6] != 0 && !(thin && raw_words[6] == 1f32.to_bits()))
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
                0x8e60_a642
                    if head
                        && native.payload.len() == 16
                        && native.payload[4..].iter().all(|b| *b == 0) =>
                {
                    commands.push(DestructionCommand::WakeOwner)
                }
                0x7624_42f3 if thin => {
                    if native.payload.len() != 32 || word(native.payload, 12)? != 0 {
                        return Err("unsupported pole stimulus mode");
                    }
                    commands.push(DestructionCommand::AreaStimulus {
                        system: word(native.payload, 4)?,
                        stimulus: word(native.payload, 8)?,
                        radius_bits: word(native.payload, 16)?,
                    });
                }
                0x31bb_bae2 if thin => {
                    if native.payload.len() != 48 {
                        return Err("unsupported pole pulse payload");
                    }
                    let mut words = [0; 12];
                    for (i, w) in words.iter_mut().enumerate() {
                        *w = word(native.payload, i * 4)?;
                    }
                    commands.push(DestructionCommand::Explosion {
                        marker_key: words[1],
                        words,
                    });
                }
                _ => return Err("unsupported storefront command type"),
            }
        }
        if fragment_markers.len() != fragments.len() || hide_after_fragment != expected_hide {
            return Err("unsupported storefront source hide order");
        }
        Ok(Self {
            mass: source.mass,
            release_threshold: source.contact_release,
            accepts_explosion: transition_words.contains(&0xab55_6d39),
            trigger: if cable {
                POLE_FALLEN
            } else if impact_trigger {
                crate::fragment_effects::IMPACT_1
            } else {
                WORLD_DETACHED
            },
            duration_ticks: ticks as u32,
            duration_seconds,
            action_key: action.key,
            commands,
            fragment_markers,
            hide_after_fragment: expected_hide.unwrap_or(usize::MAX),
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
        self.pin.pinned = false;
        if self.program.trigger != WORLD_DETACHED {
            return Vec::new();
        }
        self.transition()
    }
    pub fn impact_1(&mut self) -> Vec<DestructionCommand> {
        if self.program.trigger != crate::fragment_effects::IMPACT_1 {
            return Vec::new();
        }
        self.transition()
    }
    pub(crate) fn stimulus(&mut self, system: u32, stimulus: u32) -> Vec<DestructionCommand> {
        let accepted = (stimulus == 0xab55_6d39 && self.program.accepts_explosion)
            || (self.program.trigger == POLE_FALLEN
                && system == 0xe9df3d6a
                && stimulus == POLE_FALLEN);
        if !accepted {
            return Vec::new();
        }
        self.transition()
    }
    fn transition(&mut self) -> Vec<DestructionCommand> {
        if self.phase != SequencePhase::Default {
            return Vec::new();
        }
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
            trigger: WORLD_DETACHED,
            accepts_explosion: true,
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
