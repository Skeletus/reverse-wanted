//! Recovery session ownership and decisions are independent of saved documents.
use super::*;

pub struct RecoverySession {
    directory: PathBuf,
    protected: PathBuf,
    id: Uuid,
    _lock: File,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Legacy,
    Active,
    Interrupted,
    Clean,
    Dismissed,
    Saved,
}

pub struct Snapshot {
    pub path: PathBuf,
    pub project: Uuid,
    pub profile: String,
    pub status: Status,
}

pub(super) fn owner(set: &Path) -> Option<Uuid> {
    Uuid::parse_str(&fs::read_to_string(set.join("session")).ok()?).ok()
}

impl RecoverySession {
    pub fn start(directory: &Path, original_root: &Path) -> Result<Self> {
        let id = Uuid::new_v4();
        let path = directory.join("sessions").join(id.to_string()).join("lock");
        check_destination(&path, original_root)?;
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        check_destination(&path, original_root)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        lock.try_lock().map_err(|e| e.to_string())?;
        Ok(Self {
            directory: directory.to_owned(),
            protected: original_root.to_owned(),
            id,
            _lock: lock,
        })
    }

    fn session_path(&self, id: Uuid) -> PathBuf {
        self.directory.join("sessions").join(id.to_string())
    }

    pub fn finish(&self) -> Result<()> {
        atomic_write(
            &self.session_path(self.id).join("clean"),
            b"1",
            &self.protected,
        )
    }

    pub fn snapshot(&self, store: &Store, document: &Document) -> Result<PathBuf> {
        store.write_recovery_snapshot(document, Some(self.id))
    }

    pub fn remember_project(&self, directory: &Path) -> Result<()> {
        let bytes = encoded(&directory.canonicalize().map_err(|e| e.to_string())?)?;
        atomic_write(
            &self.directory.join("projects").join(hash(&bytes)),
            &bytes,
            &self.protected,
        )
    }

    fn decision(&self, set: &Path, kind: &str) -> PathBuf {
        let path = set.canonicalize().unwrap_or_else(|_| set.to_owned());
        self.directory
            .join(kind)
            .join(hash(path.as_os_str().as_encoded_bytes()))
    }

    pub fn dismiss(&self, set: &Path) -> Result<()> {
        atomic_write(&self.decision(set, "dismissed"), b"1", &self.protected)
    }

    pub fn resolve_saved(&self, store: &Store, document: &Document) -> Result<()> {
        let files = Store::files(document)?;
        if !Self::published(store, &files) {
            return Ok(());
        }
        let root = store
            .directory
            .join(".rockport/recovery")
            .join(document.project.id.to_string());
        self.resolve_matching(Store::recovery_candidates(&root)?, &files)
    }

    pub fn resolve_saved_copy(
        &self,
        store: &Store,
        published: &Document,
        source: &Document,
        workspace_data: &Path,
    ) -> Result<()> {
        let files = Store::files(published)?;
        let mut expected = source.clone();
        expected.project.id = published.project.id;
        if Store::files(&expected)? != files || !Self::published(store, &files) {
            return Ok(());
        }
        let candidates = self
            .discover(workspace_data)
            .into_iter()
            .filter(|snapshot| snapshot.project == source.project.id)
            .map(|snapshot| snapshot.path);
        self.resolve_matching(candidates, &Store::files(source)?)
    }

    fn published(store: &Store, files: &[(String, Vec<u8>)]) -> bool {
        // Check actual published bytes as well as the save report. Unchanged
        // files may have been modified outside the editor since it opened.
        files.iter().all(|(relative, bytes)| {
            store.saved.get(relative) == Some(bytes)
                && read(&store.directory.join(relative))
                    .is_ok_and(|disk| store.disk_hashes.get(relative) == Some(&hash(&disk)))
        })
    }

    fn resolve_matching(
        &self,
        sets: impl IntoIterator<Item = PathBuf>,
        files: &[(String, Vec<u8>)],
    ) -> Result<()> {
        for set in sets {
            let Ok(snapshot) = Store::recover(&set) else {
                continue;
            };
            if Store::files(&snapshot)? == files {
                atomic_write(&self.decision(&set, "saved"), b"1", &self.protected)?;
            }
        }
        Ok(())
    }

    pub fn status(&self, set: &Path) -> Status {
        if self.decision(set, "saved").is_file() {
            return Status::Saved;
        }
        if self.decision(set, "dismissed").is_file() {
            return Status::Dismissed;
        }
        let Some(id) = owner(set) else {
            return Status::Legacy;
        };
        let directory = self.session_path(id);
        let Ok(lock) = File::open(directory.join("lock")) else {
            return Status::Legacy;
        };
        if id == self.id {
            return Status::Active;
        }
        // Shared read locks work with a read-only handle on Windows.
        match lock.try_lock_shared() {
            Ok(()) => match fs::read(directory.join("clean")) {
                Ok(marker) if marker == b"1" => Status::Clean,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Status::Interrupted,
                _ => Status::Legacy,
            },
            Err(std::fs::TryLockError::WouldBlock) => Status::Active,
            Err(_) => Status::Legacy,
        }
    }

    pub fn discover(&self, workspace_data: &Path) -> Vec<Snapshot> {
        fn children(path: &Path) -> impl Iterator<Item = PathBuf> {
            fs::read_dir(path)
                .into_iter()
                .flatten()
                .filter_map(|entry| entry.ok().map(|e| e.path()))
        }
        let projects = children(&self.directory.join("projects"))
            .filter_map(|path| decode::<PathBuf>(&read(&path).ok()?).ok());
        let roots: std::collections::BTreeSet<_> = projects
            .chain(children(&workspace_data.join("unsaved")))
            .chain(children(workspace_data))
            .filter_map(|path| path.canonicalize().ok())
            .collect();
        let mut snapshots = Vec::new();
        for root in roots {
            for project in children(&root.join(".rockport/recovery")) {
                for path in Store::recovery_candidates(&project).unwrap_or_default() {
                    if let Ok(document) = Store::recover(&path) {
                        snapshots.push(Snapshot {
                            project: document.project.id,
                            profile: document.project.world_profile,
                            status: self.status(&path),
                            path,
                        });
                    }
                }
            }
        }
        snapshots.sort_by(|a, b| b.path.file_name().cmp(&a.path.file_name()));
        snapshots
    }
}
