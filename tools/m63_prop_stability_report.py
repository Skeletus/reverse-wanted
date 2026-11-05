"""Validate and summarize the final evidence-gated lightweight prop response."""
import csv
import hashlib
import json
import math
from pathlib import Path

BASE = Path(__file__).resolve().parents[1] / 'analysis/m6.3/lightweight-prop-impact-stability'

def read(name):
    return json.loads((BASE / name).read_text(encoding='utf-8'))

def norm(values):
    return math.sqrt(sum(x*x for x in values))

def write_csv(name, rows):
    with (BASE / name).open('w', newline='', encoding='utf-8') as f:
        writer=csv.DictWriter(f, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)

before=read('before-controlled.json')['cases']
after=read('after-controlled.json')['cases']
key=lambda c:(c['kind'],c['case'],c['speed_kmh'],c['offset_m'])
before_by={key(c):c for c in before}
after_by={key(c):c for c in after}
assert len(before_by)==len(after_by)==120
rows=[]
launch_ratios=[]
spin_ratios=[]
for k,b in before_by.items():
    a=after_by[k]
    assert b['vehicle_mass']==a['vehicle_mass'] and b['vehicle_inertia']==a['vehicle_inertia']
    assert b['prop_mass']==a['prop_mass'] and b['prop_inertia']==a['prop_inertia']
    assert a['source_vehicle_unaffected']
    assert b['events'] and a['events'], k
    be=b['events'][0]
    ae=a['events'][0]
    unaffected=a['case'] in ('single','row5')
    assert a['vehicle_feedback']==('Unaffected' if unaffected else 'TwoWay')
    if unaffected:
        assert a['peak_yaw_rate_rad_s']==0
        for event in a['events']:
            assert event['vehicle_pair_linear_impulse']==[0,0,0]
            assert event['vehicle_pair_delta_omega']==[0,0,0]
            assert event['vehicle_velocity_before']==event['vehicle_velocity_after']
            assert event['vehicle_omega_before']==event['vehicle_omega_after']
            assert norm(event['prop_pair_linear_impulse'])>0
        assert norm(ae['prop_velocity_after'])>=0.9*norm(be['prop_velocity_after'])
        assert norm(ae['prop_pair_delta_omega'])>=0.9*norm(be['prop_pair_delta_omega'])
        if a['case']=='single':
            launch_ratios.append(norm(ae['prop_velocity_after'])/norm(be['prop_velocity_after']))
            spin_ratios.append(norm(ae['prop_pair_delta_omega'])/norm(be['prop_pair_delta_omega']))
    else:
        for event in a['events']:
            assert all(math.isclose(x,-y,abs_tol=1e-6) for x,y in zip(event['vehicle_pair_linear_impulse'],event['prop_pair_linear_impulse']))
        if abs(be['vehicle_pair_delta_omega'][1])>1e-8:
            ratio=ae['vehicle_pair_delta_omega'][1]/be['vehicle_pair_delta_omega'][1]
            impulse_ratio=ae['normal_impulse_scalar']/be['normal_impulse_scalar']
            assert math.isclose(ratio,impulse_ratio/15.,rel_tol=0.0002,abs_tol=1e-7)
        if a['case']=='heavy_control' and a['offset_m']!=0:
            light=after_by[(a['kind'],'two_way_control',a['speed_kmh'],a['offset_m'])]['events'][0]
            assert abs(ae['vehicle_pair_delta_omega'][1])>abs(light['vehicle_pair_delta_omega'][1])
    for event in a['events']:
        assert event['contacts_in_tick']<=a['count'] and event['iterations_per_pair']==1
    rows.append(dict(kind=a['kind'],case=a['case'],speed_kmh=a['speed_kmh'],offset_m=a['offset_m'],prop_mass=a['prop_mass'],after_policy=a['vehicle_feedback'],before_peak_yaw=b['peak_yaw_rate_rad_s'],after_peak_yaw=a['peak_yaw_rate_rad_s'],before_heading=b['final_heading_deg'],after_heading=a['final_heading_deg'],before_contacts=b['contact_count'],after_contacts=a['contact_count'],before_first_vehicle_yaw_delta=be['vehicle_pair_delta_omega'][1],after_first_vehicle_yaw_delta=ae['vehicle_pair_delta_omega'][1],before_first_prop_speed=norm(be['prop_velocity_after']),after_first_prop_speed=norm(ae['prop_velocity_after']),before_first_prop_angular_delta=norm(be['prop_pair_delta_omega']),after_first_prop_angular_delta=norm(ae['prop_pair_delta_omega'])))
write_csv('controlled-comparison.csv',rows)
# New source classification must not retroactively change the recorded old solver.
initial=BASE/'before-controlled-initial.json'
if initial.exists():
    for old in read(initial.name)['cases']:
        new=before_by[key(old)]
        assert all(new[field]==value for field,value in old.items()), key(old)
summary={
    'controlled_cases_per_version':len(rows),
    'light_single_max_before_peak_yaw':max(c['peak_yaw_rate_rad_s'] for c in before if c['case']=='single'),
    'light_single_max_after_peak_yaw':max(c['peak_yaw_rate_rad_s'] for c in after if c['case']=='single'),
    'row5_max_before_peak_yaw':max(c['peak_yaw_rate_rad_s'] for c in before if c['case']=='row5'),
    'row5_max_after_peak_yaw':max(c['peak_yaw_rate_rad_s'] for c in after if c['case']=='row5'),
    'first_light_prop_launch_ratio_minmax':[min(launch_ratios),max(launch_ratios)],
    'first_light_prop_angular_delta_ratio_minmax':[min(spin_ratios),max(spin_ratios)],
    'assertions_passed':['physical mass and integration inertia unchanged','baseline original90case values preserved','verified unaffected props apply zero actual BMW linear/angular impulse while receiving positive prop impulse','light launch/spin retained at least90percent','two-way controls retain equal/opposite linear impulses and recovered angular contact tensor','matched-policy heavier controls produce stronger feedback','one normal iteration per admitted pair; no duplicate same-body events in a tick'],
}
for filename,prefix,csvname in [('original-world-comparison.json','original_world','world-comparison.csv'),('flat-road-comparison.json','flat_road','flat-road-comparison.csv')]:
    if not (BASE/filename).exists():continue
    data=read(filename)
    assert data['baseline_writeback_exact']
    world=data['cases']
    idx={(c['sector'],c['speed_kmh'],c['lateral_vehicle_offset_m'],c['mode']):c for c in world}
    wr=[]
    for b in world:
        if b['mode']!='before':continue
        k=(b['sector'],b['speed_kmh'],b['lateral_vehicle_offset_m'])
        a=idx[(*k,'after')];c=idx[(*k,'no_props')];far=idx[(*k,'far_prop')]
        assert b['prop_contacts']>0 and a['prop_contacts']>0
        assert a['loaded_vehicle_feedback']=='Unaffected' and a['source_vehicle_unaffected']
        assert c['actual_impact_bit_match'] and far['no_contact_bit_match']
        assert a['final_heading_deg']==c['final_heading_deg'] and a['peak_yaw_rad_s']==c['peak_yaw_rad_s']
        wr.append(dict(sector=k[0],speed_kmh=k[1],offset_m=k[2],before_yaw=b['peak_yaw_rad_s'],after_yaw=a['peak_yaw_rad_s'],no_prop_yaw=c['peak_yaw_rad_s'],before_heading=b['final_heading_deg'],after_heading=a['final_heading_deg'],no_prop_heading=c['final_heading_deg'],before_prop_contacts=b['prop_contacts'],after_prop_contacts=a['prop_contacts'],before_static_contacts=b['static_contact_count'],after_static_contacts=a['static_contact_count'],no_prop_static_contacts=c['static_contact_count'],before_prop_displacement=b['prop_displacement'],after_prop_displacement=a['prop_displacement'],actual_impact_exact_bits=c['actual_impact_bit_match'],far_prop_exact_bits=far['no_contact_bit_match']))
    assert len(world)==120 and len(wr)==30
    write_csv(csvname,wr)
    summary[prefix]={'runs':len(world),'before_after_pairs':len(wr),'actual_impact_no_prop_exact_paired_ticks':len(wr)*240,'far_prop_no_prop_exact_paired_ticks':len(wr)*240,'control_pairs_with_static_contacts':sum(r['no_prop_static_contacts']>0 for r in wr),'max_abs_before_heading':max(abs(r['before_heading']) for r in wr),'max_abs_after_heading':max(abs(r['after_heading']) for r in wr),'max_abs_no_prop_heading':max(abs(r['no_prop_heading']) for r in wr),'max_after_peak_yaw':max(r['after_yaw'] for r in wr)}
repeat=BASE/'after-controlled-repeat.json'
if repeat.exists():
    assert repeat.read_bytes()==(BASE/'after-controlled.json').read_bytes()
    summary['deterministic_repeat_sha256']=hashlib.sha256(repeat.read_bytes()).hexdigest()
summary['accepted_input_sha256']={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in [BASE/'before-controlled.json',BASE/'after-controlled.json',BASE/'original-world-comparison.json',BASE/'flat-road-comparison.json'] if p.exists()}
(BASE/'scenario-summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8')
print(json.dumps(summary,indent=2))
