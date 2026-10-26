"""Check additive transmission audio preserves every existing stem/control."""
import argparse,hashlib,json
from pathlib import Path
import numpy as np
from scipy.io import wavfile
from compare_m5_engine_bank_captures import rows
from compare_m5_audio_manual import read,describe
from measure_m5_mp3_reference import loadwav,psd,descriptors
from measure_m5_whine_reference import savewav


def stem(path):
    sr,x=wavfile.read(path)
    if x.dtype!=np.float32:raise ValueError("Expected float32 diagnostic stem")
    return (x[:,None]if x.ndim==1 else x),sr


def main():
    p=argparse.ArgumentParser(__doc__);p.add_argument("before",type=Path);p.add_argument("after",type=Path);p.add_argument("reference",type=Path);p.add_argument("output",type=Path);p.add_argument("--mp4-firstgear-ref",type=Path);a=p.parse_args()
    names={r["scenario"]for r in rows(a.before/"summary.csv")}
    if len(names)!=11 or names!={r["scenario"]for r in rows(a.after/"summary.csv")}:raise ValueError("Requires complete11 scenarios")
    report=dict(before=str(a.before.resolve()),after=str(a.after.resolve()),scenarios={})
    for name in sorted(names):
        br=rows(a.before/(name+".csv"));ar=rows(a.after/(name+".csv"));common=sorted((set(br[0])&set(ar[0]))-{"pcm_peak","clipped_samples"})
        if len(br)!=len(ar):raise AssertionError("Telemetry clock changed")
        changed={k:sum(b[k]!=c[k]for b,c in zip(br,ar))for k in common};changed={k:v for k,v in changed.items()if v}
        if changed:raise AssertionError(f"Existing controls changed:{name}:{changed}")
        hashes={}
        for kind in ["gin_acceleration","gin_deceleration","car66","tires"]:
            before=a.before/(name+"-stems")/(kind+".wav");after=a.after/(name+"-stems")/(kind+".wav")
            bh=hashlib.sha256(before.read_bytes()).hexdigest();ah=hashlib.sha256(after.read_bytes()).hexdigest()
            if bh!=ah:raise AssertionError(f"Existing stem changed:{name}:{kind}")
            hashes[kind]=bh
        b=read(a.before/(name+".wav"));c=read(a.after/(name+".wav"))
        if b.shape!=c.shape:raise AssertionError("PCM clock changed")
        x,sr=stem(a.after/(name+"-stems")/"car_tranny.wav")
        report["scenarios"][name]=dict(rows=len(br),existing_control_fields=len(common),all_existing_controls_identical=True,existing_stem_hashes_identical=hashes,before=describe(b),after=describe(c),clips_before=int(br[-1]["clipped_samples"]),clips_after=int(ar[-1]["clipped_samples"]),transmission=descriptors(x,sr))
    a.output.mkdir(parents=True,exist_ok=True)
    report["clips_before"]=sum(s["clips_before"]for s in report["scenarios"].values());report["clips_after"]=sum(s["clips_after"]for s in report["scenarios"].values())
    report["limits"]=["Original reference6–10s and Rust0–8s are different clocks/inputs/RPM/load/gain; no time warp or amplitude normalization.","A transmission-stem tonal ridge establishes that the new native component contributes sound, not that it is the exact perceived reference source.","All4 old host stems are byte-identical; saturated final PCM difference is not the isolated new stem.","No subjective listening possible through this model interface."]
    (a.output/"validation.json").write_text(json.dumps(report,indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    name="manual_79_128_kmh_shifts";ref,sr=loadwav(a.reference);ref=ref[6*sr:10*sr];new,nr=stem(a.after/(name+"-stems")/"car_tranny.wav");old,orr=stem(a.after/(name+"-stems")/"car66.wav")
    savewav(a.output/"LISTEN-only-native-transmission-manual8s-PCM16.wav",new,nr)
    if a.mp4_firstgear_ref:
        expected="1312ac2922f63fc16fe1b2e362f911ffaae650178437ac2d0fa495bfe388c21f"
        if hashlib.sha256(a.mp4_firstgear_ref.read_bytes()).hexdigest()!=expected:raise ValueError("Unexpected MP4 clip")
        original,rate=loadwav(a.mp4_firstgear_ref);original=original[6*rate:round(6.3*rate)]
        native,rate2=stem(a.after/"first_gear_high_rpm-stems/car_tranny.wav");native=native[2*rate2:round(2.3*rate2)]
        first=dict(original_seconds=[32,32.3],original=descriptors(original,rate),new_stem_seconds=[2,2.3],new_stem=descriptors(native,rate2),note="Separately timed first-gear upper-RPM windows; no pitch fit or gain normalization. Original exact RPM/load unknown.")
        telemetry=[r for r in rows(a.after/"first_gear_high_rpm.csv")if 2<=float(r["time_s"])<2.3]
        first["rust_crank_range"]=[min(float(r["crank_rpm"])for r in telemetry),max(float(r["crank_rpm"])for r in telemetry)]
        first["rust_gear"]=sorted({r["gear"]for r in telemetry})
        (a.output/"first-gear-tonal-consistency.json").write_text(json.dumps(first,indent=2)+"\n")
    b=read(a.before/(name+".wav"));c=read(a.after/(name+".wav"))
    fig,ax=plt.subplots(5,1,figsize=(16,13))
    for axis,(title,x,rate,offset)in zip(ax,[("Original MP3 target6–10s: all sources",ref,sr,6),("Recovered CAR_TRANNY stem only: actual original commands",new,nr,0),("Preserved CAR66 engine stem: byte-identical",old,orr,0),("Before: current engine/tires",b,48000,0),("After: additive original transmission component",c,48000,0)]):
        t,f,power=psd(x,rate);axis.pcolormesh(t+offset,f,10*np.log10(power+1e-20),vmin=-100,vmax=-40,shading="auto");axis.set(title=title,ylabel="Source/mix Hz",xlabel="Separate source seconds",ylim=(400,3500))
    fig.suptitle("Forward transmission component — unchanged engine/tires; identical PSD scale; original inputs/gain unmatched")
    fig.tight_layout();fig.savefig(a.output/"additive-transmission-vs-target.png",dpi=130);plt.close(fig)
    print(json.dumps(report,indent=2))


if __name__=="__main__":main()
