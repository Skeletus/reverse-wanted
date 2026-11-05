# Invalid baseline provenance

This run must **not** be used as the old-solver baseline. During the temporary
source restore, copying preserved an older modification time and Cargo reused
the corrected vehicle library. The executable therefore did not contain the
intended old solver despite the directory name.

The files are retained for audit. Use the separately rebuilt and verified
`before/gpu-180-verified/` run for the exact-180-km/h before comparison once it
is available. The earlier `before/gpu/` run remains a valid old-solver capture,
but its incoming impact speed was approximately 155 km/h, not 180 km/h.
