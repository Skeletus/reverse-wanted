# M6.1.5 world expansion audit

## Existing architecture and restrictions

The checkout has no .git directory. Initial audit found no applicable AGENTS.md in the workspace or parent. Original installation is read only.

`nfsmw-formats::scenery` reads the original L2RA stream directory (0x34110, 92-byte records), verifies unique IDs, alignment and file ranges. `SectorLoader::inventory` scans scenery chunks and derives renderer-coordinate AABBs from authored terrain placements, falling back to other placements for scenery without terrain. These are residency bounds, not district polygons or native road adjacency.

`Drive::enable_rosewood` previously embedded analysis/m4/rosewood-sectors.tsv (174 inferred geographic entries). `Streaming::new` intersected that list with the actual inventory and required sector141. This was the intentional map restriction. The sector parser and resource index themselves were already world-wide.

The existing loader resolves local, shared and cross-sector original model/texture dependencies, authored alternative LOD keys, instance transforms and normals. It preserves missing structural model/texture errors. Existing approximations remain: some unavailable decorative models omitted, white diffuse for certain unresolved prop textures, unsupported SHD passes omitted, event barriers omitted, primary material pass and approximate lighting. No new replacement assets.

Streaming uses one worker, one pending request and one response slot. It prioritizes current AABBs (12m contact margin), then 3 seconds of velocity lookahead capped at60m/s. Load radius450m, retention radius650m, maximum20 sectors and384MiB scene payload remain. CPU-prepared sectors contribute to queries only after renderer publication; each unload removes visual and collision residency. Arc collision views avoid rebuilding every sector. Stale work is discarded; failures are quarantined instead of retried each frame.

Caches already have end-of-load limits: decoded shared model payload64MiB and decoded shared textures128MiB. Original source packs and indices have bounded asset-dependent lifetime. Scene payload is not process RSS or total VRAM; collision grids, source data, preparation and graphics driver allocations require separate measurement.

Original ground strips/material keys are decoded by collision.rs and ground_world.rs. Render XYZ maps to [X,Z,-Y]; decoded physical collision maps to [Z,Y,X]. Triangle flag8 stays excluded. Original VPAK material lookup/fallback stays unchanged. Convex response remains unsupported. The finite-surface contact fix and native retention ABI are outside the edited code.

## Expansion plan / implementation

1. Inventory every original section, scenery placement, collision strip and material; separate data packages from spatial sectors.
2. Register all authored scenery sectors directly, removing the inferred geographic list. Preserve all parser/resource/surface checks and initial141 requirement.
3. Keep existing bounded spatial scheduling and render-ready collision synchronization. Regress adjacent-sector retention, distant-region eviction and revisits.
4. Exercise all scenery loads and original collision probes; report individual failures rather than pretending a registered sector is supported.
5. Capture representative original regions; record bounded streaming sweeps separately from physical driving. Validate shared-edge connectivity separately from arbitrary AABB overlap.
6. Run regression tests and publish coverage limits explicitly. Complete coverage requires representative continuous physical routes, not an inventory or teleport sweep alone.

## Full-inventory issues exposed and corrected

The scan distinguishes606 scenery sections from720 resource entries. Section2600 contains only observed SKY/airliner models and no triangle/convex collision; its global AABB is not a road residency boundary. `streaming_inventory` content-checks that original package before excluding it, leaving605 spatial entries, and leaves the raw audit intact. Structural roads (including the currently failing1957) are not geographically excluded.

Material key0 previously collided with the class schema in a raw attribute lookup. Native455960 rejects zero;6e95e0/6e9790 resolve absent CARP materials to the original unknown collection5a0a54bd. The wheel fallback profile remains available; invalid genuine layout data still fails. See MATERIAL-LOOKUP-FIX.md.

Some valid scenery contains no ground strips or retained obstacle triangles. It now builds an explicitly empty resident collision sector. Separately, when no sectors are GPU-published during reset/diagnostic relocation, streaming publishes an unloaded collision world with no residency and no contacts, instead of retaining stale geometry and setting a misleading asset error. Neither path adds a plane or modifies vehicle dynamics.

The full map still exposes a real structural-texture failure in1957. That guard remains; the failure is quarantined and reported. Full-map success is not declared.
