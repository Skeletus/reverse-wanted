//! Original-bank packet probe; no vehicle state or original code execution.
#[path = "../crates/nfsmw-drive/src/audio_tranny_bank.rs"]
mod bank;
use std::{fs, path::Path};
fn main() {
    let bytes=fs::read(Path::new("D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/ENGINE/CAR_TRANNY.abk")).unwrap();
    println!("speed_q15,shift,tick,player,sample,gain,pitch,playing,generation,controls");
    for speed in [0,100,250,500,750,1000,1458,2000,4000,10000] {
        for shift in [0,1] {
            let mut graph=bank::TrannyBankController::new(&bytes).unwrap();
            graph.reset();
            for tick in 0..150 {
                let voices=graph.step(&[60,speed,32767,0,4096,25000,0,0,shift]);
                for (i,v)in voices.iter().enumerate() {
                    assert!(v.gain.is_finite()&&v.pitch.is_finite());
                    if tick==0||tick==3||tick==149 {
                        println!("{speed},{shift},{tick},{i},{},{},{},{},{},{:?}",v.sample_index,v.gain,v.pitch,v.playing,v.generation,v.controls);
                    }
                }
            }
        }
    }
}
