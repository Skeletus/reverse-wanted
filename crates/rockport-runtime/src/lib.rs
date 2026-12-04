//! Shared Most Wanted runtime and retained diagnostic scenarios.
mod audio;
mod audio_assets;
mod audio_bank_mix;
mod audio_engine_bank;
pub mod audio_environment;
pub mod audio_environment_bank;
pub mod audio_environment_event;
mod audio_ginsu;
mod audio_mix;
mod audio_native;
mod audio_output;
pub mod destruction;
pub mod prop_effect_dispatch;
pub use audio_output::MasterGain;
mod audio_scenarios;
mod audio_shift;
mod audio_shift_assets;
mod audio_skid;
mod audio_state;
mod audio_tranny_bank;
mod audio_tranny_native;
mod audio_voice;
mod camera_framing;
mod camera_profile;
mod camera_scenarios;
mod cli;
pub mod collision_inspection;
pub mod drive;
mod ground_contract_scenarios;
mod ground_materials;
mod ground_scenarios;
mod ground_world;
mod high_speed;
mod hud_assets;
mod low_speed;
mod manual_shifts;
mod native_body_profile;
mod native_chase;
mod native_handling;
mod powertrain;
pub mod project;
pub mod project_colliders;
pub mod project_props;
mod rockport_validation;
mod roll_captures;
mod roll_scenarios;
mod route_check;
pub mod session;
mod streaming;
pub fn run_cli() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|s| s == "--project") {
        project::run_cli(&args)
    } else {
        cli::run()
    }
}
pub mod environment_particles;
pub mod fragment_effects;
mod particle_render;
pub mod props;
pub mod testing_grounds;
pub mod traffic_grounds;
