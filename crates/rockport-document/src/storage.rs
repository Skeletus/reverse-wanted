//! Per-file atomic persistence; manifest publication follows new layer creation.
use crate::*;
use serde::de::{self, DeserializeOwned, MapAccess, SeqAccess, Visitor};
use sha2::{Digest, Sha256};
use std::{
    fmt,
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub mod recovery;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn encoded(value: &impl Serialize) -> Result<Vec<u8>> {
    serde_json::to_vec_pretty(value).map_err(|e| e.to_string())
}
fn read(path: &Path) -> Result<Vec<u8>> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 32 * 1024 * 1024 {
        return Err("document exceeds 32 MiB".into());
    }
    fs::read(path).map_err(|e| e.to_string())
}

// Validate duplicate keys recursively before serde's normal struct/map parsing.
struct Unique;
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct Check;
        impl<'de> Visitor<'de> for Check {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("JSON with unique keys")
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Unique, A::Error> {
                let mut keys = HashSet::new();
                while let Some(key) = map.next_key::<String>()? {
                    if !keys.insert(key) {
                        return Err(de::Error::custom("duplicate JSON key"));
                    }
                    map.next_value::<Unique>()?;
                }
                Ok(Unique)
            }
            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> std::result::Result<Unique, A::Error> {
                while seq.next_element::<Unique>()?.is_some() {}
                Ok(Unique)
            }
            fn visit_bool<E: de::Error>(self, _: bool) -> std::result::Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_i64<E: de::Error>(self, _: i64) -> std::result::Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_u64<E: de::Error>(self, _: u64) -> std::result::Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_f64<E: de::Error>(self, _: f64) -> std::result::Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_str<E: de::Error>(self, _: &str) -> std::result::Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_unit<E: de::Error>(self) -> std::result::Result<Unique, E> {
                Ok(Unique)
            }
        }
        deserializer.deserialize_any(Check)
    }
}
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice::<Unique>(bytes).map_err(|e| e.to_string())?;
    serde_json::from_slice(bytes).map_err(|e| e.to_string())
}

/// Read saved content without acquiring a writer lock or creating any files.
/// A changed manifest during the read is rejected; no implicit merge is attempted.
pub fn read_project(directory: &Path) -> Result<Document> {
    let root = directory.canonicalize().map_err(|e| e.to_string())?;
    let manifest = read(&root.join(PROJECT_FILE))?;
    let project: ProjectDocument = decode(&manifest)?;
    let mut layers = BTreeMap::new();
    for reference in &project.layers {
        if reference.path != format!("layers/{}.layer.json", reference.id) {
            return Err("invalid layer path".into());
        }
        let path = root
            .join(&reference.path)
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if !contained(&path, &root) {
            return Err("layer resolves outside project".into());
        }
        if layers
            .insert(reference.id, decode(&read(&path)?)?)
            .is_some()
        {
            return Err("duplicate layer identity".into());
        }
    }
    if read(&root.join(PROJECT_FILE))? != manifest {
        return Err("project changed while being read; retry".into());
    }
    let document = Document { project, layers };
    document.validate()?;
    Ok(document)
}

fn contained(path: &Path, root: &Path) -> bool {
    let path = path.to_string_lossy().replace('/', "\\").to_lowercase();
    let root = root.to_string_lossy().replace('/', "\\").to_lowercase();
    path == root || path.starts_with(&(root + "\\"))
}
pub fn check_destination(path: &Path, protected: &Path) -> Result<()> {
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("parent traversal is not allowed".into());
    }
    let root = protected
        .canonicalize()
        .map_err(|e| format!("original root: {e}"))?;
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(path)
    };
    let existing = absolute
        .ancestors()
        .find(|p| p.exists())
        .ok_or("no existing destination ancestor")?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if contained(&existing, &root) {
        return Err("writing into original installation is forbidden".into());
    }
    Ok(())
}
fn atomic_write(path: &Path, bytes: &[u8], protected: &Path) -> Result<()> {
    check_destination(path, protected)?;
    let parent = path.parent().ok_or("missing parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    check_destination(path, protected)?;
    let temp = parent.join(format!(".rockport-{}.tmp", Uuid::new_v4()));
    let result = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        file.write_all(bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&temp, path).map_err(|e| format!("atomic replacement failed: {e}"))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub struct Store {
    pub directory: PathBuf,
    protected: PathBuf,
    disk_hashes: BTreeMap<String, String>,
    saved: BTreeMap<String, Vec<u8>>,
    _lock: File,
}
#[derive(Default, Debug)]
pub struct SaveReport {
    pub saved: Vec<String>,
    pub failed: Vec<(String, String)>,
}
impl Store {
    pub fn create(directory: &Path, original_root: &Path) -> Result<Self> {
        check_destination(directory, original_root)?;
        fs::create_dir_all(directory).map_err(|e| e.to_string())?;
        check_destination(directory, original_root)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join(".rockport.lock"))
            .map_err(|e| e.to_string())?;
        lock.try_lock()
            .map_err(|e| format!("project is already open for writing: {e}"))?;
        Ok(Self {
            directory: directory.to_owned(),
            protected: original_root.to_owned(),
            disk_hashes: BTreeMap::new(),
            saved: BTreeMap::new(),
            _lock: lock,
        })
    }
    pub fn open(directory: &Path, original_root: &Path) -> Result<(Self, Document)> {
        let mut store = Self::create(directory, original_root)?;
        let bytes = read(&directory.join(PROJECT_FILE))?;
        let project: ProjectDocument = decode(&bytes)?;
        if project.version != VERSION {
            return Err("unsupported project schema; no writes performed".into());
        }
        let mut layers = BTreeMap::new();
        for reference in &project.layers {
            if reference.path != format!("layers/{}.layer.json", reference.id) {
                return Err("invalid layer path".into());
            }
            let path = directory.join(&reference.path);
            let resolved = path.canonicalize().map_err(|e| e.to_string())?;
            if !contained(
                &resolved,
                &directory.canonicalize().map_err(|e| e.to_string())?,
            ) {
                return Err("layer resolves outside project".into());
            }
            let bytes = read(&path)?;
            let layer: LayerDocument = decode(&bytes)?;
            store
                .disk_hashes
                .insert(reference.path.clone(), hash(&bytes));
            store.saved.insert(reference.path.clone(), encoded(&layer)?);
            if layers.insert(reference.id, layer).is_some() {
                return Err("duplicate layer identity".into());
            }
        }
        store.disk_hashes.insert(PROJECT_FILE.into(), hash(&bytes));
        store.saved.insert(PROJECT_FILE.into(), encoded(&project)?);
        let document = Document { project, layers };
        document.validate()?;
        Ok((store, document))
    }
    fn files(document: &Document) -> Result<Vec<(String, Vec<u8>)>> {
        document.validate()?;
        let mut files = Vec::new();
        for reference in &document.project.layers {
            files.push((
                reference.path.clone(),
                encoded(&document.layers[&reference.id])?,
            ));
        }
        files.push((PROJECT_FILE.into(), encoded(&document.project)?));
        Ok(files)
    }
    pub fn dirty_files(&self, document: &Document) -> Result<Vec<String>> {
        Ok(Self::files(document)?
            .into_iter()
            .filter(|(path, bytes)| self.saved.get(path) != Some(bytes))
            .map(|(path, _)| path)
            .collect())
    }
    /// Recovery is unsaved even if its contents happen to equal the official files.
    pub fn mark_recovered(&mut self) {
        self.saved.clear();
    }
    /// Export a validated schema-v1 copy, preserving identity. Older/newer schemas
    /// require a registered explicit migration; they are never guessed here.
    pub fn migration_copy(source: &Path, destination: &Path, original_root: &Path) -> Result<()> {
        if destination.exists() {
            return Err("migration destination must not exist".into());
        }
        let (_source, document) = Self::open(source, original_root)?;
        let parent = destination.parent().ok_or("destination parent absent")?;
        check_destination(destination, original_root)?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let temporary = parent.join(format!(".rockport-migration-{}", Uuid::new_v4()));
        let mut target = Self::create(&temporary, original_root)?;
        let report = target.save_all(&document)?;
        if !report.failed.is_empty() {
            return Err(format!("migration copy incomplete: {:?}", report.failed));
        }
        drop(target);
        let (verified, copy) = Self::open(&temporary, original_root)?;
        if copy.bytes() != document.bytes() {
            return Err("migration copy validation failed".into());
        }
        drop(verified);
        fs::rename(&temporary, destination).map_err(|e| e.to_string())
    }
    pub fn external_changes(&self) -> Vec<String> {
        self.disk_hashes
            .iter()
            .filter(|(path, expected)| {
                fs::read(self.directory.join(path))
                    .ok()
                    .map(|b| hash(&b))
                    .as_ref()
                    != Some(*expected)
            })
            .map(|(p, _)| p.clone())
            .collect()
    }
    /// Explicit overwrite acceptance applies only to the content observed now.
    pub fn accept_external_revision(&mut self, path: &str) -> Result<()> {
        if !self.disk_hashes.contains_key(path) {
            return Err("untracked path".into());
        }
        let bytes = read(&self.directory.join(path))?;
        self.disk_hashes.insert(path.into(), hash(&bytes));
        Ok(())
    }
    pub fn save_all(&mut self, document: &Document) -> Result<SaveReport> {
        let mut report = SaveReport::default();
        let mut new_layer_failed = false;
        for (relative, bytes) in Self::files(document)? {
            if self.saved.get(&relative) == Some(&bytes) {
                continue;
            }
            if relative == PROJECT_FILE && new_layer_failed {
                report.failed.push((
                    relative,
                    "manifest not published: a referenced layer failed to save".into(),
                ));
                continue;
            }
            let path = self.directory.join(&relative);
            let result = (|| {
                match (self.disk_hashes.get(&relative), fs::read(&path)) {
                    (Some(expected), Ok(existing)) if hash(&existing) == *expected => {}
                    (None, Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
                    _ => {
                        return Err(
                            "external modification; Reload, Save As or confirm Overwrite".into(),
                        )
                    }
                }
                atomic_write(&path, &bytes, &self.protected)
            })();
            match result {
                Ok(()) => {
                    self.disk_hashes.insert(relative.clone(), hash(&bytes));
                    self.saved.insert(relative.clone(), bytes);
                    report.saved.push(relative);
                }
                Err(error) => {
                    if relative != PROJECT_FILE && !self.disk_hashes.contains_key(&relative) {
                        new_layer_failed = true;
                    }
                    report.failed.push((relative, error));
                }
            }
        }
        Ok(report)
    }
    pub fn save_as(
        directory: &Path,
        original_root: &Path,
        document: &Document,
    ) -> Result<(Self, Document)> {
        if directory.exists() {
            return Err("Save As destination already exists".into());
        }
        let mut copy = document.clone();
        copy.project.id = Uuid::new_v4();
        let mut store = Self::create(directory, original_root)?;
        let report = store.save_all(&copy)?;
        if !report.failed.is_empty() {
            return Err(format!("Save As incomplete: {:?}", report.failed));
        }
        Ok((store, copy))
    }
    pub fn recovery_snapshot(&self, document: &Document) -> Result<PathBuf> {
        self.write_recovery_snapshot(document, None)
    }

    fn write_recovery_snapshot(
        &self,
        document: &Document,
        session: Option<Uuid>,
    ) -> Result<PathBuf> {
        document.validate()?;
        let recovery = self
            .directory
            .join(".rockport/recovery")
            .join(document.project.id.to_string());
        check_destination(&recovery, &self.protected)?;
        fs::create_dir_all(&recovery).map_err(|e| e.to_string())?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_millis();
        let temporary = recovery.join(format!(".pending-{}", Uuid::new_v4()));
        fs::create_dir(&temporary).map_err(|e| e.to_string())?;
        let mut hashes = BTreeMap::new();
        for (relative, bytes) in Self::files(document)? {
            atomic_write(&temporary.join(&relative), &bytes, &self.protected)?;
            hashes.insert(relative, hash(&bytes));
        }
        atomic_write(
            &temporary.join("complete.json"),
            &encoded(&hashes)?,
            &self.protected,
        )?;
        if let Some(session) = session {
            atomic_write(
                &temporary.join("session"),
                session.to_string().as_bytes(),
                &self.protected,
            )?;
        }
        let complete = recovery.join(format!("{stamp:020}-{}", Uuid::new_v4()));
        fs::rename(&temporary, &complete).map_err(|e| e.to_string())?;
        let mut sets = Self::recovery_candidates(&recovery)?;
        // Session-aware snapshots have their own budget so migration never
        // prunes legacy data. Older callers retain their original limit.
        sets.retain(|set| {
            recovery::owner(set).is_some() == session.is_some() && Self::recover(set).is_ok()
        });
        for old in sets
            .iter()
            .filter(|set| **set != complete)
            .take(sets.len().saturating_sub(10))
        {
            let resolved = old.canonicalize().map_err(|e| e.to_string())?;
            if contained(
                &resolved,
                &recovery.canonicalize().map_err(|e| e.to_string())?,
            ) {
                fs::remove_dir_all(old).map_err(|e| e.to_string())?;
            }
        }
        Ok(complete)
    }
    pub fn recovery_sets(root: &Path) -> Result<Vec<PathBuf>> {
        let mut sets = Self::recovery_candidates(root)?;
        sets.retain(|path| Self::recover(path).is_ok());
        Ok(sets)
    }

    fn recovery_candidates(root: &Path) -> Result<Vec<PathBuf>> {
        if !root.exists() {
            return Ok(Vec::new());
        }
        let mut sets = Vec::new();
        for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
            {
                continue;
            }
            sets.push(path);
        }
        sets.sort();
        Ok(sets)
    }
    /// Returns data only. Does not mark any official document as saved.
    pub fn recover(set: &Path) -> Result<Document> {
        let hashes: BTreeMap<String, String> = decode(&read(&set.join("complete.json"))?)?;
        let project_bytes = read(&set.join(PROJECT_FILE))?;
        if hashes.get(PROJECT_FILE) != Some(&hash(&project_bytes)) {
            return Err("recovery manifest hash mismatch".into());
        }
        let project: ProjectDocument = decode(&project_bytes)?;
        let mut layers = BTreeMap::new();
        for reference in &project.layers {
            if reference.path != format!("layers/{}.layer.json", reference.id) {
                return Err("invalid recovery layer path".into());
            }
            let bytes = read(&set.join(&reference.path))?;
            if hashes.get(&reference.path) != Some(&hash(&bytes)) {
                return Err("incomplete recovery set".into());
            }
            layers.insert(reference.id, decode(&bytes)?);
        }
        let document = Document { project, layers };
        document.validate()?;
        Ok(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture {
        root: PathBuf,
        original: PathBuf,
        project: PathBuf,
    }
    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("rockport-test-{}", Uuid::new_v4()));
            let original = root.join("original");
            fs::create_dir_all(&original).unwrap();
            Self {
                project: root.join("project"),
                original,
                root,
            }
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    #[test]
    fn runtime_reader_coexists_with_editor_lock_without_writes() {
        let fixture = Fixture::new();
        let mut store = Store::create(&fixture.project, &fixture.original).unwrap();
        let mut document = Document::default();
        document.add_layer("Saved layer");
        store.save_all(&document).unwrap();
        assert_eq!(
            read_project(&fixture.project).unwrap().bytes(),
            document.bytes()
        );
        let absent = fixture.root.join("absent");
        assert!(read_project(&absent).is_err());
        assert!(!absent.exists());
    }
    #[test]
    fn duplicate_keys_are_rejected_even_inside_opaque_payloads() {
        assert!(decode::<Value>(br#"{"a":{"b":1,"b":2}}"#).is_err());
    }
    #[test]
    fn save_conflicts_and_partial_manifest_publication() {
        let f = Fixture::new();
        let mut store = Store::create(&f.project, &f.original).unwrap();
        let mut doc = Document::default();
        doc.add_layer("A");
        assert!(store.save_all(&doc).unwrap().failed.is_empty());
        assert!(store.dirty_files(&doc).unwrap().is_empty());
        let official = fs::read(f.project.join(PROJECT_FILE)).unwrap();
        let id = doc.add_layer("B");
        fs::create_dir(f.project.join(format!("layers/{id}.layer.json"))).unwrap();
        let report = store.save_all(&doc).unwrap();
        assert_eq!(report.failed.len(), 2);
        assert_eq!(fs::read(f.project.join(PROJECT_FILE)).unwrap(), official);
        doc.project.world_profile = "changed".into();
        fs::write(f.project.join(PROJECT_FILE), b"external").unwrap();
        assert_eq!(store.external_changes(), vec![PROJECT_FILE]);
        assert!(!store.save_all(&doc).unwrap().failed.is_empty());
    }
    #[test]
    fn recovery_sets_are_complete_bounded_and_never_overwrite_official() {
        let f = Fixture::new();
        let mut store = Store::create(&f.project, &f.original).unwrap();
        let mut doc = Document::default();
        doc.add_layer("A");
        store.save_all(&doc).unwrap();
        let official = fs::read(f.project.join(PROJECT_FILE)).unwrap();
        let mut last = PathBuf::new();
        for index in 0..12 {
            doc.project.world_profile = format!("profile-{index}");
            last = store.recovery_snapshot(&doc).unwrap();
        }
        assert_eq!(
            Store::recovery_sets(last.parent().unwrap()).unwrap().len(),
            10
        );
        assert_eq!(Store::recover(&last).unwrap().bytes(), doc.bytes());
        assert_eq!(fs::read(f.project.join(PROJECT_FILE)).unwrap(), official);
        assert!(!store.dirty_files(&doc).unwrap().is_empty());
    }

    #[test]
    fn recovery_decisions_survive_restart_and_preserve_legacy_and_official_files() {
        use recovery::{RecoverySession, Status};

        let f = Fixture::new();
        let state = f.root.join("recovery-state");
        let untitled = f.root.join("unsaved/old");
        let legacy_store = Store::create(&untitled, &f.original).unwrap();
        let mut doc = Document::default();
        let layer = doc.add_layer("A");
        let mut entity = Entity::new("Future entity");
        let mut component = Component::new(serde_json::json!({"nested": [1, null]}));
        component.version = 99;
        entity
            .components
            .insert("future.component".into(), component);
        doc.layers.get_mut(&layer).unwrap().entities.push(entity);
        let legacy = legacy_store
            .recovery_snapshot(&doc)
            .unwrap()
            .canonicalize()
            .unwrap();
        let original_snapshot = fs::read(legacy.join(PROJECT_FILE)).unwrap();
        let mut store = Store::create(&f.project, &f.original).unwrap();
        assert!(store.save_all(&doc).unwrap().failed.is_empty());
        let official = fs::read(f.project.join(PROJECT_FILE)).unwrap();

        let first = RecoverySession::start(&state, &f.original).unwrap();
        first.remember_project(&store.directory).unwrap();
        first.finish().unwrap(); // A clean session with no recovery work.
        assert_eq!(first.discover(&f.root).len(), 1);
        drop(first);

        let writer = RecoverySession::start(&state, &f.original).unwrap();
        doc.add_layer("Unsaved");
        let clean = writer.snapshot(&store, &doc).unwrap();
        let observer = RecoverySession::start(&state, &f.original).unwrap();
        assert_eq!(observer.status(&clean), Status::Active);
        writer.finish().unwrap();
        drop(writer);
        assert_eq!(observer.status(&clean), Status::Clean);

        let interrupted = RecoverySession::start(&state, &f.original).unwrap();
        let pending = interrupted.snapshot(&store, &doc).unwrap();
        drop(interrupted);
        assert_eq!(observer.status(&pending), Status::Interrupted);
        observer.dismiss(&pending).unwrap();
        drop(observer);

        let restarted = RecoverySession::start(&state, &f.original).unwrap();
        assert_eq!(restarted.status(&pending), Status::Dismissed);
        let snapshots = restarted.discover(&f.root);
        assert!(snapshots
            .iter()
            .any(|s| s.path == legacy && s.status == Status::Legacy));
        assert!(snapshots.iter().any(|s| s.status == Status::Dismissed));
        assert_eq!(Store::recover(&pending).unwrap().bytes(), doc.bytes());
        assert_eq!(fs::read(f.project.join(PROJECT_FILE)).unwrap(), official);

        for _ in 0..12 {
            restarted.snapshot(&legacy_store, &doc).unwrap();
        }
        assert_eq!(
            Store::recovery_sets(legacy.parent().unwrap())
                .unwrap()
                .len(),
            11
        );
        assert_eq!(
            fs::read(legacy.join(PROJECT_FILE)).unwrap(),
            original_snapshot
        );
    }

    #[test]
    fn recovery_resolution_requires_the_full_saved_revision() {
        use recovery::{RecoverySession, Status};

        let f = Fixture::new();
        let state = f.root.join("recovery-state");
        let writer = RecoverySession::start(&state, &f.original).unwrap();
        let mut store = Store::create(&f.project, &f.original).unwrap();
        writer.remember_project(&store.directory).unwrap();
        let mut doc = Document::default();
        let first_layer = doc.add_layer("Older revision");
        let older = writer.snapshot(&store, &doc).unwrap();
        assert!(store.save_all(&doc).unwrap().failed.is_empty());
        doc.layers.get_mut(&first_layer).unwrap().name = "Revised layer".into();
        let added = doc.add_layer("New revision");
        let pending = writer.snapshot(&store, &doc).unwrap();
        drop(writer);

        let session = RecoverySession::start(&state, &f.original).unwrap();
        let conflict = f.project.join(format!("layers/{added}.layer.json"));
        fs::create_dir(&conflict).unwrap();
        let report = store.save_all(&doc).unwrap();
        assert_eq!(report.saved.len(), 1);
        assert_eq!(report.failed.len(), 2);
        session.resolve_saved(&store, &doc).unwrap();
        assert_eq!(session.status(&pending), Status::Interrupted);
        fs::remove_dir(&conflict).unwrap();
        assert!(store.save_all(&doc).unwrap().failed.is_empty());
        session.resolve_saved(&store, &doc).unwrap();
        assert_eq!(session.status(&pending), Status::Saved);
        assert_eq!(session.status(&older), Status::Interrupted);

        let (copy_store, copy) = Store::save_as(
            &f.root.join("copy"),
            &f.original,
            &Store::recover(&older).unwrap(),
        )
        .unwrap();
        session
            .resolve_saved_copy(
                &copy_store,
                &copy,
                &Store::recover(&older).unwrap(),
                &f.root,
            )
            .unwrap();
        assert_eq!(session.status(&older), Status::Saved);
    }

    #[test]
    fn recovery_detects_a_terminated_process_but_ignores_a_live_one() {
        use recovery::{RecoverySession, Status};
        use std::{
            process::Command,
            thread,
            time::{Duration, Instant},
        };

        const CHILD_ROOT: &str = "ROCKPORT_RECOVERY_TEST_CHILD_ROOT";
        if let Some(root) = std::env::var_os(CHILD_ROOT).map(PathBuf::from) {
            let original = root.join("original");
            let store = Store::create(&root.join("project"), &original).unwrap();
            let session = RecoverySession::start(&root.join("recovery-state"), &original).unwrap();
            let mut doc = Document::default();
            doc.add_layer("Recover me");
            let snapshot = session.snapshot(&store, &doc).unwrap();
            atomic_write(&root.join("ready"), &encoded(&snapshot).unwrap(), &original).unwrap();
            // The parent terminates this process without releasing the lock
            // through Rust or recording a clean shutdown.
            thread::sleep(Duration::from_secs(30));
            return;
        }

        let f = Fixture::new();
        let observer = RecoverySession::start(&f.root.join("recovery-state"), &f.original).unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "storage::tests::recovery_detects_a_terminated_process_but_ignores_a_live_one",
            ])
            .env(CHILD_ROOT, &f.root)
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let ready = f.root.join("ready");
        while !ready.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let observed = read(&ready)
            .and_then(|bytes| decode::<PathBuf>(&bytes))
            .map(|path| (observer.status(&path), path));
        let terminated = child.kill();
        child.wait().unwrap();
        let (active, path) = observed.unwrap();
        terminated.unwrap();
        assert_eq!(active, Status::Active);
        assert_eq!(observer.status(&path), Status::Interrupted);
        assert!(Store::recover(&path).is_ok());
    }
    #[test]
    fn original_installation_is_protected_and_writer_lock_exclusive() {
        let f = Fixture::new();
        assert!(Store::create(&f.original.join("project"), &f.original).is_err());
        let _store = Store::create(&f.project, &f.original).unwrap();
        assert!(Store::create(&f.project, &f.original).is_err());
    }
    #[test]
    fn windows_replacement_roundtrip_and_unknown_data() {
        let f = Fixture::new();
        let mut store = Store::create(&f.project, &f.original).unwrap();
        let mut doc = Document::default();
        let id = doc.add_layer("Before");
        doc.project.extra.insert(
            "future".into(),
            serde_json::from_str("{ \"huge\":123456789012345678901234567890 }").unwrap(),
        );
        store.save_all(&doc).unwrap();
        doc.layers.get_mut(&id).unwrap().name = "After".into();
        assert!(store.save_all(&doc).unwrap().failed.is_empty());
        drop(store);
        let (_, loaded) = Store::open(&f.project, &f.original).unwrap();
        assert_eq!(loaded.bytes(), doc.bytes());
    }
}
