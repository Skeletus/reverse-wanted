# M6.3 prop contact audio

The runtime now selects impacts from each original smackable collection and the contacted material. Rockport and Prop Testing Grounds call this observer after their shared solver. Detached parts retain their own collection and mass. Audio reads the contact and cannot alter the BMW or prop response.

| Installed asset coverage | Count |
| --- | ---: |
| Smackable collections with a BMW contact profile | 181 |
| Additional BMW release profiles | 12 |
| World material arrays resolved by collection and packet kind | 362 |
| Distinct world material rows after inheritance | 158 |
| BMW contact and release choices across intensity bands | 1,449 |
| Additional choices across distinct world material rows | 1,092 |

These totals count audio resources, including unplaced collections. One BMW contact profile (7038527a) and six world rows have zero intensity bands. The original selector returns silently in that case. The largest installed category-zero descriptor has 13 layers. The bounded host queue now retains all 13 with their original sample choices, delays, gains and pitch controls.

## Native evidence

The installed Windows speed.exe has SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. A fresh Ghidra 12.1.4 headless run exported 4c3e80, 69b8a0, 6a83b0, 699b50, 697ce0, 6e9660 and 6e9700. Existing exports on the same hash provide the solver and observer context.

- BMW contact uses the normal impulse divided by recipient mass, or the other body's mass for a still-fixed recipient. Material row 18915735 supplies the strength bounds. On detach, 698db7–698e73 sets the per-side flag that also dispatches WORLD_DETACHED. Observer 6a83b0 first tries row d177bdaa with the relative speed, then falls through when the special effect does not fire. For mediummetalpost the same sound node uses 0–8 on release and 1–15 on ordinary BMW contact. [Observer](barrel-audio/native-contact/exports/0x6a83b0.txt) · [Producer](../../m6.2/native/contact/0x698650.txt)
- The RBSmackable primary vtable entry at 8a9914 points to 699410. Its wall callback 699b50 queues kind 2 and the terrain probe code 697ce0 queues kind 3. Both carry pre-contact relative velocity and an impulse/mass scalar. Observer 69baf0 selects e3167336 and d9c6cdfd respectively. Rockport preserves original wall/strip identity in its collision triangles. [Wall solver](../../m6.2/frontal-impact-stability/native-wall/0x699410.txt) · [Terrain solver](../../m6/road-transition-contact-fix/native/0x697ce0.txt) · [Observer](barrel-audio/native-contact/exports/0x69baf0.txt)
- 6a7820 initializes the default material, then follows the surface collection hierarchy and takes the first matching row. 6e9700 calls 452920, which reads the linked collection at +0x10. The asset reader takes each surface's parent key from the installed VLT header. 6a7bd0 requires squared relative speed above 1 and positive normalized strength. [Material lookup](barrel-audio/native/exports/0x6a7820.txt) · [Surface traversal](contact-audio/0x6e9700.txt) · [Normalization](barrel-audio/native/exports/0x6a7bd0.txt)
- 4c3e80 reads up to four consecutive intensity arrays. It selects the nearest band by `trunc(clamp(strength, 0, 1) * (band_count - 1) + 0.5)` and advances the common selection counter before indexing the original InGameB registry. [Selector](../destruction-effects/audio/exports/0x4c3e80.txt) · [Bank mapping](BARREL-AUDIO.md)

## Validation and remaining differences

With `NFS_MW_ROOT` set to the installation directory, run `cargo test -p rockport-runtime --lib audio_environment:: -- --include-ignored`. The installed offline test passed all 2,541 registry choices. It drives category-zero requests through the original Stitch collision bank, checks finite audible PCM and waits for each set of voices to retire. It checks the silent source, release-first dispatch, different wall/terrain thresholds, and all original descriptor choices. The transport test checks that the thirteenth layer, stereo controls and world coordinates survive a queue round trip.

Material selection is source-backed. Contact timing and impulse magnitude inherit the host solver's differences. Native observer suppression, prop-to-prop packets, slide/scrape loops, positional attenuation, voice priority and RNG interleaving with unrelated game consumers remain unresolved. No matched original-game waveform was recorded.
