//! Offline original glass packet/PCM evidence, not a gameplay capture.
use rockport_runtime::{
    audio_environment::{EnvironmentRenderer, GlassAudioProfile},
    audio_environment_event::EnvironmentOwnerControls,
};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(
        std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into()),
    );
    let output = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("output directory required")?;
    fs::create_dir_all(&output)?;
    let mut profile = GlassAudioProfile::load(&root, 0)?;
    let (mut renderer, sender) = EnvironmentRenderer::load(&root, 48000)?;
    let owner = EnvironmentOwnerControls {
        gain_q15: 32767,
        pitch_offset_q12: 0,
        pan_offset: 0,
        raw_control7: 0,
    };
    let mut captures = Vec::new();
    for event in 0..3 {
        renderer.reset();
        let request = profile
            .prepare_glass(
                [0.; 3],
                profile.strength_for_magnitude(1.).unwrap(),
                owner,
                [1.; 2],
            )?
            .ok_or("missing glass request")?;
        if !sender.publish(request) {
            return Err("offline queue rejected request".into());
        }
        renderer.begin_buffer();
        let mut pcm = Vec::with_capacity(48000 * 8 * 8);
        let mut peak = 0f32;
        let mut energy = 0f64;
        for _ in 0..48000 * 8 {
            for sample in renderer.next_stereo() {
                if !sample.is_finite() {
                    return Err("nonfinite original audio".into());
                }
                peak = peak.max(sample.abs());
                energy += f64::from(sample) * f64::from(sample);
                pcm.extend(sample.to_le_bytes());
            }
        }
        if renderer.active_voices() != 0 {
            return Err("original graph did not complete".into());
        }
        // IEEE float WAV retains original summed levels without normalization/clipping.
        let mut wav = Vec::with_capacity(44 + pcm.len());
        wav.extend(b"RIFF");
        wav.extend((36 + pcm.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(3u16.to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(48000u32.to_le_bytes());
        wav.extend((48000u32 * 8).to_le_bytes());
        wav.extend(8u16.to_le_bytes());
        wav.extend(32u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend((pcm.len() as u32).to_le_bytes());
        wav.extend(pcm);
        let file = format!("glass-cycle-{event}.wav");
        fs::write(output.join(&file), wav)?;
        captures.push(serde_json::json!({"file":file,"packets":request.packets[..request.count],"peak":peak,"sum_squared_samples":energy,"remaining_voices":renderer.active_voices()}));
    }
    fs::write(
        output.join("offline-capture.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "kind":"offline fixture; not gameplay or original-game synchronized comparison",
            "source":"SOUND/IG_GLOBAL/Stich_Collision_MB.abk; Effects sfx_glass_shatter A816216E",
            "sample_rate":48000,"channels":2,"format":"IEEE float32, no normalization",
            "host_adapter":{"rng_seed":0,"gain_q15":32767,"pitch_offset_q12":0,"pan_offset":0,"raw_control7":0,"stereo_gain":[1,1],"position":[0,0,0],"input_vector_magnitude":1},
            "descriptor_cycle":[112,113,111],"captures":captures
        }))?,
    )?;
    Ok(())
}
