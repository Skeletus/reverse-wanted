# Full-map material lookup correction

Full-map sector loading exposed `unexpected class pointer placeholder` failures. The cause was **collision material key zero**, not inherited layouts: the byte search for `[0, fb111fef]` matches bytes at original ATTRIBUTES.BIN file offset **0x7c994** inside the surface-class schema. Its word +28 is **0x0d**, not a collection relocation marker. Treating that schema as a material collection made otherwise valid sectors fail to load.

[material-records.json](material-records.json), reproduced by [probe-material-records.py](probe-material-records.py), audits all 18 distinct collision material keys from the 720-section inventory. Sixteen nonzero keys have proper collection records and `effecadd` relocation markers. Nonzero `33199393` has no matching surface collection. Key zero is not a valid collection lookup.

Native evidence resolves the appropriate substitution rather than treating every parse error as a missing material:

- M6.1 [763960](../m6.1/ghidra-assets-model/0x763960.txt) resolves each CARP material key through **6e95e0**.
- New bounded [6e95e0](native-material/0x6e95e0.txt) calls class-bound collection lookup **455960**, then substitutes global **988e14** when lookup returns zero.
- M5 [6e9790](../m5/ghidra-surface-fallback/0x6e9790.txt) initializes 988e14 from the literal `unknown`, independently from the wheel fallback 988e18. The original unknown collection hash is **5a0a54bd**, at file **0x7cb28**, with a valid relocated layout.
- M5 [455fd0](../m5/ghidra-surface-fallback/0x455fd0.txt), assembly **456012..456014**, rejects a zero collection key. Its untyped pseudocode confuses the class/key argument names; assembly distinguishes both stack arguments.
- New bounded [455960](native-material-lookup/0x455960.txt), **45596b..45596d**, rejects zero before hash lookup and returns zero at45599b. This is the exact class-bound helper used by6e95e0. Exports bind the unchanged installed speed.exe digest.

`ground_materials.rs` now maps zero and genuinely absent collections to the original **unknown** surface profile, keeping its identity. The original wheel fallback remains available under **90a4d09a**. The two collections are not conflated. Present records with malformed pointers, ambiguous scans, malformed relocations or invalid scalar layouts still produce errors. Shared powertrain parsing and vehicle dynamics are unchanged.

Reproduce bounded native exports:

```powershell
python tools/run_m5_ghidra.py 0x6e95e0 --output ../m6.1.5/native-material --project m615-native-material
python tools/run_m5_ghidra.py 0x455960 --output ../m6.1.5/native-material-lookup --project m615-native-material-lookup
```

Regression checks all 18 observed keys, verifies that present material identities are retained, corrupts a genuine material pointer and requires failure, and rejects an invalid fallback carrier even for an all-zero request. Run:

```powershell
$env:NFSMW_GAME_ROOT='D:/NFS MW/Need for Speed Most Wanted 2005'
cargo test --offline -p nfsmw-drive ground_materials::tests::original_world_material_keys_and_null_collection -- --ignored --nocapture
```

Results are retained in [material-regression.log](material-regression.log). This is bounded material metadata validation, not full-map driving evidence. Original installation files were read only.
