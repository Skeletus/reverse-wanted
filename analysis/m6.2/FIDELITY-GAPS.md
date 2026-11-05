# Fidelity boundaries

M6.2 uses original decoded static surfaces and the original BMW wall-query child
volumes. It does not claim original collision-engine parity.

1. **Response:** SAT/manifold construction, sequential impulses, Coulomb friction
   0.35, zero restitution, solver iterations, 1 mm separation and continuous-event
   budgets are isolated host policy. The frontal-impact follow-up corrects the
   native wall path to 699b50/699410/488830; 698ea0/488f70 is the generic-object path.
   Neither is fully ported or compared with matched original impacts. Recovered
   BMW collision-only inertia factors remain unported. Shared future-hit constraints
   and batched impulses are provisional; see `frontal-impact-stability/RESULTS.md`.
   Penetration correction
   changes position without adding velocity. Event-budget exhaustion consumes
   time with bounded small-step contact projection; it no longer freezes pose.
2. **Wall selection:** native query-mask initialization is unresolved. All decoded
   group-zero walls participate. The host treats them as two-sided. Original
   772da0 facing rules, including the flag10 exception for box children, are
   documented in `native/README.md` but not reproduced by the host adapter.
3. **Activation:** group-zero-only is the verified inactive-event state. Authored
   event barriers remain decoded and counted, but no race/mission activation
   state is invented. Original gameplay startup activation snapshots are absent.
4. **Body versus ground:** the recovered two-box/six-sphere union queries walls.
   Strip-body collision uses the decoded parent bounds as a provisional oriented
   box, independently of the preserved M6.1 wheel support path. Original BMW
   child4's extra mesh registration and full ground/body primitive dispatch are
   not reproduced. No road-normal or curb-height exclusion hides body contacts.
5. **Angular CCD:** finite translating boxes and spheres have continuous tests.
   Rotating intervals are bounded subdivisions with endpoint/bisection checks;
   extremely narrow enter-and-exit angular events remain an approximation.
   Initially deep overlap cannot identify which side the car should occupy.
6. **Suspension ordering:** the preserved native wheel pass can apply upward
   penetration correction after the chassis solve. A severe landing in a gap
   too small for the car may introduce a ceiling overlap until the next tick.
   Ordinary tunnel/landing fixtures must pass; squeezed configurations are not
   certified and suspension parameters were not retuned to mask this boundary.
7. **Authored objects:** explicit CARP references provide chassis collision only;
   they do not currently provide wheel support or automatic visual alignment.
   Unsupported references produce entity diagnostics. Play/standalone share the
   same preparation, UUID ownership and session-only collision resources.
8. **Resource coverage:** all original CARP sections are inventoried. Disk `co`
   object tables are empty in these assets. Runtime dynamic registry props,
   breakable objects, traffic and event gameplay are not implemented. Sector551
   has no eligible collision geometry in the local representative fixture.
9. **Validation:** asset decoding, controlled tests and GPU geometry inspection
   do not substitute for exhaustive driving on every street or matched original
   execution. Final results list exactly which scenarios and captures ran.

These are explicit replacement boundaries for subsequent fidelity work; none
is a claim that the provisional implementation is the original algorithm.
