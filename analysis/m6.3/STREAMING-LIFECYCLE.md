# Residency and restoration

Original identity comprises disk section, registration file offset/ordinal,
scenery handle, sceneID and placement ordinal. ECS IDs are not persistent identity.
The worker carries immutable registration metadata with its prepared sector.
Runtime admission uses the same GPU-ready gate as the published collision world.
Revisiting a resident ID preserves the existing body instead of spawning another.

Supported draws remain in their owning sectors; motion changes uniforms only.
Missing geographic residency freezes a moving body's step without dropping its
velocity or inventing support. This is a bounded host safety policy, not native
activation-distance parity. Static geometry is read through current immutable
sector snapshots; bodies retain no pointers into unloaded collision buffers.

On source-sector eviction, runtime bodies are discarded and only a bounded
changed/hidden marker plus simulated timestamp remains. Original67bf80 saves a
hidden bitset and6828d0 compares reload clock to savedclock+180. The host applies
that recovered policy to the supported movable set: an impacted source revisited
within180 simulated seconds remains hidden; a later reload restores its original
pose. Untouched sources restore normally. This is not persistent moved-body storage.

Pause does not advance the simulation clock. Resume continues it; Step is the
existing neutral-input single120Hz tick. Reset restores original prop poses.
Stop drops the runtime and all temporary state. A new Play/standalone session
starts from original assets and authored document state.

Native full-body pressure can downgrade eligible RBSmackable bodies to
SimpleRigidBody. The host does not claim this downgrade, native distance policy,
or complete reset-mode parity. Scaled/unknown props remain unsupported and unchanged.
