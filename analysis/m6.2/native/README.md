# M6.2 bounded executable investigation

Date: 2026-10-31. Original installation read only. REA `open_binary` verified
installed speed.exe SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Ghidra connector reported no live instances. Exports here use installed Ghidra
12.1.4, explicit seeds, `-noanalysis`, and `tools/M5Focused.java`. Each export
retains target digest, body, pseudocode and assembly. These are static observations,
not runtime comparisons or REA analysis Evidence IDs. `rea-identity.json` is an
empty ledger (opening a target is not an analytical evidence operation).

## Reused verified facts

See `analysis/m6.1/{ASSETS,NATIVE}.md`, `analysis/m6.1.5/NATIVE-AUDIT.md`,
and `analysis/m5/rigidbody-findings.md` for the original bounded exports.

- CARP model strips use signed16 /128 positions plus float3 strip center;
  instance inverse transform is separate from visual scenery coordinates.
- BMW original first collision record bounds: [0.938,0.621,2.284]; mass1300;
  inertia approximately [2427.66235,5283.63428,548.37689], initial COM zero.
  Bounds do not prove the complete collision volume: model has 10 records.
- 783b80 accepts instance group+18 only if zero or enabled in byte table902160;
  rejects query mask & u16(instance+12); deduplicates with instance+10 query stamp.
  Sector reference upper16 selects table9b38a0; lower16 selects stride64 instance.
- Collision grid has 103x92 cells, 64-unit cell width; its membership is physical
  metadata, not a render visibility/road adjacency rule.

## Initial call relationships (refined by recovery sections below)

| Export | Observed behavior | Unresolved boundary |
|---|---|---|
| body/6a6e30 | Attempts model construction672050 before bounds fallback | Actual BMW child selection and flags |
| contact/672050 | Model byte+16 child count; signed16+1e first child; stride30; calls66a890; falls back parent if no child accepted | Full model geometry interpretation |
| world/66a890 | Extents signed16+10/+12/+14 scaled.001; translation+8/+a/+c; rotation+0/+2/+4/+6; material key+24; child bit20 exclusion; primitive bits0e and extra geometry bit10 | Packed extra mesh topology |
| contact/6bb4d0 | Calls6a7290 and6a7110 under slot4c; separate ground pass6ba510 or699cc0 under slot50 | Virtual gate meanings |
| world/6a7110 | Shape flags require1 and exclude8. World wall list at cache+4c stride28. Optional swept volume broad test; invokes772da0 per body primitive | Body-shape flags above are not CARP strip flags |
| world/6a7290 | Cache+70 obstacle records converted7640a0, tested48c100, penetration moves pose, then698ea0 response | Registry/object category producer |
| obstacles/772da0 | Builds finite vertical rectangle from two endpoints, with zero third half-extent; tests48c100; mask and facing tests; emits contact callback | Packed wall producer followed below |
| obstacles/7640a0 | Converts instance position, half-extents and matrix to primitive; offsets center by up*half-height | Not the CARP strip decoder |
| query/48c100 | Dispatches 3x3 shape pair table895408; clears result fields+7c/+8c/+9e and seeds separation+ac | Individual narrow-phase kernels |
| obstacles/698ea0 | Builds body/static solver packet, calls488f70, writes linear and angular velocities and wakes body | Full solver and native material coefficient semantics |
| query/789ec0; gather/789320 | Cached region refresh; mask4 gathers walls7844f0, mask8 gathers787710, mask10 gathers784410 | Exact original cache lifetime and streamer |

Pseudocode parameter types and stack variables may be incorrect; conclusions above
are checked against offsets and calls in assembly. Host SAT/impulse algorithms must
remain labeled provisional unless separately traced and compared.

## Initial strip census (superseded by complete wall census below)

`cargo run -p nfsmw-formats --example m62_inventory --offline` scans bounded
directory sections from installed L2RA/STREAML2RA. `carp-inventory.csv` records
379 sections containing strips, 243429 strip triangles and 45534 unsupported
other records in those sections. This initial CSV omits sections with zero strips;
it is not a complete census of other resource types.

243403 triangles have activation group0. Group754 contributes 16 triangles in
sector948 (flags14) and 10 in1879 (flags4). Default runtime activation for this
group remains unknown; neither arbitrary activation nor silent deletion is
verified original behavior. Decoder now retains activation_group explicitly.

## Initial gaps (updated below)

At the initial audit, event activation defaults and body-volume children were
unknown. The sections below close reset-state activation, wall-record decoding,
the absent disk-co table question, and the BMW world-contact primitive union.
Contact persistence/warm-starting, native solver friction/restitution and matched
original executable impact traces remain incomplete. No original-game collision
parity follows from these static exports.

## Wall region recovered and decoded

`wall-gather/0x7844f0.txt` closes the previously unsupported second model
region: **these are wall rectangles, not generic convex hull records**. Count
u16(model+4), start model+16+u16(model+2), stride32. Each record contains float3
endpoint A at+0, material index byte+c, flags byte+d, float3 endpoint B at+10,
reciprocal XZ segment length float+1c. Material lookup uses the same model key
table as strips. `wall-distance/0x7627b0.txt` proves the reciprocal is squared
for normalized segment projection and computes finite XZ segment distance.

7844f0 checks query masks and local vertical/radial overlap, inverse-transforms
**only the two endpoints**, retains the original reciprocal, and emits a
40-byte runtime record with resolved material and distance. 772da0 uses transformed
endpoints to build a **world-vertical** rectangle, even for tilted instances.
The Rust decoder follows this ordering, keeping walls separate from wheel-support
strips. No mesh naming or surface inflation is involved. Geometry triangulation
for host SAT is a host representation of this verified original rectangle.

Native wall flags are tested against query masks; flag10 affects the facing test.
At772f91..772fc7, acceptance requires a strictly positive dot of authored wall
normal and narrowphase result normal. The sole bypass is last argument zero and
wallflag10 set. Caller6a7110 derives that argument from primitive runtimebit10;
699e50 sets this bit for spheres, while ordinary boxes omit it. Thus flag12 walls
can be double-sided for box children but retain facing tests for sphere children.
The exact BMW query-mask initialization remains unresolved (body+104 is copied
from initialization packet+34, and cache stores it at+94). Do not invent a mask
to discard the9 flag06 walls. Double-sided host contact is provisional, not the
recovered flag10 policy.

`carp-walls-inventory.csv` supersedes the initial strip-only census and covers all
720 directory entries, including empty and wall-only sections. All decode without
error: **45815 wall rectangles**, 243429 strip triangles. Walls: 37470 group0,
8345 conditional. Flags: 45455 with02,351 with12,9 with06.
`inventory-summary.json` contains the complete group histogram.
`decoder-validated.log`: four collision tests pass, including original sector141
(45 walls) and all prior Rosewood sections (17539 walls). No original bytes changed.

## Activation policy recovered

The byte table at VA902160 initially contains1 only at index0 and zeros elsewhere
in the inspected first1024 entries. `activation/0x723d30.txt` resets **4096 bytes**
on chunk34109 unload, clears the authored group registry9ab24c and sets group0=1.
Existing `analysis/m6.1.5/map-fidelity/native/visibility-registration/0x728c00.txt`
loads34109 by linking group records, without setting activation bytes.
`activation/0x72c5c0.txt` finds an authored group by key+8, calls72b9c0, and sets
the byte indexed by signed16 group+c to1 (optionally OR2/OR4). Deactivation
72c620/72c660 calls72ba30 then zeroes matching/all enabled groups; exact objdump
is retained. These are authored event/scenery groups, not sector residency IDs.

Group0-only participation therefore represents the decoded **inactive-event
state**, not a geometric exclusion used to hide contacts. Full gameplay startup
may enable selected groups; those event transitions and matched original free-roam
activation snapshots remain unverified. The decoder retains all grouped geometry;
it must not silently delete conditional walls or relabel them malformed.

Investigation correction: a seed typo72c630 pointed inside72c620. Its export was
removed and is not evidence; the proper72c620 disassembly is retained separately.
No implementation conclusion uses that typo or the private analysis database's
corresponding function definition.

## Additional object registry and BMW child volumes

`wall-gather/0x787710.txt` is the strip triangle-neighborhood producer at
cache+5c, not an extra obstacle format. `784410 -> 784170` populates cache+70
from grid category2. Disk references use registered sector+10, stride70;
7639b0 proves this pointer binds CARP `co\0\0`. Other packed references resolve
through runtime map783490. Admission requires byte(object+20)==0 and radius
overlap. 7640a0 consumes this record's position+0, extents+10, matrix+30 and
bytes26/27, then the body tests the resulting primitive through48c100.

`probe_resources.py` scans all720 bounded stream sections and global L2RA CARP
groups (CDat, Map, RNgp, Arti). **Zero nonempty co tables** are present in this
installed dataset. `co-summary.json` and `co-records.json` retain this result.
This closes the missing disk-co concern for these exact assets; runtime generated
objects, dynamic props, and registration from other assets remain distinct gaps.

The same read-only probe decodes all10 BMW collision records from the already
verified GLOBALB payload at2340b0; `bmw-shape-records.json` retains every field.
Parent0 has9 children starting1. Children1/2 have flags46; children3/5/6/7/8/9
flags82; child4 flags50. 66a890 uses signed16 translation/extent scaled.001 and
four quaternion components scaled3.0518509447574615e-5 (VA896ab8). Parent-child
selection672050 attempts all9 children before fallback. Vtable8ac340 slot8
(installed by6b59f0 at body+68) resolves6a6da0, exported under `bmw-shapes/`.
It maps rawbit2 -> runtimebit1 (world admission), bit4 ->2, bit8 ->4,
bit1 ->8 (excluded); rawbit40 dispatches699ea0 and rawbit80 dispatches699e50.
Consequently replacing this by the parent's single bound is provisional.
Child4's bit10 geometry uses interface slot+c ->697120 and a separate list;
its complete topology/participation is not established here.

`primitives/699ea0` adds rigidbodyspecs+0/+4/+8 padding to box half-extents
and constructs type1. The verified inherited BMW values are all zero.
`primitives/699e50` constructs type2 with the radius replicated on three axes
and runtimeflag10 set. That radius is the **float at model record+20**, passed
by66a890, not the quantized signed16 half-extent. `68b8b0` transforms child center
with the body matrix; type2 retains identity orientation, type1 composes child
and body orientations. These observations establish two boxes and six spheres
for the BMW's native world-contact union:

- Box1 center[-.004,-.244,-.001], half[.934,.376,2.289], identity rotation.
- Box2 center[0,.384,-.968], half[.598,.232,1.308], identity rotation.
- Sphere centers and full-precision radii are retained in the JSON raw records;
  four front spheres use float bits3ea83dea, two upper spheres3e7244a8.

Runtime `native_body_profile.rs` now decodes this union from the bounded original
model, rejects unsupported world-contact child types and invalid child ranges,
and preserves existing parent bounds/inertia. The child4 extra-mesh path is not
included in this union. Applying that union to arbitrary support strips would
be an additional host policy; native772da0 specifically establishes wall use.
