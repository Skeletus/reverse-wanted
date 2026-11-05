# Invalid baseline provenance

This run used a cached corrected vehicle library after a source copy preserved
an old modification time. It is not an old-solver baseline and must not be used
for before/after claims. Files are retained for audit; use the later explicitly
rebuilt `before/runtime-verified/` run when available. The original
`before/runtime/` remains the valid initial old-solver run.
