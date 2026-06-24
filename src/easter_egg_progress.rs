use crate::easter_egg::{EASTER_EGG_DEFINITIONS, FINAL_EGG_ID};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::{Display, Formatter};
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const PROGRESS_FILE_NAME: &str = "easter_eggs.json";
const PROGRESS_VERSION: u32 = 2;

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EasterEggProgressRecord {
    pub version: u32,
    pub discovered_ids: Vec<String>,
    #[serde(default)]
    pub final_reward_shown: bool,
}

impl Default for EasterEggProgressRecord {
    fn default() -> Self {
        Self {
            version: PROGRESS_VERSION,
            discovered_ids: Vec::new(),
            final_reward_shown: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EasterEggProgress {
    version: u32,
    discovered_regular_ids: BTreeSet<String>,
    final_reward_shown: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EasterEggProgressError {
    InvalidId(String),
    SaveFailed(String),
}

impl Display for EasterEggProgressError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId(id) => write!(f, "invalid easter egg id: {id}"),
            Self::SaveFailed(message) => write!(f, "failed to save easter egg progress: {message}"),
        }
    }
}

impl std::error::Error for EasterEggProgressError {}

#[derive(Clone, Debug)]
pub struct EasterEggProgressStore {
    path: PathBuf,
}

impl EasterEggProgressStore {
    pub fn new() -> Self {
        let path = std::env::var_os("XIAOHU_PET_CONFIG_DIR")
            .map(PathBuf::from)
            .map(|dir| dir.join(PROGRESS_FILE_NAME))
            .or_else(|| {
                ProjectDirs::from("", "", "PetApp")
                    .map(|dirs| dirs.config_dir().join(PROGRESS_FILE_NAME))
            })
            .unwrap_or_else(|| PathBuf::from(PROGRESS_FILE_NAME));
        Self { path }
    }

    #[cfg(test)]
    pub fn with_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> EasterEggProgress {
        let Ok(raw) = fs::read_to_string(&self.path) else {
            return EasterEggProgress::default();
        };

        if raw.trim().is_empty() {
            return EasterEggProgress::default();
        }

        match serde_json::from_str::<EasterEggProgressRecord>(&raw) {
            Ok(record) => EasterEggProgress::from_record(record),
            Err(error) => {
                eprintln!(
                    "easter-eggs: invalid JSON ({error}); using empty progress from {}",
                    self.path.display()
                );
                EasterEggProgress::default()
            }
        }
    }

    pub fn save(&self, progress: &EasterEggProgress) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let record = progress.to_record();
        let raw = serde_json::to_string_pretty(&record)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        write_atomic(&self.path, &raw)
    }
}

impl Default for EasterEggProgressStore {
    fn default() -> Self {
        Self::new()
    }
}

impl EasterEggProgress {
    pub fn load(store: &EasterEggProgressStore) -> Self {
        store.load()
    }

    pub fn save(&self, store: &EasterEggProgressStore) -> std::io::Result<()> {
        store.save(self)
    }

    pub fn discover(&mut self, id: &str) -> Result<bool, EasterEggProgressError> {
        let Some(regular_id) = regular_definition_ids().find(|candidate| *candidate == id) else {
            return Err(EasterEggProgressError::InvalidId(id.to_owned()));
        };
        Ok(self.discovered_regular_ids.insert(regular_id.to_owned()))
    }

    pub fn is_discovered(&self, id: &str) -> bool {
        if id == FINAL_EGG_ID {
            return self.all_regular_discovered();
        }
        regular_definition_ids().any(|candidate| candidate == id)
            && self.discovered_regular_ids.contains(id)
    }

    pub fn discovered_ids(&self) -> Vec<String> {
        regular_definition_ids()
            .filter(|id| self.discovered_regular_ids.contains(*id))
            .map(ToOwned::to_owned)
            .collect()
    }

    pub fn discovered_regular_count(&self) -> usize {
        self.discovered_regular_ids.len()
    }

    pub fn all_regular_discovered(&self) -> bool {
        self.discovered_regular_count() == EASTER_EGG_DEFINITIONS.len()
    }

    pub fn final_reward_shown(&self) -> bool {
        self.final_reward_shown
    }

    pub fn mark_final_reward_shown(&mut self) {
        self.final_reward_shown = true;
    }

    fn from_record(record: EasterEggProgressRecord) -> Self {
        let mut progress = Self {
            version: record.version.max(PROGRESS_VERSION),
            discovered_regular_ids: BTreeSet::new(),
            final_reward_shown: record.final_reward_shown,
        };
        for id in record.discovered_ids {
            let _ = progress.discover(&id);
        }
        progress
    }

    fn to_record(&self) -> EasterEggProgressRecord {
        EasterEggProgressRecord {
            version: self.version.max(PROGRESS_VERSION),
            discovered_ids: self.discovered_ids(),
            final_reward_shown: self.final_reward_shown,
        }
    }
}

fn regular_definition_ids() -> impl Iterator<Item = &'static str> {
    EASTER_EGG_DEFINITIONS
        .iter()
        .map(|definition| definition.id)
}

fn write_atomic(path: &Path, raw: &str) -> std::io::Result<()> {
    let temp_path = temp_path_for(path);
    {
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        let mut writer = BufWriter::new(file);
        writer.write_all(raw.as_bytes())?;
        writer.flush()?;
    }

    if path.exists() {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                let _ = fs::remove_file(&temp_path);
                return Err(error);
            }
        }
    }

    match fs::rename(&temp_path, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&temp_path);
            Err(error)
        }
    }
}

fn temp_path_for(path: &Path) -> PathBuf {
    let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(PROGRESS_FILE_NAME);
    path.with_file_name(format!("{file_name}.tmp-{timestamp}-{counter}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempScope {
        dir: PathBuf,
    }

    impl TempScope {
        fn new() -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("time should move forward")
                .as_nanos();
            let dir = std::env::temp_dir().join(format!("xiaohu-pet-eggs-{unique}"));
            fs::create_dir_all(&dir).expect("create temp dir");
            Self { dir }
        }

        fn path(&self) -> PathBuf {
            self.dir.join(PROGRESS_FILE_NAME)
        }
    }

    impl Drop for TempScope {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn record_all_regular_in_reverse(progress: &mut EasterEggProgress) {
        for definition in EASTER_EGG_DEFINITIONS.iter().rev() {
            progress.discover(definition.id).expect("valid id");
        }
    }

    #[test]
    fn missing_progress_file_loads_empty() {
        let scope = TempScope::new();
        let store = EasterEggProgressStore::with_path(scope.path());

        let progress = store.load();

        assert_eq!(progress.discovered_regular_count(), 0);
        assert!(progress.discovered_ids().is_empty());
        assert!(!progress.is_discovered(FINAL_EGG_ID));
    }

    #[test]
    fn first_discover_returns_true() {
        let mut progress = EasterEggProgress::default();

        assert!(progress.discover(EASTER_EGG_DEFINITIONS[0].id).unwrap());
    }

    #[test]
    fn repeated_discover_returns_false() {
        let mut progress = EasterEggProgress::default();

        assert!(progress.discover(EASTER_EGG_DEFINITIONS[0].id).unwrap());
        assert!(!progress.discover(EASTER_EGG_DEFINITIONS[0].id).unwrap());
    }

    #[test]
    fn save_and_reload_preserves_records() {
        let scope = TempScope::new();
        let store = EasterEggProgressStore::with_path(scope.path());
        let mut progress = EasterEggProgress::default();
        progress.discover(EASTER_EGG_DEFINITIONS[0].id).unwrap();
        progress.discover(EASTER_EGG_DEFINITIONS[3].id).unwrap();

        store.save(&progress).unwrap();
        let loaded = store.load();

        assert_eq!(loaded.discovered_ids(), progress.discovered_ids());
        assert_eq!(loaded.discovered_regular_count(), 2);
        assert!(!loaded.is_discovered(FINAL_EGG_ID));
    }

    #[test]
    fn invalid_id_is_not_saved() {
        let scope = TempScope::new();
        let store = EasterEggProgressStore::with_path(scope.path());
        let mut progress = EasterEggProgress::default();

        assert!(matches!(
            progress.discover("not-a-real-egg"),
            Err(EasterEggProgressError::InvalidId(_))
        ));
        store.save(&progress).unwrap();

        let loaded = store.load();
        assert!(loaded.discovered_ids().is_empty());
    }

    #[test]
    fn unknown_old_id_does_not_crash() {
        let scope = TempScope::new();
        let store = EasterEggProgressStore::with_path(scope.path());
        fs::write(
            store.path(),
            r#"{
  "version": 1,
  "discovered_ids": ["legacy_unknown_id", "hover_ear"]
}"#,
        )
        .unwrap();

        let loaded = store.load();
        assert_eq!(
            loaded.discovered_ids(),
            vec![EASTER_EGG_DEFINITIONS[0].id.to_owned()]
        );
    }

    #[test]
    fn final_egg_stays_locked_until_all_regular_eggs_are_discovered() {
        let mut progress = EasterEggProgress::default();

        for definition in EASTER_EGG_DEFINITIONS.iter().take(10) {
            progress.discover(definition.id).unwrap();
        }

        assert_eq!(progress.discovered_regular_count(), 10);
        assert!(!progress.all_regular_discovered());
        assert!(!progress.is_discovered(FINAL_EGG_ID));

        progress.discover(EASTER_EGG_DEFINITIONS[10].id).unwrap();
        assert_eq!(progress.discovered_regular_count(), 11);
        assert!(progress.all_regular_discovered());
        assert!(progress.is_discovered(FINAL_EGG_ID));
    }

    #[test]
    fn discovered_count_is_correct() {
        let mut progress = EasterEggProgress::default();
        progress.discover(EASTER_EGG_DEFINITIONS[0].id).unwrap();
        progress.discover(EASTER_EGG_DEFINITIONS[4].id).unwrap();

        assert_eq!(progress.discovered_regular_count(), 2);
    }

    #[test]
    fn save_order_is_stable() {
        let scope = TempScope::new();
        let store = EasterEggProgressStore::with_path(scope.path());

        let mut forward = EasterEggProgress::default();
        for definition in EASTER_EGG_DEFINITIONS {
            forward.discover(definition.id).unwrap();
        }
        store.save(&forward).unwrap();
        let forward_raw = fs::read_to_string(store.path()).unwrap();

        let mut reverse = EasterEggProgress::default();
        record_all_regular_in_reverse(&mut reverse);
        store.save(&reverse).unwrap();
        let reverse_raw = fs::read_to_string(store.path()).unwrap();

        assert_eq!(forward_raw, reverse_raw);
    }
}
