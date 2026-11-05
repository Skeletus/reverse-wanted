//! Read-only, exhaustive scenery placement census; names never confer physics.
//! Usage: m63_inventory <game-root> <existing-output-directory>
use nfsmw_formats::scenery::{self, Scenery};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{File, OpenOptions},
    io::{BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
};

const HEADER: &str = "placement_id,source_asset,disk_section,container_offset,scene_id,placement_ordinal,model_index,model_name,solid_keys,model_raw_38,model_raw_3c,model_raw_40,model_raw_44,translation_native,matrix_i16_row_major,matrix_scale,bounds_min_native,bounds_max_native,placement_flags,placement_raw_1c,player_view_flag_gate,name_search_hint,prop_category,classification,placement_source,collision_representation,physical_behavior,destruction_behavior,audio_effect_dependencies,streaming_ownership,evidence_confidence,implementation_support,spawn_reset_conditions";

fn csv(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn array<T: std::fmt::Display>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn hints(name: &str) -> String {
    let name = name.to_ascii_lowercase();
    [
        "cone", "sign", "barrier", "fence", "debris", "break", "smack", "trash", "bin", "bench",
        "hydrant", "mailbox",
    ]
    .into_iter()
    .filter(|term| name.contains(term))
    .collect::<Vec<_>>()
    .join(" ")
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ArchetypeId {
    name: String,
    keys: [u32; 4],
    raw_3c_40_44: [u32; 3],
}

impl From<&scenery::Model> for ArchetypeId {
    fn from(model: &scenery::Model) -> Self {
        Self {
            name: model.name.clone(),
            keys: model.keys,
            raw_3c_40_44: [model.raw_tail[1], model.raw_tail[2], model.raw_tail[3]],
        }
    }
}

#[derive(Default)]
struct ArchetypeStats {
    placements: usize,
    visible: usize,
    raw_38_values: BTreeSet<u32>,
}

#[derive(Default)]
struct Census {
    scenes: usize,
    placements: usize,
    candidates: usize,
    archetypes: BTreeMap<ArchetypeId, ArchetypeStats>,
}

impl Census {
    fn record(
        &mut self,
        scenes: Vec<Scenery>,
        source: &str,
        owner: &str,
        all: &mut impl Write,
        candidates: &mut impl Write,
    ) -> std::io::Result<()> {
        self.scenes += scenes.len();
        for scene in scenes {
            // Include unplaced archetypes as well; they do not imply live objects.
            for model in &scene.models {
                self.archetypes
                    .entry(ArchetypeId::from(model))
                    .or_default()
                    .raw_38_values
                    .insert(model.raw_tail[0]);
            }
            for (ordinal, placement) in scene.placements.iter().enumerate() {
                let model = &scene.models[placement.model_index];
                let hint = hints(&model.name);
                let visible = scenery::placement_visible_in_view(placement.flags, 0x12);
                let count = self.archetypes.get_mut(&ArchetypeId::from(model)).unwrap();
                count.placements += 1;
                count.visible += usize::from(visible);
                let keys = model.keys.map(|key| format!("0x{key:08x}"));
                let fields = vec![
                    format!("{source}:{:x}:{ordinal}", scene.source_offset),
                    source.into(),
                    owner.into(),
                    scene.source_offset.to_string(),
                    scene.section_id.to_string(),
                    ordinal.to_string(),
                    placement.model_index.to_string(),
                    model.name.clone(),
                    array(&keys),
                    format!("0x{:08x}", model.raw_tail[0]),
                    format!("0x{:08x}", model.raw_tail[1]),
                    format!("0x{:08x}", model.raw_tail[2]),
                    format!("0x{:08x}", model.raw_tail[3]),
                    array(&placement.translation),
                    array(&placement.matrix),
                    "1/8192".into(),
                    array(&placement.bounds_min),
                    array(&placement.bounds_max),
                    format!("0x{:08x}", placement.flags),
                    format!("0x{:08x}", placement.raw_word_1c),
                    visible.to_string(),
                    hint.clone(),
                    "unknown".into(),
                    "unknown_or_unsupported".into(),
                    "0x80034100/0x34103 original record".into(),
                    "unknown; no per-prop proxy join verified".into(),
                    "unknown".into(),
                    "unknown".into(),
                    "unknown".into(),
                    owner.into(),
                    "decoded original placement; behavior unknown".into(),
                    "existing scenery path only; dynamic unsupported".into(),
                    "unknown".into(),
                ];
                let row = fields.iter().map(|s| csv(s)).collect::<Vec<_>>().join(",");
                writeln!(all, "{row}")?;
                self.placements += 1;
                if !hint.is_empty() {
                    writeln!(candidates, "{row}")?;
                    self.candidates += 1;
                }
            }
        }
        Ok(())
    }
}

fn output(directory: &Path, name: &str) -> std::io::Result<BufWriter<File>> {
    Ok(BufWriter::new(
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(name))?,
    ))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 3 {
        return Err("usage: m63_inventory <game-root> <existing-output-directory>".into());
    }
    let root = Path::new(&args[1]).canonicalize()?;
    let directory = Path::new(&args[2]).canonicalize()?;
    if directory.starts_with(&root) {
        return Err("output must be outside the read-only game installation".into());
    }
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let mut stream = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let stream_bytes = stream.metadata()?.len();
    let entries = scenery::directory(&track, usize::try_from(stream_bytes)?)?;
    let mut all = output(&directory, "placements.csv")?;
    let mut candidates = output(&directory, "name-search-candidates.csv")?;
    writeln!(all, "{HEADER}")?;
    writeln!(candidates, "{HEADER}")?;
    let mut census = Census::default();
    census.record(
        scenery::parse(&track, 0)?,
        "TRACKS/L2RA.BUN",
        "global",
        &mut all,
        &mut candidates,
    )?;
    for entry in &entries {
        stream.seek(SeekFrom::Start(entry.stream_offset as u64))?;
        let mut bytes = vec![0; entry.stream_bytes];
        stream.read_exact(&mut bytes)?;
        census.record(
            scenery::parse(&bytes, entry.stream_offset)?,
            "TRACKS/STREAML2RA.BUN",
            &entry.id.to_string(),
            &mut all,
            &mut candidates,
        )?;
    }
    all.flush()?;
    candidates.flush()?;
    let mut archetypes = output(&directory, "archetypes.csv")?;
    writeln!(archetypes, "model_name,solid_keys,model_raw_38_values,model_raw_3c,model_raw_40,model_raw_44,placements,passes_player_view_flag_gate,name_search_hint,classification,implementation_support")?;
    for (id, stats) in &census.archetypes {
        writeln!(
            archetypes,
            "{},{},{},0x{:08x},0x{:08x},0x{:08x},{},{},{},unknown_or_unsupported,dynamic_unsupported",
            csv(&id.name),
            csv(&array(&id.keys.map(|key| format!("0x{key:08x}")))),
            csv(&stats.raw_38_values.iter().map(|word| format!("0x{word:08x}")).collect::<Vec<_>>().join(" ")),
            id.raw_3c_40_44[0], id.raw_3c_40_44[1], id.raw_3c_40_44[2],
            stats.placements, stats.visible, csv(&hints(&id.name))
        )?;
    }
    archetypes.flush()?;
    let mut summary = output(&directory, "summary.json")?;
    writeln!(summary, "{{\n  \"schema_version\": 3,\n  \"source_track_bytes\": {},\n  \"source_stream_bytes\": {},\n  \"disk_sections\": {},\n  \"scenery_containers\": {},\n  \"archetypes_name_keys_and_raw_3c_40_44\": {},\n  \"placements\": {},\n  \"name_search_candidates\": {},\n  \"verified_dynamic_placements\": 0,\n  \"scope\": \"All 0x80034100 scenery containers parsed from global L2RA and every STREAML2RA directory entry; other placement systems not covered\",\n  \"classification\": \"All unknown_or_unsupported until behavior and proxy bindings are independently verified\",\n  \"coordinates\": \"Original native storage; not renderer axis-converted\",\n  \"name_search_warning\": \"Substring discovery hints only; neither complete prop discovery nor behavior evidence\"\n}}", track.len(), stream_bytes, entries.len(), census.scenes, census.archetypes.len(), census.placements, census.candidates)?;
    summary.flush()?;
    eprintln!(
        "{} sections, {} containers, {} placements, {} name candidates, {} archetypes",
        entries.len(),
        census.scenes,
        census.placements,
        census.candidates,
        census.archetypes.len()
    );
    Ok(())
}
