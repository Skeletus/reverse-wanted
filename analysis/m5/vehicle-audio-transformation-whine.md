# M5 audio transformation: whine activation boundary

Source: installed speed.exe SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Read-only, bounded standalone Ghidra, explicit seeds/no default program analysis.

The separate CAR_WHINE bank cannot be enabled as a continuous forward BMW
transmission layer based on its name or listening impression. The native gate
is now traced beyond the previous ledger:

- Misc constructor `4f5500` installs vtable899354. Its v10=`4da070`
  requires controller types2/3/7. v14=`4da0a0` stores type2 at component+48;
  descriptor8ee6c8 identifies SFXCTL_Shifting, factory `4bb990`.
- `4bb990` constructs `4b3560` with vtable896b5c. Its init v1c=`4b37d0` clears
  Shifting+31; v24=`4c5510` calls `4c4db0` regardless of gear-change direction.
- Unconditional instructions `4c4dd5..4c4de9` read
  Shifting+28 → Physics+30 → +8c, compare to zero, and SETE → Shifting+31.
  Physics+8c is the current original gear state copied from owner cache+1f0
  by `4c8740`. The reverse/native gear index0 identification belongs to the
  original transmission/producer evidence.
- Misc v24=`4f33b0` calls `4ec2f0` only when Shifting+31 is set; otherwise it
  stops/frees the existing whine instance. Global8f86f8 is a second gate.
  This supplies a zero-gear activation rule, not a BMW-specific forward pitch
  or universal forward gear-whine layer.
- `4ec2f0` forms the nine-word CAR_WHINE packet described in the previous
  mapping ledger. Spatial source and owner+64/cache+4 remain dependencies.
  No arbitrary wheel-speed/RPM assignment is integrated here.

`4c4db0`'s downstream switch cases are not reconstructed by this seed's partial
body. The prefix gate is decoded before the switch and has no conditional
branch bypass; this report makes no claim about omitted shift-state cases.
See [export paths and digests](vehicle-audio-transformation-whine-evidence.json).

This narrows an unresolved component. It does not explain the missing iconic
forward sound, certify forward timbre, or justify enabling a reverse-gated
resource during ordinary forward driving. Rust whine remains isolated.
No physics/transmission state or sample assets were changed.
