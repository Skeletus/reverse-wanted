"""Validate startup-only command changes and plot actual final audio shift state."""
import argparse,csv,json,re
from pathlib import Path
import numpy as np
from compare_m5_engine_bank_captures import rows
from compare_m5_audio_manual import read,describe


def main():
    p=argparse.ArgumentParser(__doc__);p.add_argument("stage1",type=Path);p.add_argument("stage2",type=Path);p.add_argument("final",type=Path);p.add_argument("output",type=Path);a=p.parse_args()
    names={r["scenario"]for r in rows(a.stage1/"summary.csv")}
    if len(names)!=11 or names!={r["scenario"]for r in rows(a.stage2/"summary.csv")}:raise ValueError("Complete11 cases required")
    report=dict(stage1=str(a.stage1.resolve()),stage2=str(a.stage2.resolve()),scenarios={})
    for name in sorted(names):
        b=rows(a.stage1/(name+".csv"));c=rows(a.stage2/(name+".csv"));fields=sorted(set(b[0])&set(c[0]));allowed=[k for k in fields if re.fullmatch(r"engine_bank_voice[0-7]_gain",k)]+["pcm_peak","clipped_samples"]
        if len(b)!=len(c):raise AssertionError("Row count changed")
        changed={k:sum(x[k]!=y[k]for x,y in zip(b,c))for k in fields};changed={k:v for k,v in changed.items()if v}
        unexpected={k:v for k,v in changed.items()if k not in allowed}
        if unexpected:raise AssertionError(f"Startup changed unexpected controls:{name}:{unexpected}")
        bp=read(a.stage1/(name+".wav"));cp=read(a.stage2/(name+".wav"))
        if bp.shape!=cp.shape:raise AssertionError("PCM clock changed")
        report["scenarios"][name]=dict(rows=len(b),shared_fields=len(fields),required_unchanged_fields=len(fields)-len(allowed),changed_fields=changed,unexpected_changes=unexpected,before=describe(bp),after=describe(cp),clips_before=int(b[-1]["clipped_samples"]),clips_after=int(c[-1]["clipped_samples"]))
    final=rows(a.final/"manual_79_128_kmh_shifts.csv");report["final_csv_header_count"]=len(final[0]);report["final_manual_shift_transitions"]=[]
    keys=["gear","audio_shift_state","audio_shift_active"]
    for i,r in enumerate(final):
        if i==0 or any(r[k]!=final[i-1][k]for k in keys):
            report["final_manual_shift_transitions"].append({k:r[k]for k in ["time_s","gear","crank_rpm","audio_control_rpm","audio_engine_rpm","mapped_rpm","audio_shift_state","audio_shift_active","audio_shift_transition","audio_shift_scheduled_event"]})
    a.output.mkdir(parents=True,exist_ok=True);(a.output/"validation.json").write_text(json.dumps(report,indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    t=[float(r["time_s"])for r in final]
    fig,ax=plt.subplots(4,1,figsize=(15,11),sharex=True)
    for key,label in [("crank_rpm","Physical crank RPM"),("audio_control_rpm","Player-shaped audio control RPM"),("audio_engine_rpm","Shift-selected engine audio RPM"),("mapped_rpm","Profile-mapped playback control")]:ax[0].plot(t,[float(r[key])for r in final],label=label)
    maximum=max(float(r[k])for r in final for k in ["crank_rpm","audio_control_rpm","audio_engine_rpm","mapped_rpm"])
    ax[0].set(ylabel="RPM/control units",ylim=(0,maximum*1.05));ax[0].legend(ncol=2,fontsize=9)
    ax[1].step(t,[int(r["gear"])for r in final],label="Actual simulated gear",where="post");ax[1].step(t,[int(r["audio_shift_state"])for r in final],label="Native audio shift state",where="post");ax[1].set(ylabel="Gear / audio state");ax[1].legend()
    for key,label in [("accel_q15","GIN acceleration"),("decel_q15","GIN deceleration"),("engine_auxiliary_q15","Auxiliary bank"),("audio_engine_gain_q15","Audio Engine gain")]:ax[2].plot(t,[float(r[key])/32767 for r in final],label=label)
    ax[2].set(ylabel="Gain Q15 /32767",ylim=(0,1.1));ax[2].legend(ncol=2,fontsize=9)
    for key,label in [("audio_filtered_throttle_percent","Filtered throttle"),("audio_shift_throttle_percent","Shift throttle")]:ax[3].plot(t,[float(r[key])for r in final],label=label)
    ax[3].set(ylabel="Throttle percent",xlabel="Actual Rust manual scenario seconds",xlim=(0,8));ax[3].legend()
    for axis in ax:axis.grid(alpha=.2)
    fig.suptitle("Final manual8s: physical state → player shaping → native shift audio → playback control; MP3 has no gear labels")
    fig.tight_layout();fig.savefig(a.output/"final-shift-control-timeline.png",dpi=140);plt.close(fig)
    clips1=sum(s["clips_before"]for s in report["scenarios"].values());clips2=sum(s["clips_after"]for s in report["scenarios"].values())
    text=["# M5 stage2 startup-only validation and final audio state","",f"All11 cases pass: only effective engine_bank_voice*_gain and PCM peak/clipping differ from stage1. All other shared fields are exactly identical. Stage2 clips:{clips1}→{clips2}. Exact per-field counts are in validation.json.","",f"Final manual CSV contains{len(final[0])} columns. The timeline plots physical crank RPM, original player-shaped audio control RPM, native shift-selected RPM, profile-mapped playback units, actual gear, audio shift state, gain and throttle. It does not label MP3 events or modify simulation.","","Original MP4 manual upshifts are visually bounded to(32.3,32.4] and(33.9,34.0]. The Rust timeline uses actual simulated timestamps, with different roads/inputs; these are not synchronized original key or clutch times. MP3 has no gear/RPM telemetry. No time warp, amplitude normalization or subjective parity score is used."]
    (a.output/"README.md").write_text("\n".join(text)+"\n",encoding="utf-8")
    print(json.dumps(report,indent=2))


if __name__=="__main__":main()
