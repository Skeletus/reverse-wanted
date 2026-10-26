"""Compare original/Rust manual-launch mix descriptors on separate time axes.

No time warping, gain normalization, RPM inference, or parity scoring. Original
audio is the retained source-bound26..36s clip; Rust is the final actual-physics
manual scenario. Both PCM files use the same spectral analysis settings.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import wave

import numpy as np


def read(path):
    with wave.open(str(path), "rb") as wav:
        if (wav.getnchannels(), wav.getframerate(), wav.getsampwidth()) != (2, 48000, 2):
            raise ValueError("Comparison requires decoded stereo48kHz PCM16")
        pcm=np.frombuffer(wav.readframes(wav.getnframes()),dtype="<i2").reshape(-1,2).astype(np.float64)/32768
    return pcm


def features(pcm, offset):
    mono=pcm.mean(axis=1)
    n=4096; hop=1024; window=np.hanning(n)
    starts=np.arange(0,len(mono)-n+1,hop)
    power=np.stack([np.abs(np.fft.rfft(mono[i:i+n]*window))**2/(48000*np.sum(window**2)) for i in starts],axis=1)
    # One-sided PSD doubles interior bins; both recordings use identical analysis.
    power[1:-1]*=2
    freq=np.fft.rfftfreq(n,1/48000)
    centers=offset+(starts+n/2)/48000
    blocks=[pcm[i:i+4800] for i in range(0,len(pcm)-4799,4800)]
    rms=np.array([np.sqrt(np.mean(x*x)) for x in blocks])
    return dict(freq=freq,centers=centers,power=power,rms_time=offset+(np.arange(len(rms))+.5)*.1,rms_dbfs=20*np.log10(np.maximum(rms,1e-12)))


def describe(pcm):
    rms=float(np.sqrt(np.mean(pcm*pcm)))
    return dict(frames=len(pcm),seconds=len(pcm)/48000,rms_fs=rms,rms_dbfs=float(20*np.log10(max(rms,1e-12))),peak_fs=float(np.max(np.abs(pcm))),full_scale_pcm_samples=int(np.count_nonzero(np.abs(pcm)>=32767/32768)))


def window(pcm,start,end):
    x=pcm[round(start*48000):round(end*48000)]
    mono=x.mean(axis=1)
    f=np.fft.rfftfreq(len(mono),1/48000)
    power=np.abs(np.fft.rfft(mono*np.hanning(len(mono))))**2
    return dict(start=start,end=end,mix_rms_dbfs=describe(x)["rms_dbfs"],mix_centroid_hz=float(np.sum(f*power)/power.sum()),note="Whole-mix descriptor; not an engine RPM or pitch estimate")


def main():
    parser=argparse.ArgumentParser(__doc__)
    parser.add_argument("original_clip",type=Path)
    parser.add_argument("rust_wav",type=Path)
    parser.add_argument("output",type=Path)
    args=parser.parse_args()
    original_digest=hashlib.sha256(args.original_clip.read_bytes()).hexdigest()
    if original_digest!="1312ac2922f63fc16fe1b2e362f911ffaae650178437ac2d0fa495bfe388c21f":
        raise ValueError("Original clip differs from retained source-bound26..36s excerpt")
    original=read(args.original_clip);rust=read(args.rust_wav)
    rows=list(csv.DictReader(args.rust_wav.with_suffix(".csv").open(newline="")))
    if len(rust)!=len(rows)*400:raise ValueError("Rust sample/telemetry clocks differ")
    changes=[]
    for i in range(1,len(rows)):
        if rows[i]["gear"]!=rows[i-1]["gear"]:
            changes.append(dict(seconds=float(rows[i]["time_s"]),before=int(rows[i-1]["gear"]),after=int(rows[i]["gear"]),crank_rpm=float(rows[i]["crank_rpm"]),filtered_rpm=float(rows[i]["filtered_rpm"]),mapped_rpm=float(rows[i]["mapped_rpm"])))
    for event in changes:
        following=[row for row in rows if event["seconds"]<=float(row["time_s"])<event["seconds"]+.75]
        low=min(following,key=lambda row:float(row["mapped_rpm"]))
        event["minimum_mapped_rpm_in_following_750ms"]=dict(seconds=float(low["time_s"]),mapped_rpm=float(low["mapped_rpm"]),crank_rpm=float(low["crank_rpm"]),filtered_rpm=float(low["filtered_rpm"]))
    originals=[dict(before=1,after=2,last_before=32.3,first_after=32.4),dict(before=2,after=3,last_before=33.9,first_after=34.0)]
    stats=dict(original=dict(path=str(args.original_clip.resolve()),sha256=original_digest,recording_start=26,recording_end=36,**describe(original)),rust=dict(path=str(args.rust_wav.resolve()),sha256=hashlib.sha256(args.rust_wav.read_bytes()).hexdigest(),**describe(rust),pre_saturation_clipped_channel_samples=int(rows[-1]["clipped_samples"]),gear_transitions=changes),original_visual_shift_bounds=originals,analysis=dict(sample_rate=48000,fft_frames=4096,hop_frames=1024,window="Hann",power="One-sided PSD; unchanged amplitude",frequency_plot_max_hz=5000,plot_db_min=-90,plot_db_max=-35),limits=["Different roads, driving inputs, launch timing and source mixer/capture gains.","Original source is a complete recorded mix; Rust includes implemented engine/tire output.","Original shifts are manualQ/E; no original RPM/input/physics telemetry.","Original visual shift bounds indicate displayed gear, not key latency/clutch release or exact audible shift timing.","No audio time warping or amplitude normalization; no exact pitch/parity inference."])
    before_after=[]
    for event in originals:
        center=(event["last_before"]+event["first_after"])/2
        before=window(original,center-.35-26,center-.05-26)
        after=window(original,center+.15-26,center+.45-26)
        before_after.append(dict(source="original",event=event,before=dict(before,recording_start=before["start"]+26,recording_end=before["end"]+26),after=dict(after,recording_start=after["start"]+26,recording_end=after["end"]+26)))
    for event in changes:
        if event["after"]>event["before"]:
            center=event["seconds"]
            before_after.append(dict(source="rust",event=event,before=window(rust,center-.35,center-.05),after=window(rust,center+.15,center+.45)))
    stats["shift_mix_windows"]=before_after
    args.output.mkdir(parents=True,exist_ok=True)
    (args.output/"comparison.json").write_text(json.dumps(stats,indent=2)+"\n")

    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    fig,axes=plt.subplots(4,2,figsize=(17,12),gridspec_kw={"height_ratios":[1,3,1,1]},sharex="col")
    for column,(pcm,offset,title) in enumerate([(original,26,"Original recording 26–36 s — manual Q/E"),(rust,0,"Rust actual-physics manual scenario 0–8 s")]):
        f=features(pcm,offset)
        axes[0,column].plot(f["rms_time"],f["rms_dbfs"],color="#276fbf")
        axes[0,column].set_ylim(-80,0);axes[0,column].set_ylabel("Stereo mix RMS dBFS");axes[0,column].set_title(title)
        mesh=axes[1,column].pcolormesh(f["centers"],f["freq"],10*np.log10(f["power"]+1e-15),vmin=-90,vmax=-35,shading="auto",cmap="viridis")
        axes[1,column].set_ylim(0,5000);axes[1,column].set_ylabel("Mix frequency Hz")
        centroid=(f["freq"][:,None]*f["power"]).sum(axis=0)/np.maximum(f["power"].sum(axis=0),1e-30)
        rms_interp=np.interp(f["centers"],f["rms_time"],f["rms_dbfs"])
        centroid[rms_interp<-50]=np.nan
        axes[2,column].plot(f["centers"],centroid,color="#ca6702")
        axes[2,column].set_ylim(0,3000);axes[2,column].set_ylabel("Mix centroid Hz\n(not RPM)")
        axes[3,column].set_ylabel("Displayed/selected gear")
        axes[3,column].set_ylim(.5,3.5);axes[3,column].set_yticks([1,2,3])
        axes[3,column].set_xlabel("Original recording seconds" if column==0 else "Rust scenario seconds")
        axes[3,column].set_xlim(offset,offset+len(pcm)/48000)
    axes[3,0].plot([27,32.3],[1,1],color="black")
    axes[3,0].plot([32.4,33.9],[2,2],color="black")
    axes[3,0].plot([34,36],[3,3],color="black")
    for event in originals:
        for ax in axes[:,0]:ax.axvspan(event["last_before"],event["first_after"],color="#d62828",alpha=.2)
    times=np.array([float(row["time_s"]) for row in rows])
    axes[3,1].step(times,[int(row["gear"]) for row in rows],where="post",color="black")
    for event in changes:
        for ax in axes[:,1]:ax.axvline(event["seconds"],color="#d62828",alpha=.6,linewidth=.8)
    for column in range(2):
        for ax in axes[:,column]:ax.grid(alpha=.12)
    fig.suptitle("Unmatched manual-launch audio reference — same spectral/gain scales; separate clocks; no parity score",fontsize=14)
    fig.subplots_adjust(left=.07,right=.91,bottom=.07,top=.93,hspace=.15,wspace=.19)
    color=fig.add_axes([.93,.34,.015,.4]);fig.colorbar(mesh,cax=color,label="PSD dBFS/Hz (identical scale)")
    fig.savefig(args.output/"manual-launch-comparison.png",dpi=140)
    plt.close(fig)
    print(json.dumps(stats,indent=2))


if __name__=="__main__":main()
