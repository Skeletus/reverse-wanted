"""Inspect user-identified ~8s target without attributing it to RPM/gear or a bank."""
import argparse,hashlib,json
from pathlib import Path
import numpy as np
from scipy import signal
from measure_m5_whine_reference import transform,savewav
from measure_m5_mp3_reference import loadwav,descriptors


def main():
    p=argparse.ArgumentParser(__doc__);p.add_argument("reference",type=Path);p.add_argument("output",type=Path);a=p.parse_args()
    digest=hashlib.sha256(a.reference.read_bytes()).hexdigest()
    if digest!="dcd2037a2281cc72c37e06ff3d00e283c408ba021da006c27ec985aaa6a9c07d":raise ValueError("Reference changed")
    pcm,rate=loadwav(a.reference);a.output.mkdir(parents=True,exist_ok=True);lo=6*rate;hi=10*rate;x=pcm[lo:hi]
    savewav(a.output/"reference-original-06-10s.wav",x,rate)
    bands=[]
    for low,high in [(300,700),(700,1200),(1200,2400),(2400,4000)]:
        sos=signal.butter(4,[low,high],btype="bandpass",fs=rate,output="sos");filtered=signal.sosfiltfilt(sos,pcm,axis=0)[lo:hi]
        name=f"DIAGNOSTIC-only-{low}-{high}Hz-06-10s.wav";savewav(a.output/name,filtered,rate);bands.append(dict(file=name,low_hz=low,high_hz=high,peak=float(abs(filtered).max())))
    t,f,db,prom=transform(x,rate)
    report=dict(user_target_seconds=8,reference_sha256=digest,focus=[6,10],original_focus=descriptors(x,rate),target_7_9=descriptors(pcm[7*rate:9*rate],rate),bands=bands,limits=["User-supplied target timing only; no RPM/gear/throttle labels.","Filters are diagnostic listening aids, applied full-file then cropped, no gain normalization; include every source inside each band.","Harmonic ridge relationships do not establish CAR_TRANNY, engine, exhaust or whine bank identity.","Interface does not support subjective audio listening."])
    (a.output/"target-8s.json").write_text(json.dumps(report,indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    fig,ax=plt.subplots(3,1,figsize=(15,10),sharex=True)
    ax[0].pcolormesh(t+6,f,db,vmin=-100,vmax=-40,shading="auto");ax[0].set(ylabel="Whole mix Hz",ylim=(300,4000))
    ax[1].pcolormesh(t+6,f,prom,vmin=0,vmax=25,shading="auto",cmap="magma");ax[1].set(ylabel="Local tonal contrast Hz",ylim=(600,1600))
    avg=np.mean(10**(db/10),axis=1)
    for frequency in [444,888,1776,2664]:ax[0].axhline(frequency,color="white",linewidth=.5,alpha=.3)
    # Guide lines show the candidate arithmetic relationship, not identified sources.
    for frequency in [444,888,1776,2664]:ax[2].plot(t+6,db[np.argmin(abs(f-frequency))],label=f"Nearest PSD bin to{frequency}Hz")
    ax[2].set(ylabel="Raw PSD dBFS/Hz",xlabel="Decoded MP3 seconds",xlim=(6,10));ax[2].legend(ncol=2)
    for axis in ax:axis.axvspan(7,9,color="cyan",alpha=.06);axis.axvline(8,color="white" if axis is not ax[2]else"black",linewidth=.8)
    fig.suptitle("User target ~8s: tonal structure only; guide frequencies are not original RPM/gear or source labels")
    fig.tight_layout();fig.savefig(a.output/"target-8s-tonal-focus.png",dpi=150);plt.close(fig)
    print(json.dumps(report,indent=2))


if __name__=="__main__":main()
