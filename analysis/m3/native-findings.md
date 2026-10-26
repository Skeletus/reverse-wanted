# M3 native investigation ledger

Target: original `speed.exe`, SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Read-only static analysis, reusing the matching M2 snapshot. No original executable runtime observation is claimed.

## Reused observations

M1 native wheel consumers `0x737ad0` / `0x737b60` establish wheel positions and radius from the ecar layout. Race BMWM3GTRE46 wheelbase is 2.73 (front X 1.60, rear X -1.13), lateral positions +/-0.91 and tire radius 0.33. The frontend wheel-height addition of 0.27 is not a proven suspension travel or stiffness parameter.

## Bounded new asset probe

`python tools/probe_m3_attributes.py` reads only the installed attributes.bin and writes `native-attribute-records.json`. It reuses the native-confirmed VLT lowercase hash and section-aware relocation interpretation. Exact identity/class pairs select BMW records; values are preserved as raw words and float interpretations. Field names or units must not be inferred solely from plausible values.

Race BMW records:

| Class name hash match | Record file offset | Layout file offset |
|---|---|---|
| engine | 0x5a308 | 0x132f0 |
| transmission | 0x65230 | 0x1e7ac |
| chassis | 0x55fc8 | 0x85c4 |
| brakes | 0x68670 | 0x24434 |
| tires | 0x66d70 | 0x22180 |
| pvehicle | 0x6f290 | 0x2eb00 |

Initial candidates (powertrain values confirmed below; mass remains unresolved): engine array values 170,251,340,428,467,452,411,375,350; engine scalars 9500,8500,800; transmission ratios 3.2,0,4.1,2.53,1.67,1.23,1,0.83 and scalar3.4; pvehicle scalar1300. See the completed pass below for the exact confirmed powertrain semantics and remaining mass uncertainty.

## Targeted native seeds

Original PE .text/.rdata have file offset = virtual address - 0x400000 (retained speed-pe.json); raw string and 32-bit pointer matches are seeds only, not decoded xrefs.

- EngineRacer at0x8addf0; raw pointer occurrence0x8886f1.
- SuspensionRacer at0x8abf20; raw occurrences0x6b1d4f,0x8884d1.
- EngineParams at0x8a9458; raw occurrence0x6687fb.
- SuspensionParams at0x8a9444; raw occurrence0x66877b.
- Engine class hash0xf1f5fbc7 inside candidate code0x66c2f0.
- Transmission hash0x07a7a3e5 inside candidate code0x66c8c1.
- Pvehicle hash0x4a97ec8f inside candidate code0x683ed3.

## Remaining questions

Original complete acceleration/braking force laws, gear-change schedule, tire model, steering response, suspension integration, collision response and chase-camera dynamics are unresolved; the completed pass below recovers the base torque curve and gearing. A playable substitute must identify its own tunables and must not claim behavioral equivalence before comparison.

## Completed targeted pass

Eleven functions were analyzed, plus five containing-procedure queries and four string cross-reference queries. Two requested addresses (0x6b6a10 and0x6b1dd0) were not defined as procedures by the provider; no decompilation is claimed for those. No unbounded decompilation or target execution occurred. `function-index.json` links all successful functions, caller/callee relationships and Evidence IDs; `pseudocode/` preserves native pseudocode.

### Native-confirmed base engine curve

| Item | Engine layout offset | Race BMW original value |
|---|---|---|
| Array header | +0 | 0x00090009 |
| Element stride | +4 | 4 |
| Nine base torque samples | +8 through+0x28 | 170,251,340,428,467,452,411,375,350 |
| Curve domain upper RPM | +0x54 | 9500 |
| Runtime RPM clamp upper bound | +0x58 | 8500 |
| Runtime RPM clamp lower bound | +0x5c | 800 |

The matching engine identity/class pair is `4e085fb3,f1f5fbc7`; record file0x5a308, layout file0x132f0. The original bytes are from attributes.bin SHA-256 `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.

`0x672fe0` is the actual base-curve consumer called by EngineRacer's torque getter0x691d40. **Its Ghidra pseudocode drops the x87 arithmetic and gives an incorrect uint return type.** The complete retained REA assembly is therefore authoritative for this reconstruction, additionally exported to `torque-interpolation-assembly.json`:

1.0x672feb..0x673032 clamp input RPM to layout+0x5c through+0x58.
2.0x673043..0x67306d calculate `u=(rpm-lower)/(domain_upper-lower)*(count-1)`.
3.0x67306f..0x673095 convert u to an integer index via0x7c4b80 and preserve fractional u-index. For this clamped nonnegative domain, truncation/floor coincide.
4.0x673097..0x6730e8 select samples[i] and samples[min(i+1,count-1)], returning `(next-current)*fraction+current` through x87.

Evidence `ev_1daa0bb911efb75510eca4cffac116fbae600a99411520b7ad31da19f7b7d3a5` (023-torque-interpolation.json). Peak-sample helper0x66c180 independently traverses the same nine samples across the same RPM domain and clamps its reported RPM to+0x58; Evidence `ev_7ebcd65f0a4fad0b7bbdd2c2b066d519f38b4ca2b051a924a68825ef507b513f`.

`0x691d40` multiplies the base curve by `(1+object+0x98)*1.3558`, then in most states by object+0xfc. The numerical1.3558 factor supports interpreting the source curve as pound-feet and the output as newton-metres. The exact arithmetic is confirmed; names/meanings of the two dynamic modifiers are not fully recovered. Evidence `ev_41b97326bfea4c00f7dfa0f2ee8a99630d500a8bef71312a1301fc584342e60e`. A standalone model may use the unmodified base curve but must not claim the complete original engine response.

### Native-confirmed gearing

Race transmission identity/class `4e085fb3,07a7a3e5`: record file0x65230; layout file0x1e7ac.

- Header+0 is0x00080009; stride+4 is4. The logical count is eight, not nine.
- Float samples+8 through+0x24: `3.2,0,4.1,2.53,1.67,1.23,1,0.83`.
-0x691ac0 reads layout+8+4*gear_index after the native count check. Evidence `ev_f85bb2bafbbe5192825713d4f1cce4b01e32363c2ecfbf798b48e54ac2c98256`.
- Engine update0x6af740 treats index0 with negative direction and index1 as neutral; forward gears begin at2.
- The same update multiplies the selected ratio by transmission layout+0x80 (race value3.4), then by a direction sign and further dynamic modifiers. It converts engine RPM/radians per second using0.10471976 and9.549296. Evidence `ev_bf07c63e030f28db3ee07bcace822f8d3fabbd01212ab42b7972ae57e9e7a17e`.
-0x66c8a0 identifies class0x07a7a3e5, reads its array count and returns count-2 for forward gear count. Evidence `ev_d0647f3385c5791fcd47f7b2a1d1fdd292338e915a5d40ad903bcf72cdb01b24`.

Automatic gear shift timing, clutch state, transmission drag, traction limits and driven-wheel load distribution remain unresolved. A chosen shift schedule is a reconstruction policy.

### Call relationships and runtime structures

Original EngineRacer string0x8addf0 has a native xref from initializer0x8886f0; original instructions store factory0x6b6d30 in its registry node. The factory allocates0x1ac bytes and calls constructor0x6b37b0. The constructor stores primary vtable0x8ab758 and interface vtables at object+0x4c,+0x54,+0x5c,+0x60,+0x68,+0x70,+0x78. Constructor Evidence `ev_75d8a0830334ac11d3b3267acaef4a6db138f670e486674fdeaa6213f9e4e761`. Primary vtable+0x18 is update0x6af740; +0x50 is torque getter0x691d40. Update calls gear reader0x691ac0; torque getter calls curve0x672fe0.

SuspensionRacer string0x8abf20 has a native xref from initializer0x8884d0; raw original instructions register factory0x6b6a10, whose call instruction targets constructor0x6b1bb0. Constructor0x6b1bb0 calls base0x6b1a20 and assigns primary vtable0x8abb48 plus interfaces. Evidence `ev_4009e7569415009dfa96be1a5bcc00cefbadc9875fe94c005a7defb548019bc9`. Its candidate update slot+0x18 points to0x6b1dd0; Ghidra had no procedure there, so its dynamics are unresolved in this pass.

### Explicit implementation boundary

This pass confirms the base torque curve, RPM bounds, ratio lookup and final-drive multiplier. It does not establish vehicle mass semantics (the pvehicle+0x38 value1300 remains a candidate), original braking, steering, suspension, tire force laws, collision geometry/response, airborne behavior or chase-camera dynamics. Rust implementations of those systems must label their model choices and await the user's original-game behavior comparison. Asset wheelbase/radius and confirmed powertrain data can be reused without implying equivalence of the full driving model.

