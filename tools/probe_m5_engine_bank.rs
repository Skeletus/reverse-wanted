#[path = "../crates/nfsmw-drive/src/audio_engine_bank.rs"]
mod bank;
fn main() {
    let bytes = std::fs::read(
        "D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/ENGINE/CAR_66_ENG_MB_EE.abk",
    )
    .unwrap();
    let mut p = [0; 26];
    p[0] = 66;
    p[1] = 5000;
    p[3] = 1024;
    p[5] = -8000;
    p[13] = 0;
    p[14] = 32767;
    p[15] = 32768;
    p[21] = 25000;
    for (field, value) in [
        (99, 0),
        (0, 0),
        (1, 1000),
        (3, 0),
        (5, -32767),
        (12, 1),
        (12, 2),
        (13, -32767),
        (14, 0),
        (17, 1024),
        (21, 0),
        (25, 32767),
    ] {
        let mut c = bank::EngineBankController::new(&bytes).unwrap();
        c.reset();
        let mut q = p;
        if field < 26 {
            q[field] = value;
        }
        let mut voices = c.step_with_interval_ms(&q, 20.0);
        for _ in 0..199 {
            voices = c.step(&q);
        }
        println!("{field}:{value} {voices:?}");
    }
}
