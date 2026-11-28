//! Export all bounded original destruction resources without admitting simulation.
use rockport_assets::prop_resources::{ActionReference, PropResources};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::args().nth(1).ok_or("game root required")?);
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let resources = PropResources::from_track(&track)?;
    let hex = |n: u32| format!("{n:08x}");
    let sequences = resources.sequences.iter().map(|(key, resource)| {
        let actions = resource.actions.iter().map(|(tag, list)| {
            let list = list.iter().enumerate().map(|(index, action)| match action {
                ActionReference::Effect { resource_tag, marker_key, words } => json!({
                    "index": index, "type": "c1af4fdd", "resource_tag": hex(*resource_tag),
                    "marker_key": hex(*marker_key), "raw_words": words.map(hex),
                    "runtime_support": "requires resource-specific consumer"
                }),
                ActionReference::Part { source_marker, target_marker, attribute_key, words } => json!({
                    "index": index, "type": "2554c48a", "source_marker": hex(*source_marker),
                    "target_marker": hex(*target_marker), "attribute_key": hex(*attribute_key),
                    "raw_words": words.map(hex), "runtime_support": "resource-specific contract required"
                }),
                ActionReference::Unsupported { type_key, payload } => json!({
                    "index": index, "type": hex(*type_key), "raw_payload": payload,
                    "runtime_support": "unsupported action type or payload length"
                }),
            }).collect::<Vec<_>>();
            json!({"tag": hex(*tag), "actions": list})
        }).collect::<Vec<_>>();
        json!({"key": hex(*key), "file_offset": resource.file_offset,
            "entries": resource.entries.iter().map(|e| json!({"tag": hex(e.tag), "key": hex(e.key),
                "file_offset": e.source_offset, "payload": e.payload})).collect::<Vec<_>>(),
            "action_lists": actions})
    }).collect::<Vec<_>>();
    let hierarchies = resources.hierarchies.iter().map(|(key, h)| json!({
        "root_solid_key": hex(*key), "file_offset": h.source_offset,
        "parts": h.parts.iter().map(|p| json!({"marker_key": hex(p.marker_key),
            "solid_key": hex(p.solid_key), "raw_hierarchy": hex(p.raw_hierarchy_word),
            "raw_word08": hex(p.raw_word_08), "file_offset": p.source_offset})).collect::<Vec<_>>()
    })).collect::<Vec<_>>();
    let collisions = resources
        .collisions
        .iter()
        .flat_map(|(key, variants)| {
            variants.iter().map(move |c| json!({
        "key": hex(*key), "file_offset": c.file_offset, "tail_bytes": c.tail,
        "parts": c.parts.iter().map(|p| json!({"file_offset": p.source_offset,
            "quaternion_i16": p.quaternion_i16, "translation_i16": p.translation_i16,
            "half_extents_i16": p.half_extents_i16, "center_i16": p.center_i16,
            "flags": hex(p.flags as u32), "child_count": p.child_count,
            "child_link": p.child_link, "marker_key": hex(p.marker_key), "raw_bytes": p.raw.to_vec()
        })).collect::<Vec<_>>()
    }))
        })
        .collect::<Vec<_>>();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "scope": "all bounded sequence, hierarchy and collision resources in TRACKS/L2RA.BUN",
            "source_bytes": track.len(), "sequence_count": sequences.len(),
            "hierarchy_count": hierarchies.len(), "collision_count": collisions.len(),
            "sequences": sequences, "hierarchies": hierarchies, "collisions": collisions,
            "limitations": ["Decoded references are not executed behavior", "Opaque collision tails retained",
                "Dynamic placement admission and original-game validation are separate"]
        }))?
    );
    Ok(())
}
