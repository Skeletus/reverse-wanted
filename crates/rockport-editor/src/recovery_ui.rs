use super::*;
use rockport_document::storage::recovery::{RecoverySession, Snapshot, Status};

pub(super) struct RecoveryUi {
    session: Option<RecoverySession>,
    workspace_data: PathBuf,
    snapshots: Vec<Snapshot>,
    reviewed: std::collections::HashSet<PathBuf>,
    manager: bool,
}

impl RecoveryUi {
    pub(super) fn new(
        root: &std::path::Path,
        store: Option<&Store>,
        enabled: bool,
    ) -> Result<Self> {
        let workspace_data = std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(".rockport");
        let session = enabled
            .then(|| RecoverySession::start(&workspace_data.join("recovery-state"), root))
            .transpose()?;
        let mut recovery = Self {
            session,
            workspace_data,
            snapshots: Vec::new(),
            reviewed: Default::default(),
            manager: false,
        };
        if let Some(store) = store {
            recovery.remember(store)?;
        } else {
            recovery.refresh();
        }
        Ok(recovery)
    }

    pub(super) fn remember(&mut self, store: &Store) -> Result<()> {
        if let Some(session) = &self.session {
            session.remember_project(&store.directory)?;
            self.refresh();
        }
        Ok(())
    }

    fn refresh(&mut self) {
        if let Some(session) = &self.session {
            self.snapshots = session.discover(&self.workspace_data);
        }
    }

    pub(super) fn open_manager(&mut self) {
        self.refresh();
        self.manager = true;
    }

    pub(super) fn snapshot(&self, store: &Store, document: &Document) -> Result<()> {
        if let Some(session) = &self.session {
            session.snapshot(store, document)?;
        }
        Ok(())
    }

    pub(super) fn finish(&self) -> Result<()> {
        self.session
            .as_ref()
            .map_or(Ok(()), RecoverySession::finish)
    }

    pub(super) fn resolve_saved(&mut self, store: &Store, document: &Document) -> Result<()> {
        if let Some(session) = &self.session {
            session.resolve_saved(store, document)?;
            for snapshot in &mut self.snapshots {
                snapshot.status = session.status(&snapshot.path);
            }
        }
        Ok(())
    }

    pub(super) fn resolve_saved_copy(
        &self,
        store: &Store,
        published: &Document,
        source: &Document,
    ) -> Result<()> {
        self.session.as_ref().map_or(Ok(()), |session| {
            session.resolve_saved_copy(store, published, source, &self.workspace_data)
        })
    }

    fn should_prompt(&self, snapshot: &Snapshot) -> bool {
        snapshot.status == Status::Interrupted && !self.reviewed.contains(&snapshot.path)
    }
}

fn snapshot_rows<'a>(
    ui: &mut egui::Ui,
    snapshots: impl Iterator<Item = &'a Snapshot>,
) -> Option<PathBuf> {
    let mut restore = None;
    egui::ScrollArea::vertical()
        .max_height(360.)
        .show(ui, |ui| {
            for snapshot in snapshots {
                let status = match snapshot.status {
                    Status::Legacy => "Legacy recovery",
                    Status::Active => "Editor session active",
                    Status::Interrupted => "Interrupted session",
                    Status::Clean => "Recovery snapshot available",
                    Status::Dismissed => "Dismissed",
                    Status::Saved => "Covered by a save",
                };
                let project_dir = snapshot.path.ancestors().nth(4);
                let stamp = snapshot.path.file_name().unwrap().to_string_lossy();
                let millis = stamp.split('-').next().and_then(|s| s.parse::<u64>().ok());
                ui.group(|ui| {
                    ui.label(format!(
                        "{} · {} · {status}",
                        snapshot.profile, snapshot.project
                    ));
                    if let Some(dir) = project_dir {
                        ui.label(dir.display().to_string());
                    }
                    if let Some(millis) = millis {
                        ui.label(format!(
                            "Unix timestamp {}.{:03} UTC",
                            millis / 1000,
                            millis % 1000
                        ));
                    }
                    if ui.button("Restore as unsaved edits").clicked() {
                        restore = Some(snapshot.path.clone());
                    }
                });
            }
        });
    restore
}

impl App {
    pub(super) fn recovery_dialogs(&mut self, ctx: &egui::Context) {
        let mut restore = None;
        let mut dismiss = false;
        let mut refresh = false;
        if self.recovery.manager {
            egui::Window::new("Recovery Manager")
                .open(&mut self.recovery.manager)
                .show(ctx, |ui| {
                    refresh = ui.button("Refresh").clicked();
                    if self.recovery.snapshots.is_empty() {
                        ui.label("No recovery snapshots found.");
                    }
                    restore = snapshot_rows(ui, self.recovery.snapshots.iter());
                });
        } else if self
            .recovery
            .snapshots
            .iter()
            .any(|s| self.recovery.should_prompt(s))
        {
            egui::Window::new("Crash Recovery Available").show(ctx, |ui| {
                ui.label("An editor session ended unexpectedly. Restoring opens unsaved edits.");
                restore = snapshot_rows(
                    ui,
                    self.recovery
                        .snapshots
                        .iter()
                        .filter(|s| self.recovery.should_prompt(s)),
                );
                dismiss = ui.button("Keep official files").clicked();
            });
        }
        if refresh {
            self.recovery.refresh();
        }
        if dismiss {
            let session = self.recovery.session.as_ref().unwrap();
            let result = self
                .recovery
                .snapshots
                .iter()
                .filter(|snapshot| self.recovery.should_prompt(snapshot))
                .try_for_each(|snapshot| session.dismiss(&snapshot.path));
            self.recovery.refresh();
            if let Err(error) = result {
                self.message(format!("Could not dismiss recovery: {error}"));
            }
        }
        if let Some(path) = restore {
            match self.restore_snapshot(&path) {
                Ok(()) => {
                    // Suppress the current prompt while the recovered edits are being reviewed.
                    // The persistent decision remains pending until a save or explicit dismissal.
                    self.recovery.reviewed.insert(path);
                    self.recovery.manager = false;
                }
                Err(error) => self.message(error),
            }
        }
    }

    fn restore_snapshot(&mut self, path: &std::path::Path) -> Result<()> {
        let document = Store::recover(path)?;
        let kind = document
            .scene_kind()
            .ok_or("This snapshot uses an unsupported scene profile.")?;
        if self
            .editor
            .document()
            .scene_kind()
            .unwrap_or(SceneKind::Rockport)
            != kind
        {
            if self.dirty_inactive_scene() == Some(kind) {
                return Err(format!(
                    "Save current edits in {} before restoring.",
                    kind.title()
                ));
            }
            self.switch_scene_for_recovery(kind)?;
        }
        if self.dirty() {
            return Err("Save current edits before restoring a snapshot into this scene.".into());
        }
        let matching_project = self.editor.document().project.id == document.project.id
            && self.store.as_ref().is_some_and(|store| {
                store.directory.canonicalize().ok().as_deref() == path.ancestors().nth(4)
            });
        if matching_project {
            self.editor.edit("Recover document", |d| {
                *d = document;
                Ok(())
            })?;
            if let Some(store) = &mut self.store {
                store.mark_recovered();
            }
        } else {
            let recovery_store = Store::create(
                &self
                    .recovery
                    .workspace_data
                    .join("unsaved")
                    .join(Uuid::new_v4().to_string()),
                &self.root,
            )?;
            self.editor.edit("Recover document", |d| {
                *d = document;
                Ok(())
            })?;
            self.store = None;
            self.recovery_store = recovery_store;
        }
        self.layer = self.editor.document().project.layers.first().map(|l| l.id);
        self.selection = None;
        self.drag = None;
        self.external.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unreviewed_interrupted_snapshots_trigger_the_crash_dialog() {
        let mut ui = RecoveryUi::new(std::path::Path::new("unused"), None, false).unwrap();
        let mut snapshot = Snapshot {
            path: PathBuf::from("snapshot"),
            project: Uuid::nil(),
            profile: SceneKind::Rockport.profile().into(),
            status: Status::Legacy,
        };
        for status in [
            Status::Legacy,
            Status::Active,
            Status::Clean,
            Status::Dismissed,
            Status::Saved,
        ] {
            snapshot.status = status;
            assert!(!ui.should_prompt(&snapshot), "{status:?}");
        }
        snapshot.status = Status::Interrupted;
        assert!(ui.should_prompt(&snapshot));
        ui.reviewed.insert(snapshot.path.clone());
        assert!(!ui.should_prompt(&snapshot));
    }
}
