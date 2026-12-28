//! Puts the icon inside the Windows executable, and marks the build with the code it came from.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=assets/icon.ico");
    embed_resource::compile("assets/expansion.rc", embed_resource::NONE).manifest_optional()?;

    // Everything a model depends on, engine included. `view/cache.rs` tells builds apart by it.
    let mut files = vec!["Cargo.lock".into(), "assets/moorings.txt".into()];
    list(Path::new("src"), &mut files)?;
    files.sort();
    let mut hash = DefaultHasher::new();
    for file in &files {
        (file, std::fs::read(file)?).hash(&mut hash);
    }
    for watched in ["src", "Cargo.lock", "assets/moorings.txt"] {
        println!("cargo::rerun-if-changed={watched}");
    }
    println!("cargo::rustc-env=EXPANSION_BUILD={:016x}", hash.finish());
    Ok(())
}

fn list(folder: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            list(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}
