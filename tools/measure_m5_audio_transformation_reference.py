"""Bounded original-video HUD evidence and RPM/gear-band audio comparisons.

HUD annotations are manual, broad intervals, not original physics telemetry.
Rust matching uses physical crank RPM and gear, never mix pitch or vehicle speed.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path

import numpy as np

from compare_m5_audio_manual import describe, features, read


ROOT = Path(__file__).resolve().parents[1]
ORIGINAL_SHA = "04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a"
WINDOWS = [
    dict(name="spawn_zero_candidate", start=27.0, end=27.5, gear=None, rpm_band=[500,1500], clip="spawn-launch-026-036.wav", clip_start=26,
         status="Spawn/zero-speed candidate only: not a confirmed settled idle; gear glyph not used for matching."),
    dict(name="first_gear_upper_region", start=32.0, end=32.3, gear=1, rpm_band=[8000,9000], phase="pre_upshift", clip="spawn-launch-026-036.wav", clip_start=26,
         status="Upper HUD needle, first gear, before bounded manual1→2. Limiter activity not proved."),
    dict(name="second_gear_upper_region", start=33.6, end=33.9, gear=2, rpm_band=[8000,9000], phase="pre_upshift", clip="spawn-launch-026-036.wav", clip_start=26,
         status="Upper HUD needle, second gear, before bounded manual2→3."),
    dict(name="third_gear_acceleration", start=34.5, end=35.0, gear=3, rpm_band=[7000,8500], clip="spawn-launch-026-036.wav", clip_start=26,
         status="Third gear following second upshift. Broad needle band includes animation/reading uncertainty."),
    dict(name="corner_deceleration", start=38.0, end=40.0, gear=None, rpm_band=None, clip="early-turn-brake-036-044.wav", clip_start=36,
         status="Visible deceleration and4→3 within(38,39]; road/steering/brake/impact/load mixed. Throttle release not established."),
    dict(name="high_speed_sixth", start=128.0, end=135.0, gear=6, rpm_band=[7500,8500], clip="high-speed-123-136.wav", clip_start=123,
         status="Gear6 needle around7.5–8.5k; no matching Rust gear6 capture. Grade/NOS/throttle/environment not established."),
    dict(name="displayed_zero_high_rpm", start=277.0, end=278.0, gear=None, rpm_band=[2500,3500], clip="late-stop-restart-274-283.wav", clip_start=274,
         status="HUD0 with elevated RPM: cannot be used as an idle reference. Rounded speed and exact input unknown."),
]
MATCHED = {"first_gear_upper_region", "second_gear_upper_region", "third_gear_acceleration"}


def segment_features(pcm):
    f = features(pcm,0)
    psd = np.mean(f["power"],axis=1)
    freq = f["freq"]
    interior = (psd[1:-1]>psd[:-2]) & (psd[1:-1]>=psd[2:])
    indices = np.where(interior)[0]+1
    indices = indices[(freq[indices]>=40) & (freq[indices]<=5000)]
    indices = sorted(indices,key=lambda k:psd[k],reverse=True)[:8]
    bands = {f"{lo}-{hi}":float(np.sum(psd[(freq>=lo)&(freq<hi)])*(freq[1]-freq[0])) for lo,hi in [(20,250),(250,1000),(1000,4000),(4000,10000)]}
    return dict(**describe(pcm), spectral_peaks_hz=[float(freq[k]) for k in indices], band_power_fs2=bands,
                warning="Whole-mix local PSD maxima. No fundamental, engine harmonic order, whine identity or RPM inferred.")


def match(rows, gear, rpm_band, duration, phase):
    # CSV booleans are normally0/1: accept either spelling explicitly.
    cutoff=len(rows)
    if phase=="pre_upshift":
        cutoff=next((i for i in range(1,len(rows)) if int(rows[i-1]["gear"])==gear and int(rows[i]["gear"])==gear+1),0)
    eligible = [i<cutoff and int(r["gear"])==gear and rpm_band[0]<=float(r["crank_rpm"])<=rpm_band[1] and r["paused"].lower() in {"false","0"} and int(r["clutch_state"])==0 and float(r["shift_remaining"])<=0 for i,r in enumerate(rows)]
    required=round(duration*120)
    candidates=range(len(rows)-required+1)
    if phase=="pre_upshift":candidates=reversed(candidates)
    for start in candidates:
        if all(eligible[start:start+required]):
            chosen=rows[start:start+required]
            return dict(start_frame=start*400,end_frame=(start+required)*400,start=float(chosen[0]["time_s"])-1/120,end=float(chosen[-1]["time_s"]),
                        gear=gear,crank_rpm_range=[min(float(r["crank_rpm"])for r in chosen),max(float(r["crank_rpm"])for r in chosen)],
                        filtered_rpm_range=[min(float(r["filtered_rpm"])for r in chosen),max(float(r["filtered_rpm"])for r in chosen)],
                        mapped_rpm_range=[min(float(r["mapped_rpm"])for r in chosen),max(float(r["mapped_rpm"])for r in chosen)],
                        throttle_range=[min(float(r["throttle"])for r in chosen),max(float(r["throttle"])for r in chosen)],
                        speed_kmh_range=[min(float(r["speed_kmh"])for r in chosen),max(float(r["speed_kmh"])for r in chosen)],
                        clutch_states=sorted({r["clutch_state"]for r in chosen}),
                        selection="Contiguous equal-duration window in visible gear and broad physical-RPM band; unpaused, engaged clutch, shift complete. Last eligible before first next-gear upshift for pre-upshift references; first otherwise. No pitch/loudness/speed optimization.")
    return None


def hud_contacts(output):
    from PIL import Image,ImageDraw
    times=[27,27.5,28,29,30,31,31.9,32.3,32.4,32.5,32.8,33,33.9,34,34.1,35,37,38,39,40,41,42,43,123,125,128,129,130,133,134,135,136,275,276,277,278,279,280]
    for offset in range(0,len(times),16):
        chunk=times[offset:offset+16]
        out=Image.new("RGB",(1000,275*((len(chunk)+3)//4)),(240,240,240))
        draw=ImageDraw.Draw(out)
        for i,t in enumerate(chunk):
            frame=ROOT/"analysis/m5/chase-camera-video/frames"/f"frame-{t:010.3f}.jpg"
            image=Image.open(frame)
            if image.size!=(1280,720): raise ValueError("Unexpected original frame dimensions")
            x=i%4*250;y=i//4*275
            out.paste(image.crop((1030,450,1280,700)),(x,y+25))
            draw.text((x+5,y+5),f"{t:.3f}s",fill="black")
        out.save(output/f"hud-contact-{offset//16}.png")


def main():
    p=argparse.ArgumentParser(__doc__)
    p.add_argument("rust_folder",type=Path)
    p.add_argument("output",type=Path)
    args=p.parse_args()
    source=ROOT/"video-gameplay/gameplay-video.mp4"
    if hashlib.sha256(source.read_bytes()).hexdigest()!=ORIGINAL_SHA:raise ValueError("Original recording changed")
    reference=ROOT/"analysis/m5/vehicle-audio-video"
    provenance=json.loads((reference/"evidence.json").read_text())
    if provenance["metadata"]["source_sha256"]!=ORIGINAL_SHA:raise ValueError("Reference decoder provenance differs")
    hashes={x["file"]:x["sha256"]for x in provenance["clips"]}
    originals={}
    for name in {w["clip"]for w in WINDOWS}:
        path=reference/name
        if hashlib.sha256(path.read_bytes()).hexdigest()!=hashes[name]:raise ValueError(f"Reference clip changed: {name}")
        originals[name]=read(path)
    rust_path=args.rust_folder/"manual_79_128_kmh_shifts.wav"
    rust=read(rust_path)
    with rust_path.with_suffix(".csv").open(newline="")as f:rows=list(csv.DictReader(f))
    if len(rust)!=len(rows)*400:raise ValueError("Rust clock does not match120Hz telemetry/48kPCM")
    args.output.mkdir(parents=True,exist_ok=True)
    hud_contacts(args.output)
    report=dict(original_sha256=ORIGINAL_SHA,rust_wav=str(rust_path.resolve()),rust_sha256=hashlib.sha256(rust_path.read_bytes()).hexdigest(),
                rpm_annotation="Manual visual HUD bands, at least±500RPM uncertainty; animation, sample cadence, glow and HUD filtering add uncertainty. Not original physical engine telemetry.",
                original_inputs="Manual Q/E throughout, keyboard, stock tuning, close chase. Exact keys/throttle/load/NOS timestamps unknown.",
                limitations=["Matching broad RPM/gear bands is not matching engine load, acceleration, clutch state, audio latency, road, mixer gain or environment.",
                             "No exact RPM/pitch conversion can be recovered from mix peaks: unknown engine harmonic order, layered sample harmonics and potential whine overlap.",
                             "The gear-ratio community hypothesis is not verified by this video. RPM/speed cannot separate clutch slip, wheel slip, effective rolling radius or transient coupling.",
                             "Missing whine versus RPM-map error is not identifiable from whole-mix spectrum alone. Native enable/parameter chain and isolated layer captures are required."],windows=[])
    plot=[]
    for w in WINDOWS:
        orig=originals[w["clip"]][round((w["start"]-w["clip_start"])*48000):round((w["end"]-w["clip_start"])*48000)]
        item=dict(w,original_mix=segment_features(orig))
        if w["name"]in MATCHED:
            selected=match(rows,w["gear"],w["rpm_band"],w["end"]-w["start"],w.get("phase","acceleration"))
            item["rust_window"]=selected
            if selected:
                pcm=rust[selected["start_frame"]:selected["end_frame"]]
                item["rust_mix"]=segment_features(pcm)
                plot.append((w,orig,selected,pcm))
        report["windows"].append(item)
    (args.output/"reference.json").write_text(json.dumps(report,indent=2)+"\n")

    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    fig,axes=plt.subplots(len(plot),2,figsize=(15,3.5*len(plot)),squeeze=False)
    for row,(w,orig,sel,pcm)in enumerate(plot):
        for col,(audio,offset,title)in enumerate([(orig,w["start"],f"Original {w['start']}–{w['end']}s, gear{w['gear']}, HUD{w['rpm_band']}"),(pcm,sel["start"],f"Rust {sel['start']:.3f}–{sel['end']:.3f}s, gear{w['gear']}, crank{sel['crank_rpm_range'][0]:.0f}–{sel['crank_rpm_range'][1]:.0f}")]):
            f=features(audio,offset)
            mesh=axes[row,col].pcolormesh(f["centers"],f["freq"],10*np.log10(f["power"]+1e-15),vmin=-90,vmax=-35,shading="auto",cmap="viridis")
            axes[row,col].set(title=title,ylabel="Whole mix Hz",xlabel="Separate source seconds",ylim=(0,5000))
    fig.suptitle("Broad RPM/gear-band reference — unknown original load/gain; identical PSD scale; peaks are not RPM",fontsize=13)
    fig.subplots_adjust(left=.07,right=.90,top=.92,bottom=.07,hspace=.45,wspace=.20)
    cb=fig.add_axes([.93,.20,.015,.55]);fig.colorbar(mesh,cax=cb,label="PSD dBFS/Hz")
    fig.savefig(args.output/"rpm-gear-bands.png",dpi=140);plt.close(fig)
    print(json.dumps(report,indent=2))


if __name__=="__main__":main()
