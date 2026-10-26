# Native engine findings for this speed.exe

Target SHA-256: `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
REA 6.2.0 / Ghidra 12.1.4 completed default static analysis. The overview reports
26,067 procedures and 5,613 analyzed string objects. Procedures include recovered
functions, library code, and thunks; this is not a count of original gameplay
functions. The separate PE ASCII scan has a different search boundary and also
includes incidental printable bytes.

Every address below is a preferred-image virtual address. Descriptive labels are
analyst interpretations. `FUN_*`, local names, signatures, and pseudocode come
from Ghidra; inferred calling conventions and types can be incomplete. No game
execution, runtime tracing, or behavioral-equivalence claim is involved.

## Loading flow

```mermaid
flowchart TD
    Global["0x664780: global startup"] --> Resource["0x65fd30: allocate/enqueue resource"]
    Front["0x664b80: frontend startup"] --> Resource
    Global --> Vpak["0x664430: load named VPAK entry"]
    Vpak --> Bin["A payload → logical .bin"]
    Vpak --> Vlt["B payload → logical .vlt"]
    Ready["0x658f40: process loaded resource"] --> Check["0x650310: codec header/version"]
    Check --> Codec["0x650350: compression dispatch"]
    Codec --> Jdlz["0x64db40: JDLZ decoder"]
    Codec --> Huff["0x6500f0 → 0x64dca0: HUFF"]
    Ready --> Post["0x658dd0: resource postprocessing"]
    Post --> Walk["0x6589a0: walk 8-byte chunk headers"]
    Post --> Layout["0x64a9c0: recursive chunk layout"]
```

Edges show direct calls present in the decompiled functions. The asynchronous
transition from enqueue to a ready resource has not been fully traced, so no edge
is invented between those two stages.

### Frontend and global resources

`0x664b80` requests `FRONTEND\FRONTA.BUN`, then requests
`FRONTEND\FRONTB.LZC` with argument flags `9`. It installs the state label
`GameFlowLoadingFrontEndPart1`, keeps the compressed path at object offset
`0x24`, and replaces the logical path at `0x1c` with `FRONTEND\FRONTB.BUN`.
The lack of a physical `FrontB.bun` in this installation is therefore compatible
with the loading code; the logical name does not require a second disk file.

`0x664780` reads `GLOBAL\ATTRIBUTES.BIN`, invokes the VPAK entry loader,
requests `GLOBAL\GLOBALB.LZC`, and changes that resource's logical name to
`GLOBAL\GLOBALB.BUN`. It also loads shared car-part resources and chooses
`THINSCREEN_GLOBAL.BUN` or `WIDESCREEN_GLOBAL.BUN` through an unresolved
predicate. It later reads `FE_ATTRIB.BIN` and requests the `frontend` entry.
The precise meaning of every flag and global variable remains unresolved.

`0x65fd30` obtains a pool object, calls `0x65fca0`, and links it into a global
list. The constructor stores the file-name handles and option fields. This
supports the resource-object/queue interpretation; it does not by itself prove
which thread reads the file.

### Compression and resource framing

`0x650310` accepts magic `RAWW`, `HUFF`, and `COMP` with version byte 1;
`JDLZ` requires version byte 2. Other magic/version combinations return false.
This is recognition logic, not a complete input validator.

`0x650350` maps the magic to these handlers:

| Magic | Handler address | Coverage |
|---|---|---|
| JDLZ | `0x64db40` | Decompiled and compared to the working Python decoder |
| HUFF | `0x6500f0`, then `0x64dca0` | Wrapper and core pseudocode saved; no replacement decoder verified |
| RAWW | `0x650160` | Dispatch target identified; body not investigated |
| COMP | `0x6501f0` | Dispatch target identified; body not investigated |

The JDLZ routine reads the decoded size at `+8` and compressed length at `+12`,
then uses two flag streams. Its back-reference cases agree with the Python tool:

```text
near: length = ((a & 0xf0) << 4) + b + 3; distance = (a & 0x0f) + 1
far:  length = (a & 0x1f) + 3; distance = ((a & 0xe0) << 3) + b + 17
```

The native routine runs according to compressed-byte accounting and can reload
flags after producing the final output byte. The inspection utility stops at the
declared output length and adds bounds checks. Exact matches on the three supplied
plain-file pairs establish those sample outputs, not equivalence on malformed or
all possible streams. One byte remains unconsumed by the utility on the four LZC
samples; native flag reloads are a candidate explanation, not a separately traced
runtime observation.

`0x658f40` checks bit `0x8` in the resource field at `+0x10`, validates the
loaded header, allocates space for the length at header `+8`, and calls the
compression dispatcher. It then calls `0x658dd0` for further resource processing.
This connects the frontend/global flags `9` to a compression-handling path.

`0x6589a0` advances through a loaded block by **`8 + u32_at(chunk + 4)`** and
passes each chunk to `0x64a8b0`. This directly corroborates the file-based chunk
walker. `0x64a9c0` recursively traverses high-bit chunk IDs, preserves alignment
using `0x7f`, and treats `0xB3320000` specially depending on a global flag. It
contains a recursion-depth check. Exact payload handlers and that flag's meaning
remain open; the generic parser does not interpret these transformations.

### VPAK semantics corroborated in code

`0x64af20` searches `count` entries from offset `0x10`, advances five 32-bit
words per entry, and compares a name at `base + header[+8] + entry[+0]`.
It returns an index or `-1`. This corroborates the recovered 20-byte directory
and relative name offsets.

`0x664430` computes `base + 0x10 + index * 0x14` and uses the record as follows:

| Record field | File parser name | Native use |
|---|---|---|
| `+0x04` | A length | Allocation/copy size and logical `.bin` length |
| `+0x08` | B length | Logical `.vlt` length |
| `+0x0c` | A offset | Source bytes copied from `VPAK base + offset` |
| `+0x10` | B offset | Passed as `VPAK base + offset` |

It calls `0x663f40` with the formatted name `%s.bin` and copied A bytes, then
`0x664010` with `%s.vlt` and B bytes. Thus the A/B labels in the parser have a
code-supported interpretation as paired logical BIN/VLT payloads. Internal VLT
attribute types, fixups, class layouts and dependency-hash algorithms still need
their own investigation.

### Track, car, and renderer anchors

* `0x659530` constructs `TRACKS\STREAM%s.BUN`, passes the resulting path onward,
  and sets `BeginGameFlowLoadTrack`. Sector selection and eviction are untraced.
* `0x75bb40` constructs `CARS\%s\TEXTURES.BIN`, requests it through
  `0x752f00`, and conditionally chooses `VINYLS.BIN` or `PREVINYL.BIN`. The option
  fields and car-state structure have not been completely typed.
* `0x6c6080` invokes `D3DXCreateEffectFromResourceA`, selecting a resource name
  through a table beginning at `0x8f9be8`, and stores the effect interface at
  object offset `0x48`. This corroborates the embedded named FX resources.
  Full render-pass scheduling and shader instructions are unresolved.
* `0x5dd2e0` is another compression-dispatch caller associated with a resource
  labelled `Handler`. An early probe filename called it a texture candidate;
  the decompiled body does **not** establish a texture role, and none is claimed.

## Evidence index

Full immutable REA responses include assembly, reference kinds, complete body
ranges, pseudocode, and limitations. Readable pseudocode is in `pseudocode/`.
The machine-readable cross-reference index is `function-index.json`.

| Finding | Response | REA Evidence ID |
|---|---|---|
| Complete overview | `rea/002-overview.json` | `ev_2d1c5fdb3862ef9a1ab33eaea04a31a488f5e3938f2d3db4be71ad28de2ccbc5` |
| Frontend load | `rea/016-frontb-function.json` | `ev_68c12e0e492bde817b9512f3019545719df26f948fb9a316bb79106ce27c7652` |
| Global load | `rea/017-attrib-function.json` | `ev_c4d373d92aa1cec568e459847366a9b62a41417ff76c99b591581181307c066f` |
| Codec dispatch | `rea/020-codec-dispatch-function.json` | `ev_9a91fcd535f1f088c38caf6b44bd2e0fc901aa99ff33f405f7f0ca65d42a15a7` |
| JDLZ | `rea/022-jdlz-function.json` | `ev_6adb1036b411bf0c3b5885750c2c34e5b33c975a09e8888a1bcde930e2f1f2d7` |
| VPAK payload loader | `rea/024-vpak-function.json` | `ev_86d6066f3666776b0f6816fe9a1892e5525d0f198876e660657da875bfb092ea` |
| Effect creation | `rea/027-effect-function.json` | `ev_6d7a902cc7f2c49fe274ac438100940fc6c0b85295c03ffc1f7d51a08b0f51fe` |
| VPAK lookup | `rea/028-vpak-lookup-function.json` | `ev_cbb15cd8c940ea9c36ece926e2be44a5f7af09a150f1edfe9e6df964d2fd703d` |
| Loaded-resource decode | `rea/032-compressed-resource-function.json` | `ev_33191eb5fbd2ee9c646ed01c781eb941194b2fc0c7520ceb8ec080cadecd3fcf` |
| Chunk walk | `rea/034-chunk-dispatch-function.json` | `ev_d3ed007646e20824345188769f4361517927c2c1765f90efaeecdd49da1f7a65` |
| Recursive chunk layout | `rea/035-chunk-layout-function.json` | `ev_dc2896da89a55d1d6d4617bcb3131a0b193600aa9236c176d28ede351c90ae50` |

The first app-connected attempt timed out at 300/330 seconds. The task-local
session completed import, default analysis and overview in about 460 seconds
with a 1,200-second startup allowance. This was a task-local environment setting,
not a modification to the installed MCP configuration.
