# M6.1 bounded native evidence ledger

Target: installed `speed.exe`, SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. REA opened this exact x86 PE with Ghidra selected. Deep exports use the existing `tools/run_m5_ghidra.py` explicit-seed, `-noanalysis` workflow and Ghidra 12.1.4. Each export records target digest, decoded body, assembly and references. Pseudocode types are provisional; assembly is authoritative. These are static observations, not runtime measurements.

| Address | Evidence | Observation / limitation |
|---|---|---|
| 671530 | M5 `ghidra-suspension-deps` | Transforms wheel anchor; computes linear plus angular point velocity; query extent is horizontal speed times dt plus downward travel plus radius, capped by half caller argument. Cached-triangle reuse requires previous compression positive and enabled caller flag. Separate fallback consent is literal true. |
| 6aa390–6aa3d4 | M5 `ghidra-wheel-corrected/0x6aa020.txt` | Ordinary suspension caller pushes enabled=1, radius from wheel+c4, context+d8 query cache, and twice context+84 as extent-cap argument. Context+84 comes from body interface+48 second component (69d4d0); its precise extent interpretation must remain traceable. |
| 789cc0 | M5 `ghidra-suspension-pow` | Dispatches cached 779170 or world 786750 query; resets material to fallback on miss; can explicitly restore prior-valid geometry on consented miss. Distance is dot(vertex0-anchor, normal). Do not discard retention merely because the point left the previous triangle. |
| 762d00 | `ghidra-contact/0x762d00.txt` | XZ triangle half-space test using vertices at strides 16 bytes. Two winding branches, exact zero comparisons; no barycentric tolerance. |
| 786750 | M5 `ghidra-contact-radius` | Reuses valid containing triangle when enabled; otherwise obtains broadphase candidates through 783d70 and selects via 778f80. |
| 778f80 | `ghidra-contact/0x778f80.txt` | Clears valid flag, iterates candidates, branches on candidate+12 bits 0/1. Calls 76c9b0 or 76cc10. Copies 48-byte selected triangle. Material pointer comes from packed model+10+u16(model+6)+u16(model+2)+4*u8(triangle+2c). |
| 783d70 | `ghidra-contact/0x783d70.txt` | Builds XZ bounds around query; global 9b38a8 grid query 7736e0, then 783b80 candidate filtering. |
| 783b80 | `ghidra-spatial/0x783b80.txt` | Grid cells enumerate packed sector/instance IDs. High 16 bits index sector table 9b38a0 (bound a8c), low 16 bits select 40-byte instance. Checks enabled groups, model pointer, flags and duplicate-query stamp. Horizontal radius rejection follows. |
| 7736e0 | `ghidra-spatial/0x7736e0.txt` | Converts AABB corners to cells, bounds cell ranges against grid dimensions and collects cell indices. Host hash grid is not this original layout. |
| 76c9b0 | `ghidra-spatial/0x76c9b0.txt` | Transforms query into candidate local space, checks model and XZ extents, loops 16-byte submesh descriptors, radius-tests and invokes 763bb0. Returned triangle transformed by 763b40. |
| 76cc10 | `ghidra-spatial/0x76cc10.txt` | Alternate transformed segment collision path for instance flags; not interchangeable with height lookup. |
| 402690 | M5 `ghidra-contact-radius` | Upward triangle normal with Y capped at .9999 without renormalization; already ported. |
| 66a4b0 / 66a460 | M5 `ghidra-surface-inputs` | Per-wheel material hold/rebind and decrement. Existing fallback profile is not a geometry-to-material mapping. |
| 6aaeaa–6aaf31 | M5 `ghidra-wheel-corrected` | First regained contact halves local angular Y/Z; already ported. Full body collision/landing impulses remain unresolved. |

The audit was saved before physics edits. Render triangles and the separate sector height resource must not be relabeled as native wheel collision geometry without a demonstrated data path.

**Completion correction, 2026-10-18:** the earlier671530 row mislabeled cache-reuse permission as retention consent. The [assembly stack audit](completion/native/CONTACT-LANDING-AUDIT.md) maps all five789cc0 arguments and corrects this claim. REA reopened the same target digest during the completion investigation. Native outer cache invalidation and complete landing/body impulses remain unresolved; finite-query miss invalidation in a host adapter must not be presented as recovered native lifecycle behavior.
