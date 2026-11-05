# Validation notes and failure provenance

The initial `driving/` run is intentionally retained. It is **not an acceptance
run**. Its original per-case `pass` flag checked contact presence too weakly.
Persistent-wall and landing traces revealed frozen pose with increasing velocity
despite those flags. Later fixture assertions explicitly require settling for
those two cases; no physics coefficients are changed to satisfy the assertions.

The mechanism was repeated zero-time contact at map-scale float precision:
`penetration - skin` could round to zero, exhausting the event budget and
discarding motion time while the next native integration continued applying
forces. The repair belongs in contact separation/time advancement, not engine,
tire, suspension, velocity clamps, or world exclusions. See the final solver
regressions and rerun logs for its disposition.

Highlands' first driving run traversed both directions. Its failing zero-contact
assertion counted upward road contacts on tick zero, caused by placing a level
car on the sloped road. Full contact telemetry identifies support-strip normals
near Y=0.996 and no wall contact. The corrected tunnel acceptance distinguishes
road contact from any wall or steep-face obstruction and still requires forward
progress and no residency stop. This changes the test classification, not the
collision system or original geometry.

The standalone `--validate-sim` fixture loads only sector141 unless `--rockport`
is supplied. Its long former render-wall stop trajectory now leaves the finite
road surfaces in that isolated sector; the geographic AABB is not proof of
continuous road coverage. Its first accelerate/brake/steer traces are useful
no-contact comparisons, but its 24-second result is not full-city driving
acceptance. Original-world streaming, reload, tunnel and installed driving
fixtures provide separate evidence.

Earlier `baseline-tests.log` and `tests.log` rustdoc runs overlapped ongoing source
changes and are not clean full-suite results. `tests-final.log` initially exposed
an extreme-finite-bounds constructor test failure: huge triangles normalized to
zero before span validation. Span validation now precedes degenerate-face
skipping. Final acceptance logs must be identified explicitly in RESULTS.md.
