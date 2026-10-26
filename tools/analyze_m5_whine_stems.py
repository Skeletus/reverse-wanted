"""Read-only analysis of unchanged host stems and decoded transmission samples."""
import argparse,json
from pathlib import Path
import numpy as np
from scipy.io import wavfile
from measure_m5_mp3_reference import psd,descriptors,loadwav


def main():
    p=argparse.ArgumentParser(__doc__);p.add_argument("stems",type=Path);p.add_argument("reference",type=Path);p.add_argument("sources",type=Path);p.add_argument("output",type=Path);a=p.parse_args()
    a.output.mkdir(exist_ok=True,parents=True);report=dict(stems={},transmission_samples={},limits=["ReferenceMP3 and Rust fixtures have different clocks and unknown matched state/load/gain.","Source spectra at native unity playback do not establish actual native pitch/gain or identify reference ridges.","No normalization, source substitution, synthetic whine or runtime change."])
    loaded={}
    for case in ["manual_79_128_kmh_shifts","first_gear_high_rpm"]:
        report["stems"][case]={}
        for name in ["gin_acceleration","gin_deceleration","car66","tires"]:
            path=a.stems/(case+"-stems")/(name+".wav");rate,x=wavfile.read(path)
            if x.dtype!=np.float32:raise ValueError("Expected original float32 diagnostic stems")
            pcm=x[:,None]if x.ndim==1 else x
            report["stems"][case][name]=descriptors(pcm,rate);loaded[(case,name)]=(pcm,rate)
    for index in [1,2]:
        path=a.sources/f"car-tranny-{index}-36000.f32";x=np.fromfile(path,dtype="<f4")[:,None]
        report["transmission_samples"][str(index)]=descriptors(x,36000)
    (a.output/"stem-spectrum-analysis.json").write_text(json.dumps(report,indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    ref,sr=loadwav(a.reference);ref=ref[6*sr:10*sr]
    panels=[("MP3 target6–10s: all sources",ref,sr,6)]+[(name,*loaded[("manual_79_128_kmh_shifts",name)],0)for name in ["gin_acceleration","gin_deceleration","car66","tires"]]
    fig,ax=plt.subplots(5,1,figsize=(16,14))
    for axis,(title,pcm,rate,offset)in zip(ax,panels):
        t,f,power=psd(pcm,rate);axis.pcolormesh(t+offset,f,10*np.log10(power+1e-20),vmin=-100,vmax=-40,shading="auto");axis.set(title=title,ylabel="Mix/stem Hz",xlabel="Separate source seconds",ylim=(400,3500))
    fig.suptitle("Current engine and tire stems: identical PSD scale; source amplitudes untouched; clocks/input states unmatched")
    fig.tight_layout();fig.savefig(a.output/"existing-stems-vs-target.png",dpi=130);plt.close(fig)
    fig,ax=plt.subplots(figsize=(15,6))
    for label,pcm,rate in [("Reference target7–9s",loadwav(a.reference)[0][7*sr:9*sr],sr)]+[(f"CAR_TRANNY sample{i} native unity",np.fromfile(a.sources/f"car-tranny-{i}-36000.f32",dtype="<f4")[:,None],36000)for i in [1,2]]:
        _,f,power=psd(pcm,rate);ax.plot(f,10*np.log10(power.mean(axis=1)+1e-20),label=label)
    ax.set(xlim=(400,4000),ylim=(-110,-15),xlabel="Frequency Hz at actual reference/native-unity playback",ylabel="Mean PSD dBFS/Hz");ax.legend();ax.grid(alpha=.2)
    fig.suptitle("Candidate transmission source spectra — native activation/pitch/gain required; no identity from peaks alone")
    fig.tight_layout();fig.savefig(a.output/"candidate-tranny-native-spectra.png",dpi=140);plt.close(fig)
    print(json.dumps(report,indent=2))


if __name__=="__main__":main()
