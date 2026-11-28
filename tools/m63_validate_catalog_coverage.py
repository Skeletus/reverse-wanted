"""Join completed BMW/reset sweeps to installed model identities and resource pairs."""
import argparse
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
REPORT = ROOT / "analysis/m6.3/full-prop-coverage"
TARGET = re.compile(r"^target=(.+) resource=([0-9a-f]{8})/([0-9a-f]{8}) contacts=(\d+) releases=(\d+) fragments=(\d+)$", re.M)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("logs", type=Path, nargs="+")
    args = parser.parse_args()
    inventory = json.loads((REPORT / "ORIGINAL-INVENTORY.json").read_bytes())
    models = {}
    for model in inventory["archetypes"]:
        resources = {(r["attribute_key"], r["collision_key"]) for r in model["runtime_support_records"]}
        for attribute, collision in resources:
            key = model["original_model_name"], attribute.removeprefix("0x"), collision.removeprefix("0x")
            if key in models:
                raise ValueError(f"ambiguous lane identity: {key}")
            models[key] = dict(identity=model["archetype_id"], model=key[0], attribute=key[1], collision=key[2])
    for path in args.logs:
        data = path.read_bytes()
        log = data.decode("utf-16" if data.startswith((b"\xff\xfe", b"\xfe\xff")) else "utf-8-sig").replace("\r", "")
        rows = TARGET.findall(log)
        total = re.search(r"^tested=(\d+) distinct_pairs=(\d+)$", log, re.M)
        if "test result: ok. 1 passed; 0 failed;" not in log or not total or int(total[1]) != len(rows):
            raise ValueError(f"incomplete test log: {path}")
        for name, attr, collider, contacts, releases, fragments in rows:
            row = models[name, attr, collider]
            if int(contacts) < 1:
                raise ValueError(f"no BMW contact: {name}")
            row.update(contacts=int(contacts), releases=int(releases), fragment_uploads=int(fragments),
                       log=path.resolve().relative_to(ROOT).as_posix())
    missing = [row["model"] for row in models.values() if "contacts" not in row]
    result = dict(playable=len(models), bmw_impact_and_reset=len(models)-len(missing),
                  missing=missing, models=list(models.values()))
    (REPORT / "continuation-validation" / "catalog-coverage.json").write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8")
    print(f"{result['bmw_impact_and_reset']}/{len(models)} registered models passed BMW impact and reset")
    if missing:
        raise SystemExit("Missing passes: " + ", ".join(missing))


if __name__ == "__main__":
    main()
