# HUFF and additional PC texture formats

The implementation is an independent Rust reconstruction. The installed game files were only read. It does not call, modify, or execute the original engine.

## Native evidence

- `speed.exe` SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
- Wrapper `0x6500f0`, Evidence `ev_9e297217249facc4c560e9f255153e3b77b389e5d4371c5b05e18ddc088eb92e`: validates HUFF/version1 and invokes core `0x64dca0`.
- Core `0x64dca0`, Evidence `ev_9eae703b255f5dcb1fed02e4392aef96152e24c371846e20464d4c67f57ac52c`: existing pseudocode `analysis/pseudocode/0x64dca0.c`, full response `analysis/rea/029-huff-core-function.json`.
- Plain TPK loader `0x5078e0`, Evidence `ev_b9721d27869ecdc3a63229866020c8aac39b8a465bbc593b0d59f34a5fb25872`, from `analysis/m1-viewer/pseudocode/0x5078e0.c`: counts 0x33310004 records by dividing by0x7c, 0x33310005 by32, checks equal counts and calls0x506090.
- This investigation reused both existing functions; no extra Ghidra analysis was needed for HUFF.

The HUFF wrapper has little-endian decoded length at +8. Observed packed length at +12 EXCLUDES the16-byte wrapper (unlike JDLZ). The payload is a big-endian bitstream. BMW samples start core type0x30fb, a24-bit decoded length, then8-bit escape symbol.

The core reads canonical Huffman counts for code lengths1..16 until the complete code space is occupied. Both counts and symbol permutation use a variable integer: initial1 plus2bits gives0..3; otherwise k>=1 zeroes followed by1 select n=k+2 payload bits and the value is payload+2^n-4. Symbols are encoded by circularly skipping unused byte values, starting after255. The decoder reconstructs the canonical table directly instead of copying the native eight-bit lookup-table optimization.

An escape symbol is followed by that integer. A positive integer repeats the previous output byte; zero plus a1 bit terminates; zero plus a0 bit emits the following literal byte. Types0x32fb and0x34fb apply one or two cumulative byte sums. Their mechanics are present in native pseudocode and covered synthetically; they have not been validated against original assets. Native optional size flags are implemented, but original BMW samples exercise only0x30fb.

`huff.rs` checks source bounds, output cap, inner/outer lengths, code-space consistency, symbol permutation, escape presence, run bounds, and exact decoded size. It does not emulate native unsafe overreads or claim byte-for-byte runtime implementation equivalence.

## Original BMW texture validation

All three formerly unsupported HUFF records decode to16,540bytes:16,384DXT1 pixels plus156-byte metadata. All have256x128dimensions. Repeated metadata keys match their directory entries.

| Key | Stored name (asset truncation retained) | Decoded SHA256 |
|---|---|---|
| B1A80AF1 | BMWM3GTR_KIT00_BRAKELIG | 72993980a1162da27dc0e5481bad5ca46e7b648f237ff9dab920724c5333ae77 |
| E6A9684F | BMWM3GTR_KIT00_BRAKELIG | 4d4eb029b164852bb859b3be31e369355629586e0c685da8545b9f4114e89ca3 |
| F6944B9E | BMWM3GTR_KIT00_HEADLIGH | b1322126bb0a8d6ddbd4c01f8cfdf32e113b0620546f1c3ae2f6d3ab8be87235 |

Python implementation `tools/huff_probe.py` produces `huff-validation.json`. Rust decodes all10BMW textures and converts their DXT1/DXT3 levels to RGBA. Pillow independently decodes DDS assembled from the HUFF outputs; visual inspection shows coherent brake lights (lit/unlit) and headlights. Metadata plausibility and independent DXT decoding do not substitute for an original executable output comparison; one has not been performed.

## Plain global texture packs

`GLOBAL/GLOBALB.BUN` contains plain TPKs at offsets0x6b80,0x115880,0x256f80, containing98,28,1textures. Chunk0x33310002 holds8-byte index rows;0x33310004 holds124-byte descriptors;0x33310005 holds32-byte format records. Concatenating one descriptor and its corresponding format row reproduces the compressed texture156-byte metadata structure.

Observed data starts at the next128-byte alignment following the0x33320002payload header; bytes before that point are0x11. For example, the first data payload starts0xac08 and meaningful data starts0xac80. Descriptor +0x30 points to pixel data relative to this aligned base; +0x34 is palette offset; +0x38 bounds all stored pixel levels; +0x3c gives palette bytes; +0x40 is first-level length. Dimensions remain u16 at+0x44/+0x46. Format appears at+20of the32-byte format record.

Descriptor and format-record strides are confirmed by native loader0x5078e0. Other fields/alignment are supported by indexed bounds, all127consistent descriptors, successful decoding, and coherent images; native offset/alignment operations remain untraced. Unknown descriptor fields retain no invented semantics. The implementation intentionally renders only the original first level.

Observed formats are DXT1, DXT3, D3DFMT_P8(41;256BGRA palette entries), and A8R8G8B8(21;BGRA bytes). Plain decoding produces127textures and9,898,240RGBAbytes. The five required material keys found here are:

| Key | Texture |
|---|---|
| 1B049702 | WINDOW_MASK |
| 4C95C6F8 | LICENSEPLATE |
| 721AFF7C | CARBONFIBRE |
| BD1F0E0A | CARBOTTOM |
| CC772AFB | DOORLINE |

Shared `CARS/TEXTURES.BIN` has465JDLZ entries and the previously established compressed layout, but none of these five keys or the three remaining queried keys. Full bounded-parser output is in `huff-shared-textures-probe.json`.

## Selected paletted vinyls

BMWM3GTR VINYLS.BIN has276compressed indexed records. The Python probe decoded every record (see `huff-vinyls-probe.json`); this is format exploration, not permission to select an arbitrary appearance. PREVINYL.BIN has three paletted records named PRECOM_TEST, PRECOM_FLAME01 and PRECOM_FLAME02. These do not identify the original default livery.

The decoded P8 record contains pixel levels, optional alignment bytes,1024palette bytes, then156metadata bytes. The metadata offsets address a shared native allocation; palette offset minus pixel offset addresses the palette within an individually decoded record. Rust `plain_tpk::parse_compressed_selected` decodes only caller-specified keys and validates these relationships. It was tested on all three PREVINYL records and VINYLS keys57CB207C(BMWM3GTR_BMW_24), BBE13E87(mask). The BMW_24 image is a blue/red ribbon design; it must not be labeled the default hero livery without additional evidence.

There are three BMW folders: BMWM3, BMWM3GTR, BMWM3GTRE46. Choosing a car variant or mapping a composed runtime SKIN1 texture requires independent evidence beyond a matching folder prefix.

## Tests and reproduction

- Synthetic HUFF tests cover literals, overlapping repeats, end markers, differential modes, variable integer boundaries, truncated input, output caps, early end, excess output and repeats before an initial byte.
- DXT tests cover endpoint interpolation, DXT1 transparency, DXT3 explicit alpha and forced four-color mode, partial edge blocks, malformed size and output cap.
- Plain TPK tests cover relative offsets, BGRA palette conversion, framing truncation, source range and allocation limits.
- `tools/huff_validate.rs` reads original local assets and validates the10BMW textures,127global textures, and5selected P8 records; its output is saved in `huff-rust-validation.txt`.
- DXT implementation follows [Microsoft's Direct3D9 compressed texture documentation](https://learn.microsoft.com/en-us/windows/win32/direct3d9/compressed-texture-formats). It uses bit-replicated RGB565 and floor interpolation. Exact original GPU rounding and shader behavior have not been established.
- Local preview generation: `tools/huff_preview.py` and `tools/huff_vinyl_preview.py`, using bundled Pillow. Images are local derived assets and are not intended for redistribution.
