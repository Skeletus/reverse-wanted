"""Recheck M5 MP3 sources, independent physics traces and completed validation.

Run after the documented capture/tests. This records observed results, not an
original-game sound parity score. Original files are opened read-only.
"""
import csv
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "analysis/m5"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rows(path):
    with path.open(newline="") as f:
        return list(csv.DictReader(f))


def passed(name):
    text = (BASE / name).read_text(encoding="utf-8-sig")
    results = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed;", text)
    assert results and not any(int(failed) for _, failed in results), name
    assert "test result: FAILED" not in text, name
    return sum(int(count) for count, _ in results)


def telemetry(path):
    text = path.read_text(encoding="utf-8-sig")
    found = re.findall(r"audio_buffers=\d+[^\r\n]+", text)
    assert found, str(path)
    pairs = dict(item.split("=", 1) for item in found[-1].split(","))
    assert int(pairs["audio_frames"]) > 0
    for key in ["audio_errors", "audio_deadline_overruns", "audio_invalid_commands", "audio_grain_rejected"]:
        assert int(pairs[key]) == 0, (path, key, pairs[key])
    return pairs


def main():
    inventory = json.loads((BASE / "vehicle-audio-transformation-source-recheck.json").read_text())
    sources = []
    for item in inventory["files"]:
        actual = sha(Path(item["source"]))
        assert actual == item["sha256"], item["source"]
        sources.append(dict(item, unchanged=True))
    mp3 = Path("D:/DESCARGAS/Need for Speed Most Wanted - NFSMW - BMW M3 GTR Engine Sound.mp3")
    assert sha(mp3) == "7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991"
    roll = []
    for original in sorted((BASE / "body-roll-scenarios").glob("*.csv")):
        actual = BASE / "vehicle-audio-mp3-roll" / original.name
        assert original.read_bytes() == actual.read_bytes(), original.name
        roll.append(dict(file=original.name, sha256=sha(actual), identical=True))
    assert len(roll) == 12
    scenarios = rows(BASE / "vehicle-audio-mp3-stage3-shifts/summary.csv")
    assert len(scenarios) == 11
    for row in scenarios:
        for key in ["grain_rejections", "invalid_commands", "collision_steps", "boundary_steps"]:
            assert int(row[key]) == 0, (row["scenario"], key)
    stages = []
    for folder in ["vehicle-audio-transformation-corrected", "vehicle-audio-mp3-stage1-decoder", "vehicle-audio-mp3-stage2-startup", "vehicle-audio-mp3-stage3-shifts"]:
        summary = rows(BASE / folder / "summary.csv")
        assert len(summary) == 11
        stages.append(dict(folder=folder, scenarios=len(summary),
                           frames=sum(int(x["frames"]) for x in summary),
                           clipped_channel_samples=sum(int(x["clipped_channel_samples"]) for x in summary),
                           maximum_peak=max(float(x["peak_before_saturation"]) for x in summary)))
    tests = dict(workspace=passed("vehicle-audio-mp3-stage3-tests.log"),
                 installed=passed("vehicle-audio-mp3-stage3-installed-tests.log"),
                 added_installed_shift=passed("vehicle-audio-mp3-final-shift-installed.log"))
    tests["total"] = sum(tests.values())
    comparisons = []
    for folder in ["vehicle-audio-mp3-stage3-comparison", "vehicle-audio-mp3-final-comparison"]:
        path = BASE / folder / "comparison.json"
        comparison = json.loads(path.read_text())
        assert comparison["all_required_invariants_identical"]
        assert len(comparison["required_invariant_fields"]) == 151
        assert len(comparison["scenarios"]) == 11
        comparisons.append(dict(file=str(path.relative_to(ROOT)), sha256=sha(path),
                                invariant_fields=151, all_identical=True))
    startup = json.loads((BASE / "vehicle-audio-mp3-stage2-comparison/validation.json").read_text())
    assert len(startup["scenarios"]) == 11
    assert all(not row["unexpected_changes"] for row in startup["scenarios"].values())
    reference_pcm = []
    for folder in ["vehicle-audio-mp3-reference", "vehicle-audio-mp3-stage1-reference", "vehicle-audio-mp3-stage2-reference", "vehicle-audio-mp3-final-reference"]:
        path = BASE / folder / "reference-full.wav"
        assert sha(path) == "dcd2037a2281cc72c37e06ff3d00e283c408ba021da006c27ec985aaa6a9c07d"
        reference_pcm.append(dict(file=str(path.relative_to(ROOT)), sha256=sha(path)))
    for name in ["vehicle-audio-mp3-final-build.log", "vehicle-audio-mp3-final-clippy.log"]:
        content = (BASE / name).read_text(encoding="utf-8-sig")
        assert "Finished" in content and "error:" not in content, name
    assert not (BASE / "vehicle-audio-mp3-final-fmt.log").read_text(encoding="utf-8-sig").strip()
    result = dict(original_sources=sources, all_original_sources_unchanged=True,
                  mp3=dict(source=str(mp3), sha256=sha(mp3), unchanged=True),
                  roll=roll, stages=stages, tests=tests, comparisons=comparisons,
                  startup_only_invariance=True, unchanged_reference_pcm=reference_pcm,
                  device=telemetry(BASE / "vehicle-audio-mp3-device/device-report.txt"),
                  scripted_playable=telemetry(BASE / "vehicle-audio-mp3-scripted-runtime/stdout.txt"),
                  note="Static native ports and host regressions; unmatched reference conditions do not establish exact audio parity.")
    (BASE / "vehicle-audio-mp3-regression.json").write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8")
    print(json.dumps(dict(source_files=len(sources), roll_traces=len(roll), stages=stages, tests=tests), indent=2))


if __name__ == "__main__":
    main()
