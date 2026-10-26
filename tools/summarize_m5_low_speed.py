"""Summarize reconstruction low-speed traces; no original parity inference."""
import argparse,csv,json,math
from pathlib import Path

def summarize(path):
    with path.open(encoding='utf-8-sig',newline='') as file:
        rows=list(csv.DictReader(file))
    f=lambda r,k:float(r[k])
    expected={'keyboard_brake_hold':3,'partial_throttle':10,'full_launch':15,'upshift_downshift':30,'reverse_to_forward':15,'recovered_keyboard_brake_hold':3,'recovered_keyboard_partial':10,'recovered_keyboard_launch':15,'recovered_keyboard_reverse_forward':15}.get(path.stem,20)
    zero=[r for r in rows if abs(f(r,'hud_rounded_kmh'))==0]
    moving=[r for r in zero if f(r,'speed_mps')>1e-6]
    first=moving[0] if moving else None
    tail=[r for r in rows if f(r,'time_s')>=f(rows[-1],'time_s')-5]
    changes=[]
    previous=None
    for r in rows:
        gear=f(r,'gear')
        if gear!=previous: changes.append({'time_s':f(r,'time_s'),'gear':gear,'rpm':f(r,'rpm'),'speed_mps':f(r,'speed_mps'),'clutch_state':f(r,'clutch_state')});previous=gear
    snapshot_fields=['time_s','phase','speed_mps','hud_unrounded_kmh','rpm','gear','clutch_state','clutch_remaining_s','shaft_torque_nm','net_engine_nm','stop_action','integration_velocity_before_z','integrated_velocity_z','integration_force_n_z','next_force_before_stop_n_z','next_force_n_z','velocity_before_stop_z','velocity_after_stop_z'] + [k for k in ['automatic_shift_remaining_s','automatic_manual_lockout_s','automatic_candidate'] if k in rows[0]]
    snapshot_fields += [f'{field}_{i}' for i in range(4) for field in ['omega_radps','drive_torque_nm','other_torque_nm','long_force_n','normal_load_n','brake_input','brake_torque_nm','locked','normal_y']]
    return {'rows':len(rows),'expected_duration_s':expected,'complete_duration':abs(f(rows[-1],'time_s')-expected)<1e-6,'duration_s':f(rows[-1],'time_s'),'hud_zero_max_abs_speed_mps':max((abs(f(r,'speed_mps')) for r in zero),default=0),'hud_zero_max_step_displacement_m':max((math.sqrt(sum(f(r,'step_d'+a+'_m')**2 for a in 'xyz')) for r in zero),default=0),'tail_max_abs_shaft_torque_nm':max(abs(f(r,'shaft_torque_nm')) for r in tail),'tail_max_abs_next_force_z_n':max(abs(f(r,'next_force_n_z')) for r in tail),'phases':{phase:{'rows':len(pr),'min_speed_mps':min(f(r,'speed_mps') for r in pr),'max_speed_mps':max(f(r,'speed_mps') for r in pr),'path_m':sum(math.sqrt(sum(f(r,'step_d'+a+'_m')**2 for a in 'xyz')) for r in pr)} for phase in sorted({r['phase'] for r in rows}) for pr in [[r for r in rows if r['phase']==phase]]},'final_position_m':[f(rows[-1],a+'_m') for a in 'xyz'],'final_speed_mps':f(rows[-1],'speed_mps'),'tail_min_speed_mps':min(f(r,'speed_mps') for r in tail),'tail_max_speed_mps':max(f(r,'speed_mps') for r in tail),'hud_zero_rows':len(zero),'hud_zero_forward_rows':len(moving),'hud_zero_horizontal_path_m':sum(math.hypot(f(r,'step_dx_m'),f(r,'step_dz_m')) for r in zero),'hud_zero_signed_initial_forward_displacement_m':-sum(f(r,'step_dz_m') for r in zero),'hud_zero_path_m':sum(math.sqrt(sum(f(r,'step_d'+a+'_m')**2 for a in 'xyz')) for r in zero),'stop_action_counts':{str(i):sum(f(r,'stop_action')==i for r in rows) for i in range(3)},'gear_changes':changes,'first_hud_zero_forward':{k:first[k] for k in snapshot_fields} if first else None,'last_row':{k:rows[-1][k] for k in snapshot_fields}}

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('directory',type=Path);parser.add_argument('--output',type=Path);parser.add_argument('--reference',type=Path);args=parser.parse_args()
    result={p.stem:summarize(p) for p in sorted(args.directory.glob('*.csv'))}
    if args.reference:
        baseline={p.stem:summarize(p) for p in sorted(args.reference.glob('*.csv'))}
        result={'current':result,'reference':baseline,'delta':{name:{key:values[key]-baseline[name][key] for key in ['final_speed_mps','hud_zero_path_m','hud_zero_max_abs_speed_mps','tail_max_abs_shaft_torque_nm']} for name,values in result.items() if name in baseline}}
    output=json.dumps(result,indent=2,allow_nan=False)
    if args.output:args.output.write_text(output+'\n',encoding='utf-8')
    else:print(output)
