//! Small JSON files in the user's data directory: settings, records, career, campaign.

use bevy::log::warn;
use serde::{Serialize, de::DeserializeOwned};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

/// `~/.local/share/expansion` on Linux, `%APPDATA%\expansion` on Windows.
fn directory() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"));
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(home)
    };
    base.map(|base| base.join("expansion"))
}

/// `None` when there is no such file or it cannot be read. What cannot be read is set aside,
/// so the next save does not write over it.
pub fn load<T: DeserializeOwned>(name: &str) -> Option<T> {
    load_if(name, |_| true)
}

/// Like `load`, for values that may be well written and still make no sense.
pub fn load_if<T: DeserializeOwned>(name: &str, usable: impl Fn(&T) -> bool) -> Option<T> {
    load_from(&directory()?, name, usable)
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

/// Contents of a file as they are, or `None` when there is no such file to read.
pub fn load_bytes(name: &str) -> Option<Vec<u8>> {
    std::fs::read(directory()?.join(name)).ok()
}

/// An empty file to be written little by little.
pub fn create(name: &str) -> io::Result<File> {
    let directory = directory().ok_or(io::ErrorKind::NotFound)?;
    std::fs::create_dir_all(&directory)?;
    File::create(directory.join(name))
}

/// The end of a file that is already there.
pub fn open_end(name: &str) -> io::Result<File> {
    let directory = directory().ok_or(io::ErrorKind::NotFound)?;
    File::options().append(true).open(directory.join(name))
}

fn load_from<T: DeserializeOwned>(
    directory: &Path,
    name: &str,
    usable: impl Fn(&T) -> bool,
) -> Option<T> {
    let path = directory.join(name);
    let value = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).ok().filter(usable),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(_) => None,
    };
    if value.is_none() {
        match set_aside(&path) {
            Ok(kept) => warn!("{name} not understood, kept as {}", kept.display()),
            Err(error) => warn!("{name} not understood nor kept: {error}"),
        }
    }
    value
}

/// Moves a file to the first free name of the kind `career.old-1.json`.
fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let mut number = 1;
    let kept = loop {
        let candidate = path.with_extension(format!("old-{number}.json"));
        if !candidate.try_exists()? {
            break candidate;
        }
        number += 1;
    };
    std::fs::rename(path, &kept)?;
    Ok(kept)
}

fn save_to<T: Serialize>(directory: &Path, name: &str, value: &T) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let path = directory.join(name);
    // Write aside and rename, so a crash never leaves half a save behind.
    let draft = path.with_extension("tmp");
    std::fs::write(&draft, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(draft, path)
}

/// Files written by every published version, in `tests/saves`, that must still load.
#[cfg(test)]
pub mod published {
    use serde::{Serialize, de::DeserializeOwned};
    use serde_json::Value;
    use std::path::Path;

    /// Writes a file for `tests/saves`, only where `EXPANSION_SAMPLES` says: running every
    /// ignored test must not touch the saves of whoever is at the computer.
    pub fn write<T: Serialize>(name: &str, sample: &T) {
        if let Some(folder) = std::env::var_os("EXPANSION_SAMPLES") {
            super::save_to(Path::new(&folder), name, sample).expect("saved");
        }
    }

    /// The version and the text of each file with this name.
    pub fn saves(name: &str) -> Vec<(String, String)> {
        let found = saves_since(name, "");
        assert!(!found.is_empty(), "no published {name}");
        found
    }

    /// The same for a file that no version up to `before` had. Until the next one is
    /// published there is nothing to read; from then on, there has to be.
    pub fn saves_since(name: &str, before: &str) -> Vec<(String, String)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/saves");
        let (mut found, mut newer) = (Vec::new(), false);
        for entry in std::fs::read_dir(root).expect("published saves") {
            let folder = entry.expect("entry").path();
            let version = folder.file_name().expect("version").to_string_lossy();
            newer |= !before.is_empty() && *version > *before;
            // Not every version had every file.
            if let Ok(text) = std::fs::read_to_string(folder.join(name)) {
                found.push((version.into_owned(), text));
            }
        }
        assert!(!newer || !found.is_empty(), "no published {name}");
        found
    }

    /// Reads an old save and checks that nothing in it was lost on the way, except the
    /// fields `dropped` on purpose.
    pub fn read<T: Serialize + DeserializeOwned>(version: &str, text: &str, dropped: &[&str]) -> T {
        let read = serde_json::from_str::<T>(text);
        let error = read.as_ref().err();
        assert!(error.is_none(), "{version} no longer loads: {error:?}");
        let value = read.expect("loaded");
        let mut old: Value = serde_json::from_str(text).expect("json");
        if let Some(fields) = old.as_object_mut() {
            fields.retain(|field, _| !dropped.contains(&field.as_str()));
        }
        // Through text, where a short fraction looks the same whatever its precision.
        let text = serde_json::to_string(&value).expect("written");
        let new = serde_json::from_str(&text).expect("json");
        assert_eq!(lost(&old, &new, ""), Vec::<String>::new(), "{version}");
        value
    }

    /// Paths of `old` that are missing or different in `new`.
    pub fn lost(old: &Value, new: &Value, path: &str) -> Vec<String> {
        match (old, new) {
            (Value::Object(old), Value::Object(new)) => old
                .iter()
                .flat_map(|(key, value)| {
                    let path = format!("{path}.{key}");
                    new.get(key)
                        .map_or_else(|| vec![path.clone()], |new| lost(value, new, &path))
                })
                .collect(),
            (Value::Array(old), Value::Array(new)) if old.len() == new.len() => old
                .iter()
                .zip(new)
                .enumerate()
                .flat_map(|(index, (old, new))| lost(old, new, &format!("{path}[{index}]")))
                .collect(),
            (Value::Number(old), Value::Number(new)) => {
                // Text and back may change the last digit of a fraction.
                let (old, new) = (old.as_f64(), new.as_f64());
                let same = old.zip(new).is_some_and(|(old, new)| {
                    (old - new).abs() <= old.abs().max(1.0) * f64::EPSILON * 4.0
                });
                if same { vec![] } else { vec![path.into()] }
            }
            _ if old == new => vec![],
            _ => vec![path.into()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("expansion-test-{}-{name}", std::process::id()))
    }

    #[test]
    fn values_survive_a_round_trip() {
        let directory = scratch("round");
        save_to(&directory, "a.json", &vec![1, 2, 3]).expect("saved");
        assert_eq!(
            load_from::<Vec<i32>>(&directory, "a.json", |_| true),
            Some(vec![1, 2, 3])
        );
        assert!(!directory.join("a.tmp").exists());
        assert!(!directory.join("a.old-1.json").exists());
        std::fs::remove_dir_all(directory).expect("cleaned");
    }

    #[test]
    fn missing_files_read_as_nothing() {
        let directory = scratch("missing");
        assert_eq!(load_from::<u32>(&directory, "none.json", |_| true), None);
        assert!(!directory.exists());
    }

    #[test]
    fn what_cannot_be_read_outlives_the_next_save() {
        let directory = scratch("broken");
        std::fs::create_dir_all(&directory).expect("created");
        let path = directory.join("a.json");
        for (number, broken) in [(1, "{ not json"), (2, "\"another type\"")] {
            std::fs::write(&path, broken).expect("written");
            // A second reading finds nothing, and must not move anything else.
            for _ in 0..2 {
                assert_eq!(load_from::<u32>(&directory, "a.json", |_| true), None);
            }
            save_to(&directory, "a.json", &7).expect("saved");
            assert_eq!(load_from(&directory, "a.json", |_| true), Some(7));
            let kept = directory.join(format!("a.old-{number}.json"));
            assert_eq!(std::fs::read_to_string(kept).expect("kept"), broken);
        }
        std::fs::remove_dir_all(directory).expect("cleaned");
    }

    #[test]
    fn values_that_make_no_sense_are_kept_too() {
        let directory = scratch("senseless");
        save_to(&directory, "a.json", &7).expect("saved");
        assert_eq!(load_from(&directory, "a.json", |n: &u32| *n < 5), None);
        assert_eq!(
            load_from(&directory, "a.old-1.json", |_| true),
            Some(7),
            "lost"
        );
        std::fs::remove_dir_all(directory).expect("cleaned");
    }

    #[test]
    fn a_loss_is_found_wherever_it_is() {
        let old = json!({"a": 1, "b": {"c": [0.1, 2.0]}, "d": "x"});
        assert_eq!(published::lost(&old, &old, ""), Vec::<String>::new());
        let grown = json!({"a": 1, "b": {"c": [0.1, 2.0], "new": 1}, "d": "x", "new": 1});
        assert_eq!(published::lost(&old, &grown, ""), Vec::<String>::new());
        let new = json!({"b": {"c": [0.1, 2.5]}, "d": "y"});
        assert_eq!(published::lost(&old, &new, ""), [".a", ".b.c[1]", ".d"]);
        let short = json!({"a": 1, "b": {"c": [0.1]}, "d": "x"});
        assert_eq!(published::lost(&old, &short, ""), [".b.c"]);
    }
}
