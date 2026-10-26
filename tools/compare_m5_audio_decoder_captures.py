"""Isolate original SSE engine-bank decoder correction: control state must match.

No normalization, EQ, pitch change or inferred original-game RPM matching.
"""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
from compare_m5_engine_bank_captures import rows
from compare_m5_audio_manual import read,describe,features
from measure_m5_mp3_reference import descriptors


def main():
    p=argparse.ArgumentParser(__doc__);p.add_argument("before",type=Path);p.add_argument("after",type=Path);p.add_argument("output",type=Path);args=p.parse_args()
    before_names={r["scenario"]for r in rows(args.before/"summary.csv")};after_names={r["scenario"]for r in rows(args.after/"summary.csv")}
    if len(before_names)!=11 or before_names!=after_names:raise ValueError("Requires complete matching11 scenarios")
    report=dict(before=str(args.before.resolve()),after=str(args.after.resolve()),scenarios={})
    windows=[("first_upper",1.766666667,2.066666667),("first_shift_before",1.725,2.025),("first_shift_after",2.225,2.525),("second_upper",3.083333333,3.383333333),("second_shift_after",3.541666667,3.841666667),("high_rpm",5.5,6.0),("downshift_region",6.5,7.0)]
    for name in sorted(before_names):
        bp=args.before/(name+".wav");ap=args.after/(name+".wav");b=read(bp);a=read(ap)
        br=rows(bp.with_suffix(".csv"));ar=rows(ap.with_suffix(".csv"))
        if b.shape!=a.shape or len(br)!=len(ar) or len(b)!=len(br)*400:raise AssertionError("Sample/telemetry clock changed")
        common=sorted((set(br[0])&set(ar[0]))-{"pcm_peak","clipped_samples"})
        changed={k:sum(x[k]!=y[k]for x,y in zip(br,ar))for k in common};changed={k:v for k,v in changed.items()if v}
        if changed:raise AssertionError(f"Decoder-only control invariance failed:{name}:{changed}")
        if any(int(r[k])for r in ar for k in ["grain_rejections","invalid_commands"]):raise AssertionError("Invalid commands/grains")
        d=a-b
        report["scenarios"][name]=dict(rows=len(br),common_control_fields=len(common),all_common_control_fields_identical=True,
            before=dict(describe(b),sha256=hashlib.sha256(bp.read_bytes()).hexdigest(),pre_saturation_clips=int(br[-1]["clipped_samples"])),
            after=dict(describe(a),sha256=hashlib.sha256(ap.read_bytes()).hexdigest(),pre_saturation_clips=int(ar[-1]["clipped_samples"])),
            pcm_difference=dict(describe(d),changed_channel_samples=int(np.count_nonzero(d)),maximum_absolute_pcm16_difference=int(np.max(np.abs(d))*32768),absolute_pcm16_quantiles=dict(zip(["p50","p95","p99","p99_9"],map(float,np.quantile(np.abs(d)*32768,[.5,.95,.99,.999]))))))
        if name=="manual_79_128_kmh_shifts":
            report["manual_windows"]=[]
            for label,start,end in windows:
                lo=round(start*48000);hi=round(end*48000)
                report["manual_windows"].append(dict(label=label,start=start,end=end,before=descriptors(b[lo:hi],48000),after=descriptors(a[lo:hi],48000)))
    report.update(common_control_fields=common,all_shared_controls_identical=True,total_rows=sum(x["rows"]for x in report["scenarios"].values()),
        total_channel_samples=sum(x["after"]["frames"]*2 for x in report["scenarios"].values()),clips_before=sum(x["before"]["pre_saturation_clips"]for x in report["scenarios"].values()),clips_after=sum(x["after"]["pre_saturation_clips"]for x in report["scenarios"].values()))
    args.output.mkdir(parents=True,exist_ok=True);(args.output/"comparison.json").write_text(json.dumps(report,indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    name="manual_79_128_kmh_shifts";b=read(args.before/(name+".wav"));a=read(args.after/(name+".wav"))
    fig,ax=plt.subplots(3,2,figsize=(16,10),sharex=True,gridspec_kw={"height_ratios":[1,3,1]})
    for col,(pcm,title)in enumerate([(b,"Before: integer-history engine-bank decoder"),(a,"After: original SSE float-history engine-bank decoder")]):
        f=features(pcm,0);ax[0,col].plot(f["rms_time"],f["rms_dbfs"]);ax[0,col].set(title=title,ylabel="Mix RMS dBFS",ylim=(-80,0))
        mesh=ax[1,col].pcolormesh(f["centers"],f["freq"],10*np.log10(f["power"]+1e-15),vmin=-90,vmax=-35,shading="auto",cmap="viridis");ax[1,col].set(ylabel="Mix Hz",ylim=(0,5000))
        d=a-b;starts=np.arange(0,len(d)-4800+1,4800);rms=np.array([np.sqrt(np.mean(d[s:s+4800]**2))for s in starts]);ax[2,col].plot((starts+2400)/48000,20*np.log10(np.maximum(rms,1e-12)),color="#ad2727");ax[2,col].set(ylabel="After−before RMS dBFS",ylim=(-120,0),xlabel="Same manual scenario seconds",xlim=(0,8))
    fig.suptitle("Stage1 decoder correction only — identical controls; unchanged sample/gain/PSD scales; no timbre parity claim")
    fig.subplots_adjust(left=.07,right=.90,top=.92,bottom=.08,hspace=.20,wspace=.22);cb=fig.add_axes([.93,.34,.015,.35]);fig.colorbar(mesh,cax=cb,label="PSD dBFS/Hz");fig.savefig(args.output/"manual-decoder-before-after.png",dpi=140);plt.close(fig)
    lines=["# M5 stage1 engine-bank decoder: controlled comparison","",f"All **{len(common)} shared control fields** are identical across all11 cases/{report['total_rows']} rows; only PCM peak/clipping counters are excluded. This includes physical/filtered/mapped RPM, transmission, all wheels/suspension, Ginsu gains/history and every engine-bank/SKID command. Exact common-field list is retained in comparison.json.","","| Scenario | RMS before/after dBFS | Maximum PCM16 difference | Changed channel samples | Clips before/after |","|---|---:|---:|---:|---:|"]
    for name,s in report["scenarios"].items():lines.append(f"| {name} | {s['before']['rms_dbfs']:.5f} / {s['after']['rms_dbfs']:.5f} | {s['pcm_difference']['maximum_absolute_pcm16_difference']} | {s['pcm_difference']['changed_channel_samples']} | {s['before']['pre_saturation_clips']} / {s['after']['pre_saturation_clips']} |")
    lines += ["",f"Total pre-saturation clipped channel samples: **{report['clips_before']} → {report['clips_after']} / {report['total_channel_samples']}**. Invalid commands and rejected grains remain0.","","The correction changes only engine-bank PCM decoding. All source amplitudes are preserved; no normalization, pitch/EQ/gain tuning, asset substitution or physics changes are applied. The matched manual8s plot uses identical spectral scales; its final row shows the measured output difference, not a normalized difference sound. Seven fixed manual windows also retain descriptor comparisons.","","A mathematically verified decoder correction can have a small audible effect. These results establish its isolated PCM effect, not a subjective listening improvement or exact retail timbre. Original MP3 states/gain remain unknown; see the separate complete MP3 reference analysis. The model interface does not support audio input, so no subjective listening claim is made."]
    (args.output/"README.md").write_text("\n".join(lines)+"\n",encoding="utf-8");print(json.dumps(report,indent=2))


if __name__=="__main__":main()
