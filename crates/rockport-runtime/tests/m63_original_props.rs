//! Installed original placements through the full BMW runtime; no parity claim.
#[path = "../examples/support/m63_fixture.rs"]
mod fixture;
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput};
use nfsmw_vehicle::FIXED_DT;

#[test]
#[ignore = "requires NFS_MW_ROOT installed assets; loads two original sectors"]
fn original_world_impacts_and_restoration() -> fixture::Result<()> {
    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    for sector in [171, 744] {
        for kmh in [20., 60., 120., 180.] {
            let mut f = fixture::load(&root, sector)?;
            assert!(!f.scene.meshes.is_empty());
            let id = f.source.identity.registration_offset as u64;
            let source = f
                .drive
                .props
                .bodies
                .iter()
                .find(|p| p.id == id)
                .unwrap()
                .body
                .clone();
            assert!(!source.awake);
            f.drive
                .vehicle
                .diagnostic_initial_motion(f.toward * (kmh / 3.6), Vec3::ZERO)?;
            let mut impacted = false;
            let mut displacement = 0_f32;
            for _ in 0..240 {
                f.drive.step(DrivingInput::default(), FIXED_DT);
                impacted |= f
                    .drive
                    .props
                    .last_report
                    .impacts
                    .iter()
                    .any(|hit| hit.id == id && hit.impulse > 0.);
                let body = &f
                    .drive
                    .props
                    .bodies
                    .iter()
                    .find(|p| p.id == id)
                    .unwrap()
                    .body;
                assert!(Vec3::from(body.position).is_finite());
                assert!(Vec3::from(body.velocity).is_finite());
                assert!(Vec3::from(body.angular_velocity).is_finite());
                assert!(f.drive.vehicle.state.position.is_finite());
                displacement =
                    displacement.max(Vec3::from(body.position).distance(source.position.into()));
            }
            assert!(
                impacted && displacement > 0.01,
                "sector {sector}, {kmh} km/h: hit={impacted}, moved={displacement}"
            );
            f.drive.props.reset();
            let reset = &f
                .drive
                .props
                .bodies
                .iter()
                .find(|p| p.id == id)
                .unwrap()
                .body;
            assert_eq!(reset.position, source.position);
            assert_eq!(reset.velocity, [0.; 3]);
            assert!(!reset.awake);
        }
    }
    Ok(())
}
