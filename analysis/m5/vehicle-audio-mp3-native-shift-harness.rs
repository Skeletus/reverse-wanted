#[path=r"D:\Repositorios Github\reverse-most-wanted\crates\nfsmw-drive\src\audio_shift.rs"] mod audio_shift;
#[path=r"D:\Repositorios Github\reverse-most-wanted\crates\nfsmw-drive\src\audio_shift_assets.rs"] mod audio_shift_assets;
use audio_shift::*;
fn source()->audio_shift_assets::LoadedShiftProfile {audio_shift_assets::load(std::path::Path::new("D:/NFS MW/Need for Speed Most Wanted 2005")).unwrap()}
fn input()->ShiftInput {ShiftInput{dt:0.02,time_seconds:0.,gear:3,previous_gear:2,control_rpm:7000.,throttle_percent:100.,engine_rpm:7000.,previous_engine_rpm:7000.,engine_throttle_percent:100.,component_level:0}}
#[test] fn installed_upshift_drop_and_original_oscillator_completion(){
 let s=source();let mut c=ShiftController::new(s.profile,s.envelope_lut).unwrap();let mut i=input();let mut mask=0u32;let mut min=10000f32;let mut final_at=None;
 for n in 0..100 {i.time_seconds=n as f32*0.02;let o=c.step(i).unwrap();mask|=1<<o.state;min=min.min(if o.active{o.rpm}else{i.control_rpm});if o.transition==2{final_at=Some(n)};i.previous_gear=i.gear;i.previous_engine_rpm=i.engine_rpm;i.engine_rpm=if o.active{o.rpm+2.*o.rpm_oscillator}else{i.control_rpm};}
 assert_eq!(mask&7,7);assert!(final_at.unwrap()>=10&&final_at.unwrap()<=12);assert!(min<6600.&&min>6400.);
 // Original4bc0c0 finisheswhen460msRPMmodulation ends, evenif600mscurve remains.
 assert_eq!(c.step(i).unwrap().state,0);
}
#[test] fn installed_downshift_traverses_native_states_without_clutch_inputs(){
 let s=source();let mut c=ShiftController::new(s.profile,s.envelope_lut).unwrap();let mut i=input();i.previous_gear=4;let mut mask=0u32;
 for n in 0..100 {i.time_seconds=n as f32*0.02;let o=c.step(i).unwrap();mask|=1<<o.state;i.previous_gear=i.gear;i.previous_engine_rpm=i.engine_rpm;i.engine_rpm=if o.active{o.rpm}else{i.control_rpm};i.engine_throttle_percent=if o.active{o.throttle_percent}else{i.throttle_percent};assert!((1000.0..10000.0).contains(&i.engine_rpm));}
 assert_eq!(mask&0xf1,0xf1);assert_eq!(c.step(i).unwrap().state,0);
}
#[test] fn installed_lookup_native_golden_positions(){
 let s=source();let mut hash=0xcbf29ce484222325u64;for n in s.envelope_lut{for b in n.to_le_bytes(){hash=(hash^u64::from(b)).wrapping_mul(0x100000001b3)}}assert_eq!(hash,0xbb5a72899f90e20b);
}
