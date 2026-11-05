# Authored original props

The editor catalog adds verified unit-scale cone/pylon meshes extracted from original registrations in disk sections171 and1848. The meshes are transformed back by the exact original placement pose, retaining the original mesh origin and explicit collision center. They use the same runtime body and solver as streamed original props. This does not improve the documented provisional physics or missing effects fidelity.

Choose a **Movable** entry in the editor's Original catalog and click visible ground. The tool creates an entity with a persistent UUID, a normal `rockport.transform`, and this component:

```json
"nfsmw.prop": {
  "version": 1,
  "data": { "asset": "nfsmw-prop/390ca828/1d7d816e" }
}
```

The exact reference must exist in the installed-asset catalog. The two numeric path segments identify the original smackable attribute and collision resource. Do not add `rockport.static_visual` or `rockport.static_collider` to this entity: the prop owns both representations. Unknown references, extra physics/destruction settings, unsupported component versions and scale settings produce diagnostics. No mass, inertia or shape is inferred from mesh appearance.

Save, undo/redo, duplicate and layer inclusion use the existing document mechanism. Play compiles at most128 included authored props, assigns UUID-sorted temporary draw IDs in the reserved `0xc0000000` range, and retains the original UUID separately. Simulation admission waits for the visual's GPU-ready acknowledgement. Authored visuals remain resident during Play so a displaced prop cannot acquire a dangling draw reference; physics uses the shared bounded activation policy. Stopping Play discards temporary state. A new Play session reconstructs original authored poses. Standalone project preparation uses the same compiler and runtime.

Manual validation: place a movable cone in front of the BMW, save the project, Play and strike it, Pause and verify its pose remains fixed, Step once with neutral input, Resume, then Stop. Verify the editable object's position is unchanged. Play again and verify its original pose returns. Duplicate the entity and verify independent movement and UUIDs. Load the saved project in standalone mode. The automated installed test covers the shared project preparation, visual-ready admission, transfer, UUID mapping, no extra static collider, reset, pause/step/resume/stop and document immutability; it is not a substitute for visual or original-game parity review.

## Storefront increment

The M6.3C catalog additionally exposes **Breakable** `nfsmw-prop/cc712dd6/b49b5a9f`, using the same UUID/document/runtime separation. Its original source sequence, fragment meshes and effects are shared with the two original placements. Custom physics, scale and destruction parameters remain rejected. This does not make other catalog visuals destructible. See destruction-effects/README.md and its validation boundary.
