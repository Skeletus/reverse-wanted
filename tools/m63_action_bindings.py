"""Resolve sequence action marker prerequisites for each registered L2RA model."""
from collections import Counter, defaultdict
import json
from pathlib import Path
import struct

REPORT = Path(__file__).resolve().parents[1] / "analysis/m6.3/full-prop-coverage"

def children(parts, hierarchy=False):
    if not parts:
        return []
    root = parts[0]
    if hierarchy:
        word = int(root["raw_hierarchy"], 16)
        first, count = word >> 24, (word >> 16) & 255
    else:
        first, count = root["child_link"], root["child_count"]
    if not count:
        return []
    if first < 0 or first + count > len(parts):
        raise ValueError("invalid immediate child range")
    return parts[first:first + count]

def classify(action, hierarchy, collision):
    kind = action["type"]
    if kind == "2554c48a":
        if action["source_marker"] not in hierarchy:
            return "missing source hierarchy marker"
        if action["target_marker"] not in collision:
            return "missing target collision marker"
        return "both part markers present"
    if kind == "c1af4fdd":
        marker = action["marker_key"]
    elif kind == "31bbbae2" and len(action["raw_payload"]) == 48:
        marker = bytes(action["raw_payload"][4:8])[::-1].hex()
    else:
        return "requires event consumer"
    if marker == "00000000":
        return "owner-relative action"
    return "collision marker present" if marker in collision else "missing collision marker"


def describe(action, tag, hierarchy, collision, names, resources):
    row = dict(tag=tag, index=action["index"], type=names[action["type"]],
               prerequisite=classify(action, hierarchy, collision))
    for field in ("source_marker", "target_marker", "attribute_key", "marker_key"):
        if field in action:
            row[field] = action[field]
    if action["type"] == "c1af4fdd":
        row["resource_tag"] = action["resource_tag"]
        entry = resources.get(action["resource_tag"])
        if entry:
            row["resource_key"] = entry["key"]
            row["resource_name"] = bytes(entry["payload"]).split(b"\0", 1)[0].decode("ascii")
        elif action["resource_tag"] == "00000000":
            row["alternate_effect_key"] = action["raw_words"][4]
    if action["type"] == "31bbbae2" and len(action["raw_payload"]) == 48:
        data = bytes(action["raw_payload"])
        row["marker_key"] = data[4:8][::-1].hex()
        row["speed"], row["radius"], row["start_radius"] = struct.unpack_from("<3f", data, 8)
        fields = ("affect_source", "damage", "include_players", "exclude_vehicles", "exclude_smackables")
        row.update(zip(fields, struct.unpack_from("<5I", data, 20)))
    return row


def controller_lists(sequence, key):
    entries = {int(e["tag"], 16): e for e in sequence["entries"]}
    roots = [tag for tag, entry in entries.items() if tag >> 16 == 0x6545 and entry["key"] == key]
    if len(roots) != 1:
        raise ValueError(f"ambiguous controller descriptor {key}")
    tags = set()
    todo = roots.copy()
    while todo:
        tag = todo.pop()
        if tag in tags:
            continue
        tags.add(tag)
        kind = tag >> 16
        if kind == 0x656c:
            continue
        payload = bytes(entries[tag]["payload"])
        w = struct.unpack(f"<{len(payload)//4}I", payload)
        if kind == 0x6545:
            refs = w[2+w[1]:]
        elif kind == 0x6553:
            refs = w[3+w[2]:]
        elif kind == 0x6554:
            refs = w[3+w[0]::2]
        elif kind == 0x6541:
            refs = w[4+w[1]+w[2]:]
        else:
            raise ValueError(f"unexpected state-machine entry {tag:08x}")
        todo.extend(ref for ref in refs if ref)
    return [group for group in sequence["action_lists"] if int(group["tag"], 16) in tags]


def write_pending_report(models, bindings, pairs):
    lines = [
        "# Pending and partially supported registered props", "",
        "The placement count is playable / registered. The admission column records the current loader gate. "
        "The last column lists original actions whose marker prerequisites pass, including actions requiring a separate event consumer. "
        "An action listed here can also occur on a supported model with a different binding.", "",
        "| Original model | Placements | Attribute / collision | Admission gate | Effective action dependencies |",
        "| --- | ---: | --- | --- | --- |",
    ]
    for binding in sorted(bindings, key=lambda r: (r["model"], r["identity"])):
        model = models[binding["identity"]]
        admitted = len(model["runtime_support_records"])
        registered = model["registered_placement_count"]
        if admitted == registered:
            continue
        attr, collider = binding["attribute"], "0x" + binding["collision"]
        pair = pairs[attr, collider]
        gates = ", ".join(g.replace("_", " ") for g in pair["implementation_blockers"])
        actions = Counter(
            a.get("resource_name", a["type"]).strip() for a in binding.get("actions", ())
            if not a["prerequisite"].startswith("missing")
        )
        effective = ", ".join(f"{name} ×{count}" if count > 1 else name for name, count in actions.items())
        lines.append(f"| `{binding['model']}` | {admitted} / {registered} | `{attr[2:]}/{collider[2:]}` | {gates} | {effective or binding.get('blocker', 'All action markers miss')} |")
    (REPORT / "PENDING-MODELS.md").write_text("\n".join(lines) + "\n", encoding="utf-8")

def main():
    def load(name):
        return json.loads((REPORT / name).read_bytes())

    inventory = load("ORIGINAL-INVENTORY.json")
    resources = load("DESTRUCTION-RESOURCES.json")
    names = {a["action"]: a["observed_vtables"][0]["name"] for a in load("ACTION-REGISTRY.json")["actions"]}
    sequences = {e["key"]: s for s in resources["sequences"]
                 for e in s["entries"] if e["tag"].startswith("694e")}
    hierarchy = {h["root_solid_key"]: h["parts"] for h in resources["hierarchies"]}
    # Original L2RA has one collision table; 6870e0 keeps the first registration.
    collisions = {}
    for collider in sorted(resources["collisions"], key=lambda c: c["file_offset"]):
        collisions.setdefault(collider["key"], collider)
    models = defaultdict(list)
    for model in inventory["archetypes"]:
        if model["registered_placement_count"]:
            models[model["original_model_name"]].append(model)
    output = []
    for pair in inventory["registered_attribute_collision_pairs"]:
        attribute = pair["attribute_key"]
        ck = pair["collision_key"][2:]
        smackable = [r for r in pair["attribute_records"] if r["class"]["key"] == "ce70d7db"]
        for name in pair["model_names"]:
            for model in models[name]:
                if attribute not in model["attribute_keys"] or pair["collision_key"] not in model["collision_keys"]:
                    continue
                solid = model["original_solid_keys"][0][2:]
                row = dict(model=name, identity=model["archetype_id"], attribute=attribute, collision=ck, solid=solid)
                output.append(row)
                if len(smackable) != 1:
                    row["blocker"] = f"expected one smackable attribute, found {len(smackable)}"
                    continue
                if ck not in collisions:
                    row["blocker"] = f"collision key {ck} absent from installed collision tables"
                    continue
                layout = bytes.fromhex(smackable[0]["layout"]["raw_preview_hex"])
                key = f"{struct.unpack_from('<I', layout, 8)[0]:08x}"
                row.update(sequence=key, collision_offset=collisions[ck]["file_offset"])
                if key not in sequences:
                    row["blocker"] = "zero controller" if key == "00000000" else "sequence absent"
                    continue
                h = {r["marker_key"] for r in children(hierarchy.get(solid), True)}
                c = {r["marker_key"] for r in children(collisions[ck]["parts"])}
                entries = {entry["tag"]: entry for entry in sequences[key]["entries"]}
                row["actions"] = [
                    describe(a, group["tag"], h, c, names, entries)
                    for group in controller_lists(sequences[key], key) for a in group["actions"]
                ]
    payload = dict(scope="Installed L2RA registrations and immediate-child action prerequisites. A passing marker guard does not establish dispatch or execution.", rows=output)
    (REPORT / "MODEL-ACTION-BINDINGS.json").write_text(json.dumps(payload, separators=(",", ":"))+"\n", encoding="utf-8")
    write_pending_report({a["archetype_id"]: a for a in inventory["archetypes"]}, output,
                         {(r["attribute_key"], r["collision_key"]): r for r in inventory["registered_attribute_collision_pairs"]})
    print(len(output), "registered model/resource bindings", len({r["identity"] for r in output}), "identities")

if __name__ == "__main__":
    main()
