"""Diagnostic tonal-ridge analysis; never infer original RPM, gear or whine identity.

Existing decoded reference only. Filtered files are listening aids, not recovered
source stems, assets, gain-normalized replacements, or production audio changes.
"""
import argparse,csv,hashlib,json,wave
from pathlib import Path
import numpy as np
from scipy import signal,ndimage
from measure_m5_mp3_reference import loadwav


def transform(pcm,rate):
    n=8192;hop=512;window=np.hanning(n);mono=pcm.mean(axis=1);starts=np.arange(0,len(mono)-n+1,hop)
    p=np.stack([np.abs(np.fft.rfft(mono[s:s+n]*window))**2/(rate*np.sum(window*window))for s in starts],axis=1);p[1:-1]*=2
    f=np.fft.rfftfreq(n,1/rate);t=(starts+n/2)/rate;db=10*np.log10(p+1e-20)
    # Analysis-only local contrast, not a gain/filter curve used by the game.
    prominence=db-ndimage.median_filter(db,size=(41,1),mode="nearest")
    return t,f,db,prominence


def track(t,f,db,prom):
    tracks=[];previous={};allpeaks=[]
    for j in range(len(t)):
        peaks=signal.find_peaks(db[:,j])[0]
        peaks=peaks[(f[peaks]>=400)&(f[peaks]<=7000)&(prom[peaks,j]>=6)&(db[peaks,j]>=-90)]
        allpeaks.append(peaks)
        current={}
        for k in peaks:
            parents=[b for b in previous if abs(b-k)<=4]
            if parents:
                parent=min(parents,key=lambda b:abs(b-k))
                nearest=min(peaks,key=lambda b:abs(b-parent))
            else:parent=None;nearest=None
            # Link mutual nearest neighbours only; crossings/dropouts break tracks.
            if parent is not None and nearest==k:
                index=previous[parent]
            else:index=len(tracks);tracks.append([])
            tracks[index].append((j,int(k)));current[int(k)]=index
        previous=current
    summaries=[];points=[]
    for index,trace in enumerate(tracks):
        if len(trace)<2 or t[trace[-1][0]]-t[trace[0][0]]<.3:continue
        values=[f[k]for j,k in trace];companions={}
        for multiple in [2,3]:
            eligible=0;present=0
            for j,k in trace:
                target=f[k]*multiple
                if target>7000:continue
                eligible+=1
                present+=int(any(abs(f[b]-target)<=2*(f[1]-f[0])for b in allpeaks[j]))
            companions[str(multiple)]=present/eligible if eligible else None
        summaries.append(dict(track=index,start=float(t[trace[0][0]]),end=float(t[trace[-1][0]]),duration=float(t[trace[-1][0]]-t[trace[0][0]]),min_hz=float(min(values)),max_hz=float(max(values)),median_hz=float(np.median(values)),median_prominence_db=float(np.median([prom[k,j]for j,k in trace])),companion_fraction=companions))
        for j,k in trace:points.append([index,float(t[j]),float(f[k]),float(db[k,j]),float(prom[k,j])])
    return sorted(summaries,key=lambda s:s["duration"],reverse=True),points


def savewav(path,pcm,rate):
    with wave.open(str(path),"wb")as w:w.setnchannels(pcm.shape[1]);w.setsampwidth(2);w.setframerate(rate);w.writeframes(np.rint(np.clip(pcm,-1,32767/32768)*32768).astype("<i2").tobytes())


def main():
    ap=argparse.ArgumentParser(__doc__);ap.add_argument("reference",type=Path);ap.add_argument("baseline",type=Path);ap.add_argument("output",type=Path);a=ap.parse_args()
    digest=hashlib.sha256(a.reference.read_bytes()).hexdigest()
    if digest!="dcd2037a2281cc72c37e06ff3d00e283c408ba021da006c27ec985aaa6a9c07d":raise ValueError("Unexpected full reference PCM")
    pcm,rate=loadwav(a.reference);a.output.mkdir(parents=True,exist_ok=True)
    t,f,db,prom=transform(pcm,rate);summaries,points=track(t,f,db,prom)
    with(a.output/"ridge-points.csv").open("w",newline="")as out:w=csv.writer(out);w.writerow(["track","seconds","frequency_hz","psd_dbfs_per_hz","local_prominence_db"]);w.writerows(points)
    filtered=[]
    for low,high in [(400,1200),(1200,3000),(3000,7000)]:
        sos=signal.butter(4,[low,high],btype="bandpass",fs=rate,output="sos");result=signal.sosfiltfilt(sos,pcm,axis=0)
        path=a.output/f"DIAGNOSTIC-only-{low}-{high}Hz-full.wav";savewav(path,result,rate)
        filtered.append(dict(file=path.name,low_hz=low,high_hz=high,peak=float(np.abs(result).max()),note="Analysis-only zero-phase Butterworth4 bandpass, no gain normalization; includes every source in band; not an isolated whine or runtime asset"))
    cases={}
    for name in ["manual_79_128_kmh_shifts","first_gear_high_rpm"]:
        r,rr=loadwav(a.baseline/(name+".wav"));rt,rf,rd,rp=transform(r,rr);rs,_=track(rt,rf,rd,rp)
        cases[name]=dict(path=str((a.baseline/(name+".wav")).resolve()),tracks=rs)
    report=dict(reference=str(a.reference.resolve()),reference_pcm_sha256=digest,seconds=len(pcm)/rate,sample_rate=rate,
        analysis=dict(fft_frames=8192,hop_frames=512,frequency_bin_hz=rate/8192,window_seconds=8192/rate,prominence_neighbour_bins=41,minimum_prominence_db=6,minimum_psd_dbfs_per_hz=-90,maximum_adjacent_link_bins=4,minimum_track_duration_seconds=.3,warning="All thresholds are disclosed diagnostic-analysis choices, not original audio thresholds. Mutual-nearest links break at dropouts/crossings; spectral peaks can be harmonics or mixtures."),
        tracks=summaries,filtered_listening_aids=filtered,baseline=cases,listening="Interface does not support audio input; no subjective listening verdict.")
    bytime={};bytrack={}
    for point in points:
        bytime.setdefault(point[1],[]).append(point[2]);bytrack.setdefault(point[0],[]).append(point)
    for summary in summaries:
        trace=bytrack[summary["track"]];summary["persistent_lower_companion_fraction"]={}
        for divisor in [2,3,4]:
            valid=[p for p in trace if p[2]/divisor>=400]
            summary["persistent_lower_companion_fraction"][str(divisor)]=sum(any(abs(v-p[2]/divisor)<=2*(f[1]-f[0])for v in bytime[p[1]])for p in valid)/len(valid) if valid else None
    report["lower_companion_limit"]="Uses retained persistent tracks only; matching f/2,f/3,f/4 candidates does not establish harmonic identity or common source."
    (a.output/"analysis.json").write_text(json.dumps(report,indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    fig,ax=plt.subplots(3,1,figsize=(18,12),sharex=True)
    mesh=ax[0].pcolormesh(t,f,db,vmin=-100,vmax=-40,shading="auto");ax[0].set(ylabel="Mix frequency Hz",ylim=(400,7000))
    ax[1].pcolormesh(t,f,prom,vmin=0,vmax=25,shading="auto",cmap="magma");ax[1].set(ylabel="Local spectral contrast Hz",ylim=(400,3500))
    selected={s["track"]for s in summaries[:50]}
    for index in selected:
        x=[p for p in points if p[0]==index];ax[2].plot([p[1]for p in x],[p[2]for p in x],linewidth=.8)
    ax[2].set(ylabel="50 longest tonal tracks Hz",xlabel="Decoded reference seconds; no RPM/gear labels",ylim=(400,3500))
    fig.suptitle("Supplied MP3 tonal evidence — persistent ridges can be engine harmonics; identity remains unresolved")
    fig.tight_layout();fig.savefig(a.output/"reference-tonal-ridges.png",dpi=140);plt.close(fig)
    fig,ax=plt.subplots(1,2,figsize=(16,5))
    for col,(name,case)in enumerate(cases.items()):
        r,rr=loadwav(Path(case["path"]));rt,rf,rd,rp=transform(r,rr)
        ax[col].pcolormesh(rt,rf,rd,vmin=-100,vmax=-40,shading="auto");ax[col].set(title=name,xlabel="Rust fixture seconds",ylabel="Mix Hz",ylim=(400,3500))
    fig.suptitle("Current stage3 baseline — same PSD scale; source gain/input/RPM not matched to MP3");fig.tight_layout();fig.savefig(a.output/"baseline-tonal-bands.png",dpi=140);plt.close(fig)
    print(json.dumps(dict(seconds=report["seconds"],persistent_tracks=len(summaries),longest=summaries[:12]),indent=2))


if __name__=="__main__":main()
