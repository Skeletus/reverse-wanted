# Rockport Editor recovery notifications

Startup previously treated every valid snapshot as evidence of a crash. Snapshots were also created during normal editing, and the Keep official files button cleared only the running editor's list. Save All and clean shutdown did not update recovery eligibility.

## Session and snapshot lifecycle

- Each interactive editor session holds a unique OS file lock under .rockport/recovery-state. Normal exit publishes a clean marker atomically. A snapshot's session identifier is written before the complete snapshot directory is published.
- Automatic crash recovery requires an unresolved snapshot whose owner lock can be acquired and whose clean marker is absent. An active owner, a clean session, or an unknown owner does not qualify. The existing project writer lock is independent of the session lock.
- Closing with unsaved edits offers a close action that takes recovery snapshots for dirty scenes before exiting without writing official files. Such snapshots appear in the manager as recovery snapshots from a clean session.
- Keep official files persists a dismissal for each snapshot offered in the crash dialog. The snapshot remains available in the manager. Restoring temporarily suppresses that snapshot's prompt for the current editor. Saving or dismissing provides a durable decision.
- A successful Save All resolves only snapshots with a complete revision that matches the published manifest and every referenced layer. The editor skips resolution for partial or failed saves. Save As can resolve the matching source revision after checking that the new official copy covers it.
- File → Recovery Manager lists snapshots by project path and ID, world profile, UTC timestamp, and status. Restore opens unsaved edits through the editor's undo history. It keeps the project attached only if it is already open at the snapshot's source directory. Other restores become untitled and require Save As. Dirty target scenes must be saved before restore. Another active scene's edits are preserved when switching to the target scene.

## Legacy data and retention

Existing snapshot directories and their format are preserved. The manager discovers legacy snapshots under .rockport/unsaved, workspace projects under .rockport, and registered external project directories. Opening an external project once registers it for future launches. A valid snapshot without reliable owner metadata is listed as legacy recovery and does not trigger a crash alert.

The existing ten-snapshot retention budget applies to newly managed snapshots per project recovery directory. Legacy snapshots are excluded from that budget so the first new snapshots cannot evict older data during migration. Decisions and session markers are stored separately from snapshot payloads and official project files.

## Limitations

- Exact revision comparison is conservative. An older, different snapshot is retained even when some of its changes may be present in a later save.
- Abrupt termination can recover only snapshots that completed publication before the process ended. Autosave still checks at 60-second intervals. An unclean session with no complete snapshot has no crash recovery offer.
- Session and dismissal records are local to the launch workspace. Moving a snapshot changes its path-based decision key. Saved projects outside that workspace become discoverable after being opened there. Small session and decision records currently have no garbage collection.
- Snapshots using unsupported world profiles remain listed but cannot be loaded into an editor scene. Unknown components within supported profiles round-trip through recovery.

## Validation coverage

The document tests use temporary projects and session directories. They cover clean shutdown with no changes and with recoverable edits, lock contention across editor sessions, real child-process termination, restart after dismissal, legacy discovery, manual reads of dismissed snapshots, preservation of unknown component payloads and official files, and ten-set retention for managed snapshots alongside legacy data. Save tests exercise a successful full save, a partial save that writes one layer and fails two files, exact revision matching, and resolution through Save As. The editor unit test covers the automatic prompt policy for every recovery status.

A read-only hash check of the existing workspace snapshots verified all 109 untitled manifests and all 10 Prop Testing Grounds manifests against their recorded files.

## Check results

| Check | Result |
| --- | --- |
| cargo test --offline --workspace | Passed, 358 tests |
| cargo test --offline --workspace -- --ignored, with NFS_MW_ROOT set to the installed game | Passed, 79 tests, including Prop Testing Grounds and original-asset cases |
| cargo clippy --offline --workspace --all-targets -- -D warnings | Passed |
| rustfmt check on the changed storage and recovery modules and scene-switch module | Passed |
| cargo fmt --all -- --check | Reported existing workspace formatting differences. Recovery edits follow rustfmt without reformatting unrelated code. |
| git diff --check | Passed |
| cargo build --offline --workspace | Passed |
| Installed-asset editor smoke in an isolated working directory | Passed. Cancel preparation, Play, Pause, 100 exact Steps, Resume, and Stop completed with the document unchanged. |

Recovery behavior was verified through the storage, subprocess, and editor policy tests. The graphical Recovery Manager was not exercised by manual clicks in this run.
