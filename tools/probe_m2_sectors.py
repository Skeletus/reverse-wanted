"""Read-only, bounded Rockport streaming/placement inspection; no asset extraction.

Field interpretations are hypotheses until linked to native evidence in
analysis/m2/sector-findings.md. Offsets in the report are absolute file offsets.
"""
import argparse
from collections import Counter
import hashlib
import json
import math
import mmap
from pathlib import Path
import struct


def chunks(data, start=0, end=None):
    end = len(data) if end is None else end
    while start < end:
        if start + 8 > end:
            raise ValueError(f"truncated header at {start:#x}")
        ident, size = struct.unpack_from("<II", data, start)
        stop = start + 8 + size
        if stop > end:
            raise ValueError(f"chunk exceeds parent at {start:#x}")
        yield start, ident, size
        start = stop


def scenery(data, offset, size):
    result = {"offset": offset, "bytes": size + 8, "models": [], "placements": []}
    for p, ident, length in chunks(data, offset + 8, offset + 8 + size):
        if ident == 0x34101:
            aligned = (p + 8 + 15) & ~15
            result["sector_id"] = struct.unpack_from("<I", data, aligned + 12)[0]
        elif ident == 0x34102:
            assert length % 72 == 0
            for pos in range(p + 8, p + 8 + length, 72):
                result["models"].append({"offset": pos,
                    "name": data[pos:pos+24].split(b"\0")[0].decode("ascii"),
                    "keys": [f"{v:08x}" for v in struct.unpack_from("<4I", data, pos+24)]})
        elif ident == 0x34103:
            aligned = (p + 8 + 15) & ~15
            assert (p + 8 + length - aligned) % 64 == 0
            for pos in range(aligned, p + 8 + length, 64):
                bounds = struct.unpack_from("<6f", data, pos)
                translation = struct.unpack_from("<3f", data, pos+32)
                assert all(math.isfinite(v) for v in bounds + translation)
                assert all(bounds[n] <= bounds[n+3] for n in range(3))
                result["placements"].append({"offset": pos, "bounds": bounds,
                    "flags": f"{struct.unpack_from('<I', data, pos+24)[0]:08x}",
                    "translation": translation,
                    "matrix_i16": struct.unpack_from("<9h", data, pos+44),
                    "model_index": struct.unpack_from("<H", data, pos+62)[0]})
    assert all(p["model_index"] < len(result["models"]) for p in result["placements"])
    return result


def inspect(root, sector):
    track = root / "TRACKS" / "L2RA.BUN"
    stream = root / "TRACKS" / "STREAML2RA.BUN"
    data = track.read_bytes()
    directory = next((p, size) for p, ident, size in chunks(data) if ident == 0x34110)
    p, size = directory
    assert size % 92 == 0
    entries = []
    with stream.open("rb") as handle, mmap.mmap(handle.fileno(), 0, access=mmap.ACCESS_READ) as world:
        top = list(chunks(world))
        boundary = {p for p, _, _ in top} | {len(world)}
        for pos in range(p+8, p+8+size, 92):
            words = struct.unpack_from("<23I", data, pos)
            start, length = words[5:7]
            assert start % 2048 == 0
            assert start in boundary and start+length in boundary
            local = list(chunks(world, start, start+length))
            entries.append({"directory_offset": pos, "section_id": words[2] & 0xffff,
                "stream_offset": start, "stream_bytes": length,
                "repeated_length": words[7], "metadata_length_candidate": words[8],
                "order_candidate": words[9], "chunk_counts": dict(Counter(f"{i:08x}" for _, i, _ in local))})
        selected = next(e for e in entries if e["section_id"] == sector)
        local = list(chunks(world, selected["stream_offset"], selected["stream_offset"]+selected["stream_bytes"]))
        scenes = [scenery(world, p, size) for p, i, size in local if i == 0x80034100]
        result = {"originals_read_only": True, "interpretation_status": "empirical; see native evidence in sector-findings.md",
            "track": str(track), "track_sha256": hashlib.sha256(data).hexdigest(),
            "stream": str(stream), "stream_bytes": len(world),
            "stream_sha256": hashlib.sha256(world).hexdigest(),
            "directory_chunk_offset": directory[0], "entry_count": len(entries),
            "all_ranges_on_chunk_boundaries": True, "directory": entries,
            "selected": selected, "selected_chunks": [{"offset": p, "id": f"{i:08x}", "bytes": size+8} for p, i, size in local],
            "scenery": scenes}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--game-root", type=Path, required=True)
    parser.add_argument("--sector", type=int, default=141)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = inspect(args.game_root, args.sector)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8")
    print(json.dumps({"directory_entries": result["entry_count"], "sector": result["selected"],
        "models": sum(len(s["models"]) for s in result["scenery"]),
        "placements": sum(len(s["placements"]) for s in result["scenery"])}))


if __name__ == "__main__":
    main()
