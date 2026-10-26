"""Summarize measured Rust gear transitions; no original-game parity inference."""
import argparse, csv, json
from pathlib import Path


def summarize(directory):
    result = {}
    for path in sorted(Path(directory).glob("*.csv")):
        with path.open(newline="") as stream:
            rows = list(csv.DictReader(stream))
        if not rows or "gear" not in rows[0]:
            continue
        events = []
        for prior, current in zip(rows, rows[1:]):
            if prior["gear"] == current["gear"]:
                continue
            event = {"from": int(float(prior["gear"])), "to": int(float(current["gear"]))}
            for field in ["time_s", "speed_mps", "rpm", "throttle", "brake", "clutch_state", "clutch_remaining_s", "coupled_omega_radps", "shaft_torque_nm"]:
                if field in current:
                    event[field] = float(current[field])
            event["prior_rpm"] = float(prior["rpm"])
            events.append(event)
        result[path.stem] = {"rows": len(rows), "transitions": events, "final_gear": int(float(rows[-1]["gear"])), "final_speed_mps": float(rows[-1]["speed_mps"]), "max_rpm": max(float(row["rpm"]) for row in rows)}
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory")
    parser.add_argument("--reference")
    parser.add_argument("--output", required=True)
    args = parser.parse_args()
    output = {"authority": "Rust controlled replay; original executable static evidence is separate", "current": summarize(args.directory)}
    if args.reference:
        output["reference_rust"] = summarize(args.reference)
    Path(args.output).write_text(json.dumps(output, indent=2) + "\n", encoding="utf-8")
