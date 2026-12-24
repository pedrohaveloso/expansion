//! Small JSON files in the user's data directory: settings, records, campaign.

use serde::{Serialize, de::DeserializeOwned};
use std::io;
use std::path::{Path, PathBuf};

/// `~/.local/share/cold-vector` on Linux, `%APPDATA%\cold-vector` on Windows.
fn directory() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"));
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(home)
    };
    base.map(|base| base.join("cold-vector"))
}

/// `None` when the file is missing or was written by an incompatible version.
pub fn load<T: DeserializeOwned>(name: &str) -> Option<T> {
    load_from(&directory()?, name)
}

pub fn save<T: Serialize>(name: &str, value: &T) -> io::Result<()> {
    let directory = directory().ok_or(io::ErrorKind::NotFound)?;
    save_to(&directory, name, value)
}

pub fn forget(name: &str) -> io::Result<()> {
    let directory = directory().ok_or(io::ErrorKind::NotFound)?;
    match std::fs::remove_file(directory.join(name)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        Ok(()) | Err(_) => Ok(()),
    }
}

fn load_from<T: DeserializeOwned>(directory: &Path, name: &str) -> Option<T> {
    let bytes = std::fs::read(directory.join(name)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn save_to<T: Serialize>(directory: &Path, name: &str, value: &T) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let path = directory.join(name);
    // Write aside and rename, so a crash never leaves half a save behind.
    let draft = path.with_extension("tmp");
    std::fs::write(&draft, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(draft, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cold-vector-test-{}-{name}", std::process::id()))
    }

    #[test]
    fn values_survive_a_round_trip() {
        let directory = scratch("round");
        save_to(&directory, "a.json", &vec![1, 2, 3]).expect("saved");
        assert_eq!(
            load_from::<Vec<i32>>(&directory, "a.json"),
            Some(vec![1, 2, 3])
        );
        assert!(!directory.join("a.tmp").exists());
        std::fs::remove_dir_all(directory).expect("cleaned");
    }

    #[test]
    fn missing_or_broken_files_read_as_nothing() {
        let directory = scratch("broken");
        assert_eq!(load_from::<u32>(&directory, "none.json"), None);
        std::fs::create_dir_all(&directory).expect("created");
        std::fs::write(directory.join("bad.json"), b"{ not json").expect("written");
        assert_eq!(load_from::<u32>(&directory, "bad.json"), None);
        std::fs::remove_dir_all(directory).expect("cleaned");
    }
}
