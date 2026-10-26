#[path = "../../crates/nfsmw-drive/src/audio_skid.rs"]
mod audio_skid;
fn main() {
    let bytes=std::fs::read("D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/SKIDS/SKID_BIG_MB.abk").unwrap();
    let mut controller=audio_skid::SkidController::new(&bytes).unwrap();
    let mut packet=[0;22];
    packet[0]=32767;packet[1]=32767;packet[2]=32767;packet[3]=65535;packet[5]=4096;packet[18]=25000;packet[20]=32767;packet[21]=32767;
    for surface in 0..8 {
        controller.reset();packet[4]=surface;packet[11]=0;
        for intensity in [0,1,100,500,1023] {
            for n in [12,13,15,16] {packet[n]=intensity;}
            for n in [14,17] {packet[n]=1023;}
            let mut voices=[audio_skid::SkidVoice::default();7];
            for _ in 0..100 {voices=controller.step(&packet);}
            println!("surface{surface},slip{intensity},{voices:?}");
        }
    }
}
