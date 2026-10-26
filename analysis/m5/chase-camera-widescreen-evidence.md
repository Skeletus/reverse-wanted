# M5 recorded WidescreenFix projection evidence

The user confirmed the provided recording used the installed WidescreenFix copy and **close chase throughout**. This establishes a material difference between the recorded comparison target and an unmodified `speed.exe` projection. It does not change the original chase-camera algorithm or justify fitting camera offsets to pixels.

## Artifact identity and boundary

* Installed artifact: `D:/NFS MW/Need for Speed Most Wanted 2005/scripts/NFSMostWanted.WidescreenFix.asi`, 358400 bytes, SHA-256 `7d0c4df27985f958683e3e639b76355483a0d248489be69c09b220351ebaecac`.
* Installed INI SHA-256: `a305e3435c6cbee8cfc5219beb5c3d3dc547aaa242240c1beb053fa70fe58b1f`.
* Relevant settings: `FixFOV=1`, `Scaling=1` (INI labels Xbox 360), `FixHUD=1`, `RearviewMirrorFix=1`, `ResX=0`, `ResY=0`.
* PE32 x86 DLL, preferred image base `0x10000000`, entry `0x10019fb2`; imports include `VirtualProtect`, matching the decoded operand-patching helper. Embedded PDB path names `widescreenfixespack/data/NFSMostWanted.WidescreenFix/scripts/NFSMostWanted.WidescreenFix.pdb`. The path is build metadata, not proof of an external source revision.
* Matching executable: installed `speed.exe`, SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

Analysis is read-only static evidence from these local binaries and the INI. No game/mod file was edited, and no live module-load or installed-hook execution was observed. ASI addresses below use its preferred base; ASLR may relocate them at runtime. `chase-camera-widescreen-evidence.json` retains section mappings, hashes, INI text, strings, exact constants, masked-pattern matches against the executable and patch-site interpretation.

## Bounded call chain

The initializer `0x1000e2a0` reads `FixFOV` at `0x1000e411` and stores a boolean. `0x1001075d` skips to `0x10010c00` when false. The admitted FOV branch spans `0x1001076a..0x10010bfb`; the remainder of this DLL was not decompiled as a program-wide investigation. The large initializer's Ghidra decompilation hit its bounded 90-second timeout; its full seeded disassembly was still retained in `chase-camera-widescreen-init/0x1000e2a0.txt`. Independent GNU objdump disassembly is retained in `chase-camera-widescreen-init-raw.txt`.

Focused helper decompilation **succeeded** in `chase-camera-widescreen-hooks/`: `0x10015fc0` (projection callback), `0x1000bd70` (hook installer), `0x1000bf80` (protected dword write), plus two additional installers. These static exports preserve the ASI hash, explicit entry seed and decoded instruction references. The wrapper `0x1000c810` saves flags/registers, passes their register-pack address to `0x10015fc0`, and restores them. Its direct call is at `0x1000c818`.

| ASI initializer site | Original executable target | Verified effect |
|---|---|---|
| `0x10010800..0x10010818` | `0x6cf4ea..0x6cf4f6` | NOP original aspect acquisition, install wrapper `0x1000c810 -> 0x10015fc0`; callback restores EAX from `[EDI+0x60]` and leaves a replacement aspect scalar on x87 ST0 |
| `0x10010820..0x10010830` | `0x6cf4f0` | Write dword `0x9001f983`, i.e. `CMP ECX,1; NOP`; the following original store/JE remain |
| `0x10010882..0x10010892` | Operand pointer at `0x6cf568` | Original X `FDIVR 1.0` now reads ASI global `0x100562d0` |
| `0x100108e4..0x100108f4` | Operand pointer at `0x6cf57a` | Original Y half-angle multiplier `0.5` now reads ASI global `0x100562d4` |
| `0x10010946..0x10010956` | Operand pointer at `0x6cf5de` | Original Y `FDIVR 1.0` now reads ASI global `0x100562d8` |

The masked signatures are stored as literal strings in the ASI. For example `DB 40 18 DA 70 14` has one match at `0x6cf4f0`, and `D8 3D ? ? ? ? D9 5C 24 20 DB 44 24 30 D8 4C 24 2C` matches `0x6cf566`. The `D8 0D ... E8 ... 8B F8 57 E8` signature has two matches; initializer occurrence 1 is `0x6cf578`, not the X multiplier at `0x6cf53a`. Operand address writes add 2 to each instruction address.

## Primary-view Scaling=1 algorithm

`0x10015fc0` checks the saved original ECX (view kind). For kinds **1 or 4**, it assigns:

* X numerator `0x100562d0 = 0x100562c8`.
* Y half-angle factor `0x100562d4 = 0x1005505c = 0.6000000238418579` (`0x3f19999a`).
* Y numerator `0x100562d8 = 0x10055058 = 1.25` (`0x3fa00000`).

For primary kind 1 it returns `0.75` (`0x3f400000`) on ST0. The retained `JE` at **`0x6cf4fa` still branches to `0x6cf50b`, multiplying that returned scalar by original `1.15`** (`0x3f933333`), then stores the result as f32. Missing this retained branch gives a different projection; an early provisional summary was corrected before implementation.

Initialization at `0x1000e72b..0x1000e733` stores width/height as f32 aspect. `0x10012336..0x10012357` initializes the X numerator as the reciprocal of `aspect / (4/3)`, using scalar SSE f32 divisions. `Scaling=1` then divides it by **1.0511562824249268** (`0x3f868c4a`, address `0x10040a08`) at `0x10010797`.

For primary View 1 with this installed configuration, the projection is therefore:

```text
relative_aspect = f32(aspect / f32(4/3))
x_numerator = f32(f32(1 / relative_aspect) / f32(1.0511562824249268))
ratio = f32(f32(0.75) * f32(1.149999976158142))
half_x = trunc(fov_turn_units * 0.5)
half_y = trunc(fov_turn_units * ratio * f32(0.6000000238418579))
x_scale = x_numerator / tan_native(half_x)
y_scale = 1.25 / tan_native(half_y)
```

The executable's sine/cosine polynomial, integer angle truncation and f32 sine storage remain in use. The separate Rust recording projection retains those operations and the original depth adapter; f64 approximates x87 extended intermediates, so bit-exact original execution is not claimed. No world-space camera distance, height, suspension, transmission or vehicle forces are altered by this recovered projection branch.

At 16:9 and input FOV `0x4000`, source-derived half angles are `(8192,8478)`, X numerator bits are `0x3f36a7f0` (0.7135000228881836), and scale magnitudes are approximately `(0.7135,1.1832634)`. The resulting effective diagnostic vertical angle is approximately 80.404 degrees. This angle is computed from the final Y projection scale; twice the Y half-angle alone is insufficient because of the numerator 1.25. These are static arithmetic checks, not measured original-game telemetry.

## Integration and remaining boundary

Optional `recording_matrix` and `recording_vertical_fov_degrees` functions are in `crates/nfsmw-render/src/chase_projection.rs`. They preserve the unmodified projection functions and expose a separately named comparison mode. Source-derived tests cover the retained 1.15 branch, both half-angle paths, checked X numerator bits and final scale magnitudes. The parent integration controls CLI/default selection and GPU/regression validation.

The source recording now has confirmed close-chase/WidescreenFix context, but its exact original input timings, original runtime camera state and world/pose synchronization remain unavailable. Matched framing improvements can validate this recovered modifier; they do not establish complete camera parity. This bounded audit does not claim all other ASI options or all view kinds have been reconstructed.
