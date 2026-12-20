//! Independently versioned, optimistic single-slot transactions.
//! Never opens a native game save, or the M8 free-roam ledger.
use super::{Book, Profile};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

const VERSION: u32 = 1;
const LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u32,
    revision: u64,
    checksum: String,
    profile: Profile,
}

fn digest(version: u32, revision: u64, profile: &Profile) -> Result<String, String> {
    let bytes = serde_json::to_vec(&(version, revision, profile)).map_err(|e| e.to_string())?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn error(e: std::io::Error) -> String {
    e.to_string()
}
fn read(path: &Path, book: &Book) -> Result<Envelope, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(error)?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    if bytes.len() as u64 > LIMIT {
        return Err("Oversized career save".into());
    }
    let env: Envelope =
        serde_json::from_slice(&bytes).map_err(|e| format!("Invalid career save ({e})"))?;
    if env.version != VERSION {
        return Err(format!("Unsupported career save version {}", env.version));
    }
    if digest(env.version, env.revision, &env.profile)? != env.checksum {
        return Err("Career save checksum failed".into());
    }
    env.profile.validate(book)?;
    Ok(env)
}

#[derive(Debug)]
pub struct Slot {
    path: PathBuf,
    previous: Option<String>,
    revision: u64,
}
impl Slot {
    pub fn new(dir: &Path, name: &str) -> Result<Self, String> {
        if !(1..=24).contains(&name.len())
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err("Use 1–24 letters, digits, dashes or underscores".into());
        }
        Ok(Self {
            path: dir.join(format!("profile-{}.json", name.to_ascii_lowercase())),
            previous: None,
            revision: 0,
        })
    }
    pub fn names(dir: &Path) -> Result<Vec<String>, String> {
        if !dir.try_exists().map_err(error)? {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for item in fs::read_dir(dir).map_err(error)? {
            let file = item.map_err(error)?.file_name();
            if let Some(name) = file
                .to_str()
                .and_then(|s| s.strip_prefix("profile-")?.strip_suffix(".json"))
            {
                if Self::new(dir, name).is_ok() {
                    names.push(name.to_owned());
                }
            }
        }
        names.sort();
        Ok(names)
    }
    pub fn load(&mut self, book: &Book) -> Result<Profile, String> {
        let env = read(&self.path, book)?;
        self.check_name(&env.profile)?;
        self.previous = Some(env.checksum);
        self.revision = env.revision;
        Ok(env.profile)
    }
    fn check_name(&self, profile: &Profile) -> Result<(), String> {
        let expected = Self::new(
            self.path.parent().ok_or("Missing slot directory")?,
            &profile.name,
        )?;
        if self.path != expected.path {
            return Err("Profile name does not match its slot".into());
        }
        Ok(())
    }
    pub fn save(&mut self, book: &Book, profile: &Profile) -> Result<(), String> {
        self.check_name(profile)?;
        profile.validate(book)?;
        let dir = self.path.parent().ok_or("Invalid profile directory")?;
        fs::create_dir_all(dir).map_err(error)?;
        let guard = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path.with_extension("lock"))
            .map_err(error)?;
        guard
            .try_lock()
            .map_err(|e| format!("Career save busy ({e})"))?;
        let current = if self.path.try_exists().map_err(error)? {
            Some(read(&self.path, book)?.checksum)
        } else {
            None
        };
        if current != self.previous {
            return Err("Profile already exists or changed on disk. Reload before saving.".into());
        }
        let revision = self
            .revision
            .checked_add(1)
            .ok_or("Save revision exhausted")?;
        let checksum = digest(VERSION, revision, profile)?;
        let data = serde_json::to_vec_pretty(&Envelope {
            version: VERSION,
            revision,
            checksum: checksum.clone(),
            profile: profile.clone(),
        })
        .map_err(|e| e.to_string())?;
        if data.len() as u64 > LIMIT {
            return Err("Career save exceeds size limit".into());
        }
        let temp = dir.join(format!(".career-{}.tmp", Uuid::new_v4()));
        let mut file = File::create_new(&temp).map_err(error)?;
        let result = (|| -> std::io::Result<()> {
            file.write_all(&data)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &self.path)
        })();
        if let Err(e) = result {
            let _ = fs::remove_file(&temp);
            return Err(error(e));
        }
        #[cfg(unix)]
        if let Ok(parent) = File::open(dir) {
            let _ = parent.sync_all();
        }
        self.previous = Some(checksum);
        self.revision = revision;
        Ok(())
    }
}
