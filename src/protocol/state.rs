use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

pub const STATE_VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Downloading,
    Stopped,
    Completed,
    Failed,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TorrentState {
    pub version: u32,
    pub info_hash: String,
    pub name: String,
    pub destination: PathBuf,
    pub total_length: u64,
    pub piece_length: u64,
    pub piece_count: usize,
    pub have: String,
    pub status: Status,
    pub updated_at: String,
}

pub struct StatePaths {
    pub json: PathBuf,
    pub tmp: PathBuf,
    pub torrent: PathBuf,
    pub lock: PathBuf,
    pub sock: PathBuf,
}

impl StatePaths {
    pub fn new(state_dir: &Path, info_hash: &str) -> Self {
        let named = |suffix: &str| state_dir.join(format!("{info_hash}.{suffix}"));
        Self {
            json: named("json"),
            tmp: named("json.tmp"),
            torrent: named("torrent"),
            lock: named("lock"),
            sock: named("sock"),
        }
    }
}

pub fn save_atomic(state: &TorrentState, paths: &StatePaths) -> io::Result<()> {
    let serialised = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    let mut file = File::create(&paths.tmp)?;
    file.write_all(&serialised)?;
    file.sync_all()?;
    fs::rename(&paths.tmp, &paths.json)
}

pub fn load(path: &Path) -> Result<Option<TorrentState>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| format!("invalid state file {}: {error}", path.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "cannot read state file {}: {error}",
            path.display()
        )),
    }
}

pub fn acquire_lock(path: &Path) -> Result<File, String> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .map_err(|error| format!("cannot open lock file {}: {error}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(format!(
            "this torrent is already running (lock held on {})",
            path.display()
        )),
        Err(TryLockError::Error(error)) => Err(format!("cannot lock {}: {error}", path.display())),
    }
}

pub fn now_rfc3339() -> String {
    humantime::format_rfc3339_seconds(SystemTime::now()).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TorrentState {
        TorrentState {
            version: STATE_VERSION,
            info_hash: "ab01".to_string(),
            name: "debian.iso".to_string(),
            destination: PathBuf::from("/tmp/downloads"),
            total_length: 1_000_000,
            piece_length: 262_144,
            piece_count: 12,
            have: "8000".to_string(),
            status: Status::Downloading,
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn state_round_trips_through_json() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StatePaths::new(dir.path(), "ab01");
        save_atomic(&sample(), &paths).unwrap();
        assert_eq!(load(&paths.json).unwrap(), Some(sample()));
    }

    #[test]
    fn status_serialises_lowercase() {
        assert!(
            serde_json::to_string(&sample())
                .unwrap()
                .contains("\"status\":\"downloading\"")
        );
    }

    #[test]
    fn a_missing_state_file_is_none() {
        assert_eq!(load(Path::new("/nope/x.json")).unwrap(), None);
    }

    #[test]
    fn an_atomic_save_leaves_no_temp_file() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StatePaths::new(dir.path(), "ab01");
        save_atomic(&sample(), &paths).unwrap();
        assert!(!paths.tmp.exists());
    }

    #[test]
    fn a_leftover_temp_file_does_not_affect_load() {
        let dir = tempfile::tempdir().unwrap();
        let paths = StatePaths::new(dir.path(), "ab01");
        save_atomic(&sample(), &paths).unwrap();
        std::fs::write(&paths.tmp, b"{ half a fi").unwrap();
        assert_eq!(load(&paths.json).unwrap(), Some(sample()));
    }

    #[test]
    fn garbage_json_is_an_error_not_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.json");
        std::fs::write(&path, b"not json").unwrap();
        assert!(load(&path).is_err());
    }

    #[test]
    fn a_second_lock_on_the_same_torrent_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ab01.lock");
        let _held = acquire_lock(&path).unwrap();
        assert!(acquire_lock(&path).unwrap_err().contains("already running"));
    }

    #[test]
    fn the_lock_is_released_when_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ab01.lock");
        drop(acquire_lock(&path).unwrap());
        assert!(acquire_lock(&path).is_ok());
    }
}
