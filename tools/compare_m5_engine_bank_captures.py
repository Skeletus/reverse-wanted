"""Compare deterministic pre/post CAR66 integration captures, without normalizing.

This checks shared physical telemetry exactly and describes mix changes; it does
not estimate original-game engine pitch or score original-game audio parity.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path

import numpy as np

from compare_m5_audio_manual import describe, features, read


def rows(path):
    with path.open(newline="") as f:
        return list(csv.DictReader(f))


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--transformation", action="store_true", help="Validate BMW RPM-curve/throttle-history change; preserve physics, filtered RPM and complete SKID state")
    parser.add_argument("--title",default=None)
    parser.add_argument("--before-label",default=None)
    parser.add_argument("--after-label",default=None)
    args = parser.parse_args()
    selftest = args.before.resolve() == args.after.resolve()
    report = {"selftest_same_input_directory": selftest, "before": str(args.before.resolve()), "after": str(args.after.resolve()),
              "transformation_validation": args.transformation,
              "note": "Same deterministic Rust scenarios. Source amplitudes unchanged; no gain normalization. Original recording is not a matched run.", "scenarios": {}}
    physical = ["time_s", "phase", "throttle", "brake", "steer", "handbrake", "shift_delta", "shift_accepted", "paused", "reset_serial", "x", "y", "z", "speed_kmh", "crank_rpm", "gear", "clutch_state", "clutch_remaining", "shift_remaining", "net_engine_torque", "roll", "pitch", "wx", "wy", "wz", "physics_collided", "physics_boundary"]
    physical += [f"wheel{w}_{k}" for w in range(4) for k in ["omega", "slip_velocity", "lateral_velocity", "grip_ratio", "load", "compression", "long_force", "lat_force", "grounded", "locked", "brake_torque", "handbrake_torque"]]
    if args.transformation:
        declared_before = {r["scenario"] for r in rows(args.before / "summary.csv")}
        declared_after = {r["scenario"] for r in rows(args.after / "summary.csv")}
        if len(declared_before) != 11 or declared_before != declared_after:
            raise ValueError("Requires complete matching eleven-scenario summaries")
        if {p.stem for p in args.after.glob("*.wav")} != declared_after:
            raise ValueError("Capture WAV inventory differs from completed summary")
    for before_path in sorted(args.before.glob("*.wav")):
        after_path = args.after / before_path.name
        if not after_path.exists():
            raise ValueError(f"Missing after capture: {after_path}")
        before, after = read(before_path), read(after_path)
        br, ar = rows(before_path.with_suffix(".csv")), rows(after_path.with_suffix(".csv"))
        if before.shape != after.shape or len(br) != len(ar):
            raise ValueError(f"Scenario clock mismatch: {before_path.stem}")
        missing = [k for k in physical if k not in br[0] or k not in ar[0]]
        if missing:
            raise ValueError(f"Missing physical telemetry: {missing}")
        mismatches = {k: sum(b[k] != a[k] for b, a in zip(br, ar)) for k in physical}
        mismatches = {k: count for k, count in mismatches.items() if count}
        shared = sorted((set(br[0]) & set(ar[0])) - {"pcm_peak", "clipped_samples"})
        shared_mismatches = {k: sum(b[k] != a[k] for b, a in zip(br, ar)) for k in shared}
        shared_mismatches = {k: count for k, count in shared_mismatches.items() if count}
        if args.transformation:
            must_match = sorted(set(physical + ["filtered_rpm"] + [k for k in shared if k.startswith(("voice", "skid_"))]))
            missing_required = [k for k in must_match if k not in br[0] or k not in ar[0]]
            if missing_required:
                raise ValueError(f"Missing required invariant fields: {missing_required}")
            unexpected = {k: shared_mismatches[k] for k in must_match if k in shared_mismatches}
            if unexpected:
                raise AssertionError(f"Physics/filtered-RPM/SKID changed in {before_path.stem}: {unexpected}")
            if any(int(r[k]) != 0 for r in ar for k in ["grain_rejections", "invalid_commands"]):
                raise AssertionError(f"Invalid command/rejected grain in {before_path.stem}")
        difference = after - before
        stat = {"seconds": len(before)/48000, "physics_fields_compared": len(physical), "physics_rows_compared": len(br), "physics_mismatches": mismatches,
                "common_state_fields_compared": len(shared), "common_state_mismatches": shared_mismatches,
                "before": dict(describe(before), sha256=hashlib.sha256(before_path.read_bytes()).hexdigest(), pre_saturation_clipped_channel_samples=int(br[-1]["clipped_samples"])),
                "after": dict(describe(after), sha256=hashlib.sha256(after_path.read_bytes()).hexdigest(), pre_saturation_clipped_channel_samples=int(ar[-1]["clipped_samples"])),
                "mix_difference": describe(difference)}
        if args.transformation:
            stat["required_invariant_fields_compared"] = len(must_match)
            stat["required_invariants_identical"] = True
            changed_ranges = {}
            for k in shared_mismatches:
                try:
                    bv=np.array([float(r[k]) for r in br]);av=np.array([float(r[k]) for r in ar])
                except ValueError:
                    continue
                changed_ranges[k] = {"before_min":float(bv.min()),"before_max":float(bv.max()),"after_min":float(av.min()),"after_max":float(av.max()),"max_absolute_difference":float(np.max(np.abs(av-bv)))}
            stat["changed_audio_ranges"] = changed_ranges
        stat["after_minus_before_rms_db"] = stat["after"]["rms_dbfs"] - stat["before"]["rms_dbfs"]
        report["scenarios"][before_path.stem] = stat
    report["all_physical_telemetry_identical"] = all(not s["physics_mismatches"] for s in report["scenarios"].values())
    report["all_common_state_telemetry_identical"] = all(not s["common_state_mismatches"] for s in report["scenarios"].values())
    report["common_state_fields"] = shared
    if args.transformation:
        report["required_invariant_fields"] = must_match
        report["all_required_invariants_identical"] = True
        changes=[s["changed_audio_ranges"].get("mapped_rpm",{}) for s in report["scenarios"].values()]
        report["maximum_paired_mapped_rpm_difference"] = max(c.get("max_absolute_difference",0) for c in changes)
        if not selftest and report["maximum_paired_mapped_rpm_difference"]==0:
            raise AssertionError("Transformation validation expected an active mapped-RPM change")
        report["pre_saturation_clipped_channel_samples_before"] = sum(s["before"]["pre_saturation_clipped_channel_samples"]for s in report["scenarios"].values())
        report["pre_saturation_clipped_channel_samples_after"] = sum(s["after"]["pre_saturation_clipped_channel_samples"]for s in report["scenarios"].values())
        report["total_channel_samples"] = sum(s["after"]["frames"]*2 for s in report["scenarios"].values())
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "comparison.json").write_text(json.dumps(report, indent=2)+"\n")

    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    case = "manual_79_128_kmh_shifts"
    plot_rows=4 if args.transformation else 3
    fig, axes = plt.subplots(plot_rows,2,figsize=(16,12 if args.transformation else 10),sharex=True,gridspec_kw={"height_ratios":[1,3,1,1] if args.transformation else [1,3,1]})
    labels=["Before: CAR66 included; previous audio RPM mapping", "After: recovered BMW RPM curve + throttle-history initialization"] if args.transformation else ["Before: Ginsu + SKID", "After: original CAR66 auxiliary graph included"]
    labels=[args.before_label or labels[0],args.after_label or labels[1]]
    for col, (directory,title) in enumerate(zip([args.before,args.after],labels)):
        pcm = read(directory / f"{case}.wav")
        f = features(pcm,0)
        axes[0,col].plot(f["rms_time"],f["rms_dbfs"])
        axes[0,col].set(title=title,ylabel="Stereo mix RMS dBFS",ylim=(-80,0))
        mesh=axes[1,col].pcolormesh(f["centers"],f["freq"],10*np.log10(f["power"]+1e-15),vmin=-90,vmax=-35,shading="auto",cmap="viridis")
        axes[1,col].set(ylabel="Whole mix frequency Hz",ylim=(0,5000))
        r=rows(directory/f"{case}.csv")
        t=[float(x["time_s"]) for x in r]
        axes[2,col].plot(t,[float(x["crank_rpm"]) for x in r],label="Physical crank RPM")
        if args.transformation:
            axes[2,col].plot(t,[float(x["filtered_rpm"]) for x in r],label="Filtered RPM",alpha=.7)
            axes[2,col].plot(t,[float(x["mapped_rpm"]) for x in r],label="Audio-mapped RPM",linestyle="--")
            axes[2,col].legend(fontsize=8,loc="lower right")
            axes[3,col].plot(t,[float(x["accel_q15"])/32767 for x in r],label="Ginsu accel Q15 /32767")
            axes[3,col].plot(t,[float(x["decel_q15"])/32767 for x in r],label="Ginsu decel Q15 /32767")
            axes[3,col].plot(t,[float(x["engine_auxiliary_q15"])/32767 for x in r],label="Auxiliary Q15 /32767")
            axes[3,col].set(ylabel="Original gain controls",xlabel="Same Rust scenario seconds",ylim=(0,1.1))
            axes[3,col].legend(fontsize=8,loc="upper right")
        axes[2,col].set(ylabel="RPM states" if args.transformation else "Physical crank RPM",xlabel="Same Rust scenario seconds",ylim=(0,10000),xlim=(0,len(pcm)/48000))
        for row in range(plot_rows): axes[row,col].grid(alpha=.12)
    fig.suptitle(("SELFTEST: IDENTICAL INPUT FILES — " if selftest else "") + (args.title or ("BMW audio transformation" if args.transformation else "CAR66")) + " before/after; same scenarios/scales; no original parity claim")
    fig.subplots_adjust(right=.90,hspace=.15,wspace=.20)
    cb=fig.add_axes([.92,.34,.015,.35]);fig.colorbar(mesh,cax=cb,label="PSD dBFS/Hz")
    fig.savefig(args.output/"manual-before-after.png",dpi=140)
    plt.close(fig)
    lines=["# " + ("SELFTEST (identical input files): " if selftest else "") + (args.title or ("BMW audio RPM transformation" if args.transformation else "CAR66 auxiliary-bank integration")) + ": controlled Rust comparison", "", report["note"], "",
           f"Physical telemetry identical in all scenarios: **{report['all_physical_telemetry_identical']}**. Compared {len(physical)} physical fields per row, including all wheels, drivetrain state, position, body angular velocity and boundary/collision guards.", "",
           f"All {len(shared)} shared state/control fields identical in all scenarios: **{report['all_common_state_telemetry_identical']}**. This also covers existing Ginsu RPM/gain controls, complete original SKID packet, tire voice commands and invalid/rejected-command counters. Only PCM peak and clipped-sample counters are excluded because the audible mix changes. Full field list and any mismatches are in comparison.json.", "",
           "| Scenario | RMS before/after dBFS | Change dB | Pre-saturation clipped channel samples before/after |", "|---|---:|---:|---:|"]
    for name,s in report["scenarios"].items():
        lines.append(f"| {name} | {s['before']['rms_dbfs']:.2f} / {s['after']['rms_dbfs']:.2f} | {s['after_minus_before_rms_db']:+.2f} | {s['before']['pre_saturation_clipped_channel_samples']} / {s['after']['pre_saturation_clipped_channel_samples']} |")
    if args.transformation:
        lines[6] = f"All {len(must_match)} required invariant fields are **identical**: the 75 physical fields, filtered RPM, and every shared SKID packet/input/player field. Existing Ginsu mapped RPM/envelopes and engine-bank controls are expected to change; comparison.json reports each changed field, row count and numeric range. Audio is separated from physical state."
        lines += ["", f"Maximum paired audio-mapped RPM change: **{report['maximum_paired_mapped_rpm_difference']:.4f}**. This is a control-domain difference, not physical engine RPM or an inferred acoustic fundamental. The filter/physical RPM invariant is checked separately.", "", f"Pre-saturation clipped channel samples: **{report['pre_saturation_clipped_channel_samples_before']} → {report['pre_saturation_clipped_channel_samples_after']} / {report['total_channel_samples']}**. This remaining backend mixing limit must be reported; no arbitrary gain reduction is applied to conceal it."]
    lines += ["", "The plot uses the same FFT4096/Hann/hop1024 PSD settings and fixed -90..-35 dBFS/Hz scale in both columns. No amplitude normalization, time warping, synthetic engine layer, or guessed gain correction is used. A PCM difference is a whole-output difference after saturation; it cannot be called an isolated original bank stem.", "", "Compare the new mix with the retained original manual Q/E 26–36s excerpt separately. The original recording has no matched road, input timing, RPM telemetry or capture gain, so these before/after results establish the integration's effect and preserved simulation, not exact BMW timbre, loudness or pitch parity."]
    (args.output/"README.md").write_text("\n".join(lines)+"\n",encoding="utf-8")
    print(json.dumps(report,indent=2))


if __name__ == "__main__":
    main()
