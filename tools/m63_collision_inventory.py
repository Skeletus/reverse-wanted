"""Read-only bounded chunk and key census for original prop model binding.

No byte-string hit is promoted to a physical classification. Only known framed
0x3b901 children use the independently recovered 16-byte header/48-byte record
layout; raw bytes are retained for subsequent interpretation.
"""
from collections import Counter
import argparse
import csv
import math
import hashlib
import json
from pathlib import Path
import struct

parser = argparse.ArgumentParser(__doc__)
parser.add_argument('--game-root', type=Path, default=Path(r"D:\NFS MW\Need for Speed Most Wanted 2005"))
parser.add_argument('--output-dir', type=Path, default=Path(__file__).resolve().parents[1] / "analysis/m6.3/inventory")
args = parser.parse_args()
ROOT = args.game_root.resolve()
OUT = args.output_dir.resolve()
if OUT == ROOT or ROOT in OUT.parents:
    raise ValueError('output must be outside read-only original installation')
KEYS = {"cone_visual": 0x574B391B, "cone_visual_lod": 0x574BC57C,
        "cone_model_raw_3c": 0xCC91DDBE, "additional_seed": 0x390CA828}
records, key_hits, failures, files, carp_entries, prop_rows = [], [], [], [], [], []
counts = Counter()


def words(data, offset, count=1):
    return struct.unpack_from("<" + "I" * count, data, offset)


def carp(data, pos, stop, source, owner):
    base = (pos + 23) & ~15
    if words(data, base)[0] != 0x43415250:
        base += 16
    assert words(data, base)[0] == 0x43415250
    group_count = words(data, base + 4)[0] >> 5
    groups = base + 16 * words(data, base + 12)[0]
    assert groups + 16 * group_count <= stop
    for n in range(group_count):
        g = groups + n * 16
        key, flags, count, offset = words(data, g, 4)
        first = g + 16 * offset
        assert first + 16 * count <= stop
        for i in range(count):
            e = first + 16 * i
            tag, entry_flags, entry_count, entry_offset = words(data, e, 4)
            length = entry_flags >> 8
            start = e + entry_offset
            entry = dict(source=source, owner=owner, carp_offset=base, group_tag=f"0x{key:08x}",
                         group_flags=hex(flags), entry_offset=e, tag=f"0x{tag:08x}",
                         flags=f"0x{entry_flags:08x}", count=entry_count,
                         payload_offset=start, payload_bytes=length)
            if entry_flags & 2 and start + length <= stop:
                entry["payload_prefix_hex"] = data[start:min(start + length, start + 64)].hex()
                entry["key_hits"] = []
                for name, value in KEYS.items():
                    for endian in ("<", ">"):
                        at = data.find(struct.pack(endian + "I", value), start, start + length)
                        while at >= 0:
                            entry["key_hits"].append(dict(key_name=name, endian=endian, offset=at, relative=at-start))
                            at = data.find(struct.pack(endian + "I", value), at+1, start+length)
            else:
                entry["coverage"] = "unsupported absolute pointer or out of parent"
            carp_entries.append(entry)


def walk(data, start, end, source, owner, ancestors=(), depth=0):
    """Traverse only bounded high-bit containers, reporting any coverage loss."""
    if depth > 24:
        failures.append(dict(source=source, owner=owner, offset=start, reason="depth cap"))
        return
    pos = start
    while pos < end:
        if end - pos < 8:
            failures.append(dict(source=source, owner=owner, offset=pos, reason="short header"))
            return
        tag, size = words(data, pos, 2)
        stop = pos + 8 + size
        if stop > end:
            failures.append(dict(source=source, owner=owner, offset=pos,
                                 reason="chunk crosses parent; not assumed chunk-framed",
                                 tag=hex(tag), size=size, parent_end=end))
            return
        counts[f"0x{tag:08x}"] += 1
        path = ancestors + ((tag, pos, stop),)
        if tag == 0x34027:
            header = (pos + 23) & ~15
            assert header + 16 <= stop
            scene_id = struct.unpack_from("<h", data, header + 8)[0]
            count = struct.unpack_from("<h", data, header + 12)[0]
            assert count >= 0 and header + 16 + count * 64 <= stop
            for i in range(count):
                row = header + 16 + i * 64
                raw = data[row:row+64]
                prop_rows.append(dict(source=source, disk_owner=owner,
                    chunk_offset=pos, header_offset=header, header_raw_hex=data[header:header+16].hex(),
                    scene_id=scene_id, ordinal=i, row_offset=row, raw_hex=raw.hex(),
                    quaternion_raw=list(struct.unpack_from("<4f", raw)),
                    position_physics=list(struct.unpack_from("<4f", raw, 16)),
                    raw_word20=hex(words(raw,32)[0]), collision_key=f"0x{words(raw,36)[0]:08x}",
                    smackable_key=f"0x{words(raw,40)[0]:08x}", scenery_handle=words(raw,44)[0],
                    raw_word30=words(raw,48)[0], flags=hex(words(raw,52)[0]),
                    runtime_slot38=hex(words(raw,56)[0]), raw_word3c=hex(words(raw,60)[0])))
        if tag in (0x3B800, 0x3B801):
            carp(data, pos, stop, source, owner)
        if tag == 0x3B901:
            base = (pos + 0x17) & ~15
            model = dict(source=source, owner=owner, chunk_offset=pos, chunk_bytes=size,
                         container_path=[hex(t) for t, _, _ in path], header_offset=base)
            if base + 16 <= stop:
                key, count, extra0, extra1 = words(data, base, 4)
                model.update(key=f"0x{key:08x}", count=count,
                             header_raw_words=[f"0x{v:08x}" for v in (key, count, extra0, extra1)])
                record_end = base + 16 + 48 * count
                if count <= 100000 and record_end <= stop:
                    model["records_raw_hex"] = [data[base + 16 + i * 48:base + 16 + (i + 1) * 48].hex() for i in range(count)]
                    model["layout_status"] = "bounded known header and record stride; record semantics not assigned"
                    model["remaining_bytes"] = stop - record_end
                else:
                    model["layout_status"] = "unsupported count/range"
            else:
                model["layout_status"] = "truncated aligned header"
            records.append(model)
        if tag & 0x80000000:
            walk(data, pos + 8, stop, source, owner, path, depth + 1)
        else:
            for name, key in KEYS.items():
                needle = struct.pack("<I", key)
                at = data.find(needle, pos + 8, stop)
                while at >= 0:
                    key_hits.append(dict(source=source, owner=owner, key_name=name,
                                         key=f"0x{key:08x}", offset=at,
                                         leaf_tag=f"0x{tag:08x}", leaf_offset=pos,
                                         payload_relative=at - pos - 8,
                                         path=[hex(t) for t, _, _ in path],
                                         context_hex=data[max(pos + 8, at - 16):min(stop, at + 20)].hex()))
                    at = data.find(needle, at + 1, stop)
        pos = stop


def source(path):
    data = path.read_bytes()
    relative = str(path.relative_to(ROOT)).replace("\\", "/")
    files.append(dict(source=relative, size=len(data), sha256=hashlib.sha256(data).hexdigest(),
                      prefix=data[:16].hex()))
    return data, relative


track, track_name = source(ROOT / "TRACKS/L2RA.BUN")
walk(track, 0, len(track), track_name, "global")
pos = 0
directory = None
handle_table = None
handle_payload_offset = None
while pos < len(track):
    tag, size = words(track, pos, 2)
    assert pos + 8 + size <= len(track)
    if tag == 0x34108:
        assert handle_table is None and size % 6 == 0
        handle_table = track[pos + 8:pos + 8 + size]
        handle_payload_offset = pos + 8
    if tag == 0x34110:
        assert directory is None
        directory = track[pos + 8:pos + 8 + size]
    pos += 8 + size
assert directory is not None and len(directory) % 92 == 0
stream, stream_name = source(ROOT / "TRACKS/STREAML2RA.BUN")
for pos in range(0, len(directory), 92):
    section = struct.unpack_from("<H", directory, pos + 8)[0]
    start, size = words(directory, pos + 20, 2)
    assert start + size <= len(stream)
    walk(stream, start, start + size, stream_name, section)
del stream
for path in sorted((ROOT / "GLOBAL").iterdir()):
    if path.suffix.lower() not in (".bin", ".bun"):
        continue
    data, name = source(path)
    walk(data, 0, len(data), name, "global")
    # Preserve matches even when a file has a different/unrecognized framing.
    if any(f["source"] == name for f in failures):
        for key_name, key in KEYS.items():
            at = data.find(struct.pack("<I", key))
            while at >= 0:
                key_hits.append(dict(source=name, owner="global", key_name=key_name,
                                     key=f"0x{key:08x}", offset=at,
                                     framing="raw byte hit in partially parsed file; no binding claim"))
                at = data.find(struct.pack("<I", key), at + 1)

summary = dict(
    boundary="All 720 bounded STREAML2RA sections, global L2RA, all GLOBAL .bun/.bin files; .lzc and other directories excluded",
    method="LE chunk framing, bounded high-bit recursion; original inputs opened read-only",
    model_chunks=len(records), model_keys=len({r.get("key") for r in records}),
    source_files=files, chunk_counts=dict(sorted(counts.items())),
    model_sources=dict(Counter(r["source"] for r in records)),
    candidate_model_matches=[r for r in records if r.get("key") in {f"0x{k:08x}" for k in KEYS.values()}],
    key_hit_counts=dict(Counter(h["key_name"] for h in key_hits)),
    parse_coverage_failures=failures,
    limitations=["No decompression or interpretation of unknown leaf chunks",
                 "A raw key occurrence is a search lead, not a verified collision/behavior association",
                 "The collision header format is reused from the previously recovered GLOBALB path; record semantics remain raw"])
OUT.mkdir(parents=True, exist_ok=True)
placements = list(csv.DictReader((OUT / "placements.csv").open(newline="")))
by_owner = {}
by_scene_index = {}
for placement in placements:
    by_scene_index.setdefault((placement["disk_section"], int(placement["scene_id"]), int(placement["placement_ordinal"])), []).append(placement)
    xyz = list(map(float, placement["translation_native"].split()))
    by_owner.setdefault(placement["disk_section"], []).append((placement, [-xyz[1], xyz[2], xyz[0]]))
cone_rows = [row for row in prop_rows if row["smackable_key"] == "0x390ca828"]
assert handle_table is not None
for row in prop_rows:
    handle = row["scenery_handle"]
    if handle * 6 + 6 > len(handle_table):
        row["scenery_join"] = {"status": "handle outside table"}
        continue
    scene_id, index, flags, raw5 = struct.unpack_from("<hhBB", handle_table, handle * 6)
    matches = by_scene_index.get((str(row["disk_owner"]), scene_id, index), [])
    join = dict(handle=handle, table_source="TRACKS/L2RA.BUN", table_row_offset=handle_payload_offset+handle*6,
                scene_id=scene_id, placement_index=index, flags=flags, raw_byte5=raw5,
                matches=len(matches), status="exact handle-table identity" if len(matches)==1 else "unresolved scene placement")
    if len(matches) == 1:
        placement = matches[0]
        xyz = list(map(float, placement["translation_native"].split()))
        join.update(placement_id=placement["placement_id"], model_name=placement["model_name"],
                    solid_keys=placement["solid_keys"], model_raw_3c=placement["model_raw_3c"],
                    position_distance=math.dist(row["position_physics"][:3],[-xyz[1],xyz[2],xyz[0]]))
    row["scenery_join"] = join
for row in cone_rows:
    assert row["scenery_join"]["status"] == "exact handle-table identity"
    assert row["scenery_join"]["position_distance"] < 0.002
summary["prop_registration_rows"] = len(prop_rows)
summary["scenery_handle_count"] = len(handle_table)//6
summary["prop_join_status"] = dict(Counter(r["scenery_join"]["status"] for r in prop_rows))
summary["cone_class_exact_joins"] = dict(Counter(r["scenery_join"]["model_name"] for r in cone_rows))
summary["carp_entry_count"] = len(carp_entries)
summary["carp_key_hits_both_endians"] = sum(len(e.get("key_hits",[])) for e in carp_entries)
summary["scenery_join_evidence"] = "7311f0/723c90/7313c0: global34108 payload, six-byte handle, signed scene/index; 681620 record+2c handle"
(OUT / "prop-placement-34027.json").write_text(json.dumps(prop_rows, indent=2) + "\n")
(OUT / "cone-34027-exact-joins.json").write_text(json.dumps(cone_rows, indent=2) + "\n")
(OUT / "carp-entry-metadata.json").write_text(json.dumps(carp_entries, indent=2) + "\n")
(OUT / "collision-models.json").write_text(json.dumps(records, indent=2) + "\n")
(OUT / "collision-key-hits.json").write_text(json.dumps(key_hits, indent=2) + "\n")
(OUT / "collision-chunk-summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps({k: summary[k] for k in ("model_chunks", "model_keys", "model_sources", "key_hit_counts")}))
print("coverage failures", len(failures), "candidate model matches", len(summary["candidate_model_matches"]))
