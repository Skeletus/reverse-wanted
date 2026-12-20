# Rockport private installer

For local QA only. No redistribution clearance. Use PowerShell 7 in a fresh process at the repository root. Requires Inno Setup 6.7.3 (user install or ISCC on PATH), Visual Studio x64 VC redistributable files, and the existing player build prerequisites.

    pwsh -NoProfile -File installer/build.ps1 -Player target/garage-player -Version 0.1.0

The historical private fixture is pinned by manifest SHA-256. All content is verified before compilation. Keep the player folder immutable during compilation. For a new version omit -Player to run tools/build-player.ps1, including the locked production build, cooking, file audit and navigation tests. Review asset and decoder permissions for each release. Keep AppId unchanged for in-place upgrades. Test upgrades on a disposable account. The installer replaces matching files but does not automatically remove obsolete paths. Add explicit [InstallDelete] entries for retired files when needed.

Output under target/private-VERSION includes Setup.exe and size.json. Byte counts exclude filesystem overhead, uninstall metadata, shortcuts and user data. The x64 CRT is deployed beside the executable. Decoder libraries ship under bin. The wizard uses an original typographic treatment and skyline.

## Acceptance

Copy only Setup.exe and the QA script to a fresh Windows 10/11 x64 VM. Run in a fresh PowerShell process on a disposable account.

    powershell -NoProfile -File test.ps1 -Setup .\Setup.exe

On the build host add -NavigationTest target/m13/verified/rockport_game.exe to exercise the separate test harness against installed content. Never ship the harness.

On each clean VM also run interactive setup, check the space warning with a small volume, select a custom directory and both shortcuts, launch, create a career, drive, change settings, quit and reload. Install a higher version and verify progress. Uninstall choosing to keep data, reinstall and verify the career again. Uninstall choosing deletion and check LocalAppData\Rockport\profiles and shortcuts are gone. Record OS build, GPU, package hash and outcomes. Silent removal keeps profiles.
