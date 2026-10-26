#[path=r"D:\Repositorios Github\reverse-most-wanted\crates\nfsmw-drive\src\audio_shift.rs"] mod audio_shift;
#[path=r"D:\Repositorios Github\reverse-most-wanted\crates\nfsmw-drive\src\audio_shift_assets.rs"] mod audio_shift_assets;
#[path=r"D:\Repositorios Github\reverse-most-wanted\analysis\m5\vehicle-audio-mp3-native-prepared.rs"] mod audio_native;
use audio_native::*;
#[test] fn original_shift_rpm_load_gain_and_hybrid_delta_take_distinct_paths(){
 let root=std::path::Path::new("D:/NFS MW/Need for Speed Most Wanted 2005");let loaded=audio_shift_assets::load(root).unwrap();
 // InstalledTVRfixedlayoutgoldenfrom priornativekerneltests; exactselectedmixparams.
 let mut words=[0u32;41];for(o,v)in[(0x44,0x4650),(0x48,0x3ee66666),(0x4c,0x1d92),(0x50,0x3a83126f),(0x58,0x3e800000),(0x5c,0x4e20),(0x60,0x81f),(0x64,0x42be051f),(0x68,0x3f800000),(0x70,0x3f000000),(0x74,0x639c),(0x78,0x42c80000),(0x7c,0x3eae147b),(0x80,0x3f4ccccd),(0x84,0x5fb4),(0x88,0x3f4ccccd),(0x8c,0x3d4ccccd),(0x90,0x3f800000),(0x98,0x44bb8000),(0x9c,0x45f34000)]{words[o/4]=v}
 let mut c=EngineController::new(EngineProfile::new(words,0.08).unwrap());let input=EngineInput{normalized_rpm:0.5,throttle_percent:100.,engine_gain_q15:32767,modulation_gain:1.,smooth:true};
 for _ in 0..8{c.step(input);}
 let mut s=audio_shift::ShiftOutput{state:1,active:true,rpm:5000.,throttle_percent:20.,engine_gain_q15:34000,capture_swap:true,..Default::default()};
 let o=c.step_with_shift(input,&s);assert_eq!(o.control_rpm,5500.);assert_eq!(o.audio_engine_rpm,5000.);assert_eq!(o.rpm_delta_average,-125.);assert_eq!(o.filtered_throttle_percent,20.);assert_eq!(o.engine_gain_q15,34000);assert!(o.throttle_history_reset);
 s.capture_swap=false;s.state=2;s.transition=2;s.rpm=4900.;let o=c.step_with_shift(input,&s);assert_eq!(o.rpm_delta_average,0.);assert!(o.delta_history_reset);assert!(!o.gain_smoothing);
 s.transition=0;s.rpm=4800.;let o=c.step_with_shift(input,&s);assert_eq!(o.rpm_delta_average,25.);
 s.state=5;s.rpm=4700.;let o=c.step_with_shift(input,&s);assert_eq!(o.rpm_delta_average,-100.);assert!(o.delta_history_reset);
 let mut cold=EngineController::new(EngineProfile::new(words,0.08).unwrap());
 cold.step(input);let mut higher=input;higher.normalized_rpm=0.6;cold.step(higher);
 // Nativeentryswap selectsEngine+11c=5500 as delta predecessor, not the
 // latestEngine+118=6400. RawownerRPMdifference remains0 onthisshiftframe.
 s.state=1;s.rpm=6000.;s.capture_swap=true;s.transition=1;
 let o=cold.step_with_shift(higher,&s);assert_eq!(o.audio_engine_rpm_delta,500.);assert_eq!(o.rpm_delta_average,1725.);
 let _=loaded;
}
