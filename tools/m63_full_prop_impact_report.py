"""Validate and summarize full-catalog controlled impacts; no original parity claim."""
import argparse
import collections
import json
import math
from pathlib import Path


def summarize(data):
    if not data.get('full_catalog') or data['baseline_snapshot']:
        raise ValueError('requires the current --after --full-catalog run')
    by_resource = collections.defaultdict(list)
    for case in data['cases']:
        by_resource[(case['attribute_key'], case['collision_key'])].append(case)
        unaffected = case['source_vehicle_unaffected']
        if unaffected and (case['peak_yaw_rate_rad_s'] != 0 or case['max_heading_deg'] != 0):
            raise ValueError(f"unexpected vehicle yaw: {case['kind']}")
        speed = math.sqrt(sum(v * v for v in case['vehicle_final_velocity']))
        if unaffected and abs(speed - case['speed_kmh'] / 3.6) > 1e-4:
            raise ValueError(f"unexpected BMW velocity change: {case['kind']}")
        for event in case['events']:
            if unaffected and (any(event['vehicle_pair_linear_impulse']) or any(event['vehicle_pair_delta_omega'])):
                raise ValueError('vehicle-unaffected contact fed an impulse into BMW')
            if not unaffected and any(abs(a + b) > 0.01 for a, b in zip(event['vehicle_pair_linear_impulse'], event['prop_pair_linear_impulse'])):
                raise ValueError('two-way pair did not conserve linear impulse')
        for prop in case['props']:
            if not all(math.isfinite(v) for field in ('position', 'velocity', 'omega') for v in prop[field]):
                raise ValueError('nonfinite prop trajectory')
    rows = []
    for key, cases in sorted(by_resource.items()):
        hits = sum(c['contact_count'] for c in cases)
        displacement = max(p['displacement'] for c in cases for p in c['props'])
        if hits == 0 or displacement <= 0:
            raise ValueError(f'resource {key} never contacted or moved; fixture is not validated')
        rows.append(dict(attribute_key=key[0], collision_key=key[1], model_name=cases[0]['kind'], cases=len(cases),
                         contacts=hits, missed_cases=sum(c['contact_count'] == 0 for c in cases),
                         max_displacement=displacement,
                         max_impulse=max(e['normal_impulse_scalar'] for c in cases for e in c['events']),
                         vehicle_unaffected=cases[0]['source_vehicle_unaffected'],
                         max_yaw_rate=max(c['peak_yaw_rate_rad_s'] for c in cases),
                         max_vehicle_feedback_impulse=max(abs(v) for c in cases for e in c['events'] for v in e['vehicle_pair_linear_impulse'])))
    return dict(scope='Controlled synthetic coupling with installed resources, no ground/gravity or original-game recording; vertically aligned test centers.',
                resources=len(rows), cases=len(data['cases']),
                contacts=sum(r['contacts'] for r in rows),
                missed_cases=sum(r['missed_cases'] for r in rows),
                all_resources_contacted=True, unaffected_profiles_zero_vehicle_feedback=True,
                two_way_pair_impulses_conserved=True, resources_detail=rows)


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('input', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    report = summarize(json.loads(args.input.read_text()))
    args.output.write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({k: v for k, v in report.items() if k != 'resources_detail'}))


if __name__ == '__main__':
    main()
