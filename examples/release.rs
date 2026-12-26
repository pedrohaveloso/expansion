//! Signs a release. Used by `scripts/publish.sh`; never shipped.
//!
//! `release key FILE` creates the secret key if it is missing and prints the public one.
//! `release sign KEY OUTPUT PLATFORM=PACKAGE...` writes the signed manifest.

use expansion::update::{Package, Release, current_version};
use iroh::SecretKey;
use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["key", file] => show_key(Path::new(file)),
        ["sign", key, output, ref packages @ ..] if !packages.is_empty() => {
            sign(Path::new(key), Path::new(output), packages)
        }
        _ => Err("usage: release key FILE | release sign KEY OUTPUT PLATFORM=PACKAGE...".into()),
    }
}

#[expect(clippy::print_stdout, reason = "command line tool")]
fn show_key(file: &Path) -> Result<(), Box<dyn Error>> {
    if !file.exists() {
        create_private(file, &SecretKey::generate().to_bytes())?;
    }
    println!("{:?}", read_key(file)?.public().as_bytes());
    Ok(())
}

#[cfg(unix)]
fn create_private(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(file)?
        .write_all(bytes)
}

#[cfg(not(unix))]
fn create_private(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(file, bytes)
}

fn read_key(file: &Path) -> Result<SecretKey, Box<dyn Error>> {
    let bytes: [u8; 32] = std::fs::read(file)?
        .try_into()
        .map_err(|_| "the key file is damaged")?;
    Ok(SecretKey::from_bytes(&bytes))
}

fn sign(key: &Path, output: &Path, packages: &[&str]) -> Result<(), Box<dyn Error>> {
    let mut release = Release {
        version: current_version(),
        packages: Vec::new(),
    };
    for package in packages {
        let (platform, path) = package.split_once('=').ok_or("expected PLATFORM=PACKAGE")?;
        let path = Path::new(path);
        let bytes = std::fs::read(path)?;
        let file = path.file_name().ok_or("the package needs a name")?;
        release.packages.push(Package {
            platform: platform.into(),
            file: file.to_string_lossy().into_owned(),
            size: bytes.len() as u64,
            hash: *blake3::hash(&bytes).as_bytes(),
        });
    }
    let sealed = release.sign(&read_key(key)?).ok_or("could not sign")?;
    std::fs::write(output, sealed)?;
    Ok(())
}
