#[path = "../../crates/nfsmw-drive/src/audio_assets.rs"] mod audio_assets;
fn main() {
 let profile=audio_assets::load_bmw_profile(std::path::Path::new("D:/NFS MW/Need for Speed Most Wanted 2005")).unwrap(); println!("BMW DEFAULT PROFILE {} {:08x} {} {} {} words{} samples{} accel{} decel{}",profile.name,profile.node,profile.acceleration_file,profile.deceleration_file,profile.bank_file,profile.layout_words.len(),profile.bank.len(),profile.acceleration.pcm.len(),profile.deceleration.pcm.len()); let _named=audio_assets::load_engine_profile(std::path::Path::new("D:/NFS MW/Need for Speed Most Wanted 2005"),0x45f8a988).unwrap(); let root=std::path::Path::new("D:/NFS MW/Need for Speed Most Wanted 2005/SOUND");
 for file in ["ENGINE/GIN_BMW_M3_LagSeca_V2.gin", "ENGINE/GIN_BMW_M3_LagSeca_V2_DCL.gin", "ENGINE/GIN_TVR_Cerbera.gin", "ENGINE/GIN_TVR_Cerbera_DCL.gin"] { match audio_assets::load_gin(&root.join(file)) { Ok(s)=>println!("{file}: {}Hz {} samples {}..{} RPM tables {}/{}",s.sample_rate,s.pcm.len(),s.min_rpm,s.max_rpm,s.rpm_sample_positions.len(),s.cycle_sample_positions.len()),Err(e)=>println!("ERROR {file}: {e}") } }
 for file in ["SKIDS/SKID_BIG_MB.abk", "SKIDS/SKID_SML_MB.abk", "SKIDS/SKIDS_DRIFT_BIG_MB.abk", "SKIDS/SKIDS_DRIFT_MED_MB.abk", "ENGINE/CAR_53_ENG_MB_EE.abk", "ENGINE/CAR_66_ENG_MB_EE.abk"] { match audio_assets::load_abk(&root.join(file)) { Ok(samples)=>{println!("{file}: {} entries",samples.len()); for s in samples {println!("  {} {}Hz {}samples loop {:?}",s.index,s.sample_rate,s.pcm.len(),s.loop_region);}},Err(e)=>println!("ERROR {file}: {e}") } }
}



