# M5 automatic transmission and low-speed stability

2026-10-14. BMW race variant, original assets, keyboard and stock tuning comparison baseline. M5 remains in progress. No rendering or streaming optimization was performed in this pass; suspension/tire force formulas, original assets, collision guards and Rosewood boundaries are preserved.

## Active original routines

[Transmission evidence](automatic-transmission-integration.md) records the complete ordinary chain: reset691ed0 -> threshold initialization673400 with672fe0/66bcc0 -> crank6af740 candidate6920c0/691f90 -> next-update dispatch6af670/6af490 -> setter6a0aa0/6920d0 -> native clutch6919c0/691a10 and crank feedback. Asset ratio readers691ac0/691b30/691bd0 provide gear ratios, downshift projection and shift duration. Native coupled-wheel RPM now drives selection, replacing 94%/34% engine-RPM host thresholds. Target-ratio lockout and native clutch transitions replace instantaneous host gear changes. Engine RPM and wheel speeds are not animated or directly overwritten to represent shifts.

Stock BMW thresholds computed by the original scan: up=[0,0,8400,8400,8400,8400,8400,8500]; down=[0,0,0,5183.4146,5544.664,6186.8267,6829.268,6972]. Live ratio count is8 (reverse, neutral, six forward); capacity9 is not nine live gears. Shift scale0.25 is original asset data. Downshift hysteresis and contact gates retain original constants and comparison ordering.

[Player-input evidence](player-pedal-idle-brake.md) traces6a8870 ->69cef0 direction selection/reverse pedal swap ->69cd70 no-pedal idle brake. These recovered kernels are now active through shared Vehicle::prepare_player_input. Original speed-cache production/units remain unresolved; supplied host signed-forward speed is explicitly declared. Original arithmetic is verified, full speed-dependent input equivalence is not.

## Forward creep diagnosis and correction

The HUD rounds signed forward speed to a whole km/h. Direct idle physics on the flat course reached0.263259m/s after20seconds and traveled0.775098m while the HUD still rounded tozero. Shaft torque was exactlyzero. Residual world force, including the original stopaction2 contribution, drove actual movement. Rounding concealed that movement; changing HUD rounding would not fix it.

The missing upstream original idle-brake stage is now active in playable keyboard input. Prepared no-pedal cases remain at zero velocity and displacement for20seconds on flat and both +/-3% grades. Prepared braking then pedal release settles atzero, with0.001505m transient movement while HUDzero. Direct service braking also holds. No arbitrary velocity clamp, grip adjustment, suspension adjustment or visual hiding was added. Direct Vehicle::step scenarios intentionally bypass player processing and retain their separately documented residual motion.

[Low-speed measurements](low-speed-investigation.md) include full before/after integration state, actual linear/angular velocity and displacement, unrounded HUD speed, engine/gear/clutch/shift state, shaft and engine torque, wheel angular speeds/forces/braking, contact normals, loads and body accumulators. Synthetic grade labels specify world-Z sign rather than incorrectly assuming uphill relative to travel.

## Validation

172 workspace tests passed; eight installed-asset tests passed, including the20second prepared idle-brake regression. Strict workspace Clippy passed. Logs: transmission-rest-workspace-tests.log, transmission-rest-original-assets.log, transmission-rest-clippy.log. The existing bounded Rosewood simulation passed obstacle/collision guard and reset checks; GPU driving smoke test produced all seven captures including reset. Full geographic traversal is not claimed.

All20 controlled low-speed cases completed without collision or boundary contamination: direct and prepared neutral input after braking, low-speed braking, first-gear idle, partial throttle, launch, up/downshifts, reverse/forward transitions, and flat/positive/negative grades. Nine existing acceleration/braking/steering/cornering scenarios also completed. transmission-native-current/shift-summary.json compares the preserved host-policy traces with the native implementation. An early launch1->2->1 transition follows recovered coupled-RPM thresholds and lockout; it is explicitly audited in the transmission evidence, not tuned away.

Reproduce:

```powershell
cargo test --workspace --offline
$env:NFS_MW_ROOT='D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test -p nfsmw-drive --offline -- --ignored --nocapture
cargo run -p nfsmw-drive --offline -- --game-root $env:NFS_MW_ROOT --low-speed-scenarios analysis/m5/low-speed-replay
```

## Remaining boundaries

Original IVehicle speed cache/device binding and control cadence, complete owner/controller lifecycle, manual-shift UI and native body collision/sleep/wake remain incomplete. [Body rest audit](low-speed-body-rest-audit.md) recovers699d60 but does not activate it without native pooled5c counter and collision/wake ordering. Native stop69d120, wheel lock68e220 and spin hysteresis68e2e0 are active; [tire/brake audit](low-speed-tire-brake-audit.md) found no verified mismatch in those low-speed kernels.

Partial-throttle backward creep is still unresolved: prepared partial-throttle case ends at-0.209908m/s after10seconds. Reverse speed and full original shift/launch behavior still require matched original-game measurements. NOS, damage and nonordinary owner states are excluded from this ordinary BMW reconstruction. No original handling parity or complete M5 completion is claimed. Use manual-comparison.md for matched keyboard/default-tuning measurements.
