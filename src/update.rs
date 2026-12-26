//! Keeps the game current: asks for the latest release, checks who signed it, and swaps the
//! executable for the new one.

use iroh::{PublicKey, SecretKey, Signature};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

const RELEASES: &str = "https://github.com/pedrohaveloso/expansion-releases/releases";
/// Points a rehearsal at another server. Harmless in the wrong hands: the signature decides.
const REHEARSAL: &str = "EXPANSION_RELEASES";
/// Version the game was restarted for, so a bad release cannot restart it for ever.
const RESTARTED: &str = "EXPANSION_RESTARTED";
/// Only the holder of the matching secret key can publish.
const SIGNER: [u8; 32] = [
    240, 28, 39, 246, 47, 181, 98, 121, 107, 43, 19, 159, 141, 125, 4, 15, 37, 198, 88, 127, 172,
    70, 109, 244, 92, 114, 215, 84, 226, 175, 231, 0,
];
/// What the release is and what it contains, signed.
pub const MANIFEST: &str = "update.bin";
const MANIFEST_LIMIT: u64 = 64 * 1024;
const PLATFORM: &str = std::env::consts::OS;
const ATTEMPTS: usize = 3;

/// Only builds from `scripts/publish.sh` update themselves: one made for testing must not be
/// replaced by what is published.
pub fn is_wanted() -> bool {
    option_env!("EXPANSION_OFFICIAL").is_some() || std::env::var_os(REHEARSAL).is_some()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version(pub u32, pub u32, pub u32);

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

impl std::str::FromStr for Version {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let mut parts = text.split('.').map(str::parse);
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch)), None) => {
                Ok(Self(major, minor, patch))
            }
            _ => Err(()),
        }
    }
}

pub fn current_version() -> Version {
    env!("CARGO_PKG_VERSION")
        .parse()
        .unwrap_or(Version(0, 0, 0))
}

/// One compressed executable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    /// As in `std::env::consts::OS`.
    pub platform: String,
    pub file: String,
    pub size: u64,
    pub hash: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: Version,
    pub packages: Vec<Package>,
}

impl Release {
    /// Signature first, then the release itself.
    pub fn sign(&self, key: &SecretKey) -> Option<Vec<u8>> {
        let body = postcard::to_allocvec(self).ok()?;
        let mut sealed = key.sign(&body).to_bytes().to_vec();
        sealed.extend(body);
        Some(sealed)
    }

    fn open(sealed: &[u8], signer: &PublicKey) -> Option<Self> {
        let (signature, body) = sealed.split_first_chunk()?;
        signer
            .verify(body, &Signature::from_bytes(signature))
            .ok()?;
        postcard::from_bytes(body).ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The download stopped half way.
    Interrupted,
    /// What arrived is not what the author signed.
    Tampered,
    /// The folder of the game does not accept the new file.
    ReadOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Checking,
    /// Nothing newer, or nobody to ask.
    Settled,
    Downloading {
        version: Version,
        done: u64,
        total: u64,
    },
    Installing,
    /// The new version is in place, waiting for a restart.
    Installed(Version),
    Failed(Fault),
}

/// An update under way in a thread of its own.
pub struct Updater {
    stage: Arc<Mutex<Stage>>,
    executable: Option<PathBuf>,
}

impl Updater {
    pub fn start() -> Self {
        // Asked before anything moves: afterwards the system answers with the old file.
        let executable = std::env::current_exe().ok();
        let stage = Arc::new(Mutex::new(Stage::Checking));
        let updater = Self {
            stage: stage.clone(),
            executable: executable.clone(),
        };
        let Some(executable) = executable else {
            updater.tell(Stage::Settled);
            return updater;
        };
        let source = Source {
            address: std::env::var(REHEARSAL).unwrap_or_else(|_| RELEASES.into()),
            signer: SIGNER,
            current: current_version(),
            already: std::env::var(RESTARTED)
                .ok()
                .and_then(|version| version.parse().ok()),
        };
        std::thread::spawn(move || {
            sweep(&executable);
            let tell = |news| *stage.lock().unwrap_or_else(PoisonError::into_inner) = news;
            let end = source.update(&executable, &tell);
            tell(end);
        });
        updater
    }

    pub fn stage(&self) -> Stage {
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, stage: Stage) {
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner) = stage;
    }

    /// Opens the new version with the same arguments. The caller then closes this one.
    ///
    /// # Errors
    /// When the system refuses to start it.
    pub fn restart(&self, version: Version) -> io::Result<()> {
        let executable = self.executable.as_ref().ok_or(io::ErrorKind::NotFound)?;
        std::process::Command::new(executable)
            .args(std::env::args_os().skip(1))
            .env(RESTARTED, version.to_string())
            .spawn()
            .map(drop)
    }
}

/// Where releases come from and what this game already is.
struct Source {
    address: String,
    signer: [u8; 32],
    current: Version,
    already: Option<Version>,
}

impl Source {
    fn update(&self, executable: &Path, tell: &impl Fn(Stage)) -> Stage {
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return Stage::Settled;
        };
        install_cryptography();
        let Ok(client) = reqwest::Client::builder()
            .user_agent("expansion")
            .connect_timeout(Duration::from_secs(5))
            .read_timeout(Duration::from_secs(12))
            .build()
        else {
            return Stage::Settled;
        };
        let Some((release, package)) = runtime.block_on(self.look(&client)) else {
            return Stage::Settled;
        };
        let version = release.version;
        let address = format!("{}/download/v{version}/{}", self.address, package.file);
        let mut packed = None;
        for _ in 0..ATTEMPTS {
            let progress = |done| {
                tell(Stage::Downloading {
                    version,
                    done,
                    total: package.size,
                });
            };
            progress(0);
            packed = runtime.block_on(fetch(&client, &address, package.size, &progress));
            if packed.is_some() {
                break;
            }
        }
        let Some(packed) = packed else {
            return Stage::Failed(Fault::Interrupted);
        };
        if blake3::hash(&packed) != package.hash {
            return Stage::Failed(Fault::Tampered);
        }
        tell(Stage::Installing);
        let Some(fresh) = unpack(&packed) else {
            return Stage::Failed(Fault::Tampered);
        };
        match install(&fresh, executable) {
            Ok(()) => Stage::Installed(version),
            Err(_) => Stage::Failed(Fault::ReadOnly),
        }
    }

    /// The release to move to, if there is one.
    async fn look(&self, client: &reqwest::Client) -> Option<(Release, Package)> {
        let address = format!("{}/latest/download/{MANIFEST}", self.address);
        let sealed = tokio::time::timeout(
            Duration::from_secs(8),
            fetch(client, &address, MANIFEST_LIMIT, &|_| {}),
        )
        .await
        .ok()??;
        let signer = PublicKey::from_bytes(&self.signer).ok()?;
        let release = Release::open(&sealed, &signer)?;
        if release.version <= self.current || self.already == Some(release.version) {
            return None;
        }
        let package = release
            .packages
            .iter()
            .find(|package| package.platform == PLATFORM)?
            .clone();
        Some((release, package))
    }
}

#[expect(
    deprecated,
    reason = "ring is what iroh already brings; the alternative needs a C build for Windows"
)]
fn install_cryptography() {
    // Fails only when the network code already installed one.
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
}

async fn fetch(
    client: &reqwest::Client,
    address: &str,
    limit: u64,
    progress: &impl Fn(u64),
) -> Option<Vec<u8>> {
    let mut response = client
        .get(address)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        bytes.extend_from_slice(&chunk);
        let done = bytes.len() as u64;
        if done > limit {
            return None;
        }
        progress(done);
    }
    Some(bytes)
}

fn unpack(packed: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    ruzstd::decoding::StreamingDecoder::new(packed)
        .ok()?
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

fn beside(executable: &Path, suffix: &str) -> PathBuf {
    let mut name = executable.file_name().map_or_default(OsString::from);
    name.push(suffix);
    executable.with_file_name(name)
}

/// Windows does not let a running program be overwritten, but lets it be renamed.
fn install(fresh: &[u8], executable: &Path) -> io::Result<()> {
    let (new, old) = (beside(executable, ".new"), beside(executable, ".old"));
    std::fs::write(&new, fresh)?;
    std::fs::set_permissions(&new, std::fs::metadata(executable)?.permissions())?;
    std::fs::rename(executable, &old)?;
    std::fs::rename(&new, executable).inspect_err(|_| {
        // Whatever happens, the game must still be there tomorrow.
        std::fs::rename(&old, executable).ok();
    })
}

/// Removes what the last update left. The previous game may still be closing.
fn sweep(executable: &Path) {
    std::fs::remove_file(beside(executable, ".new")).ok();
    let old = beside(executable, ".old");
    for _ in 0..20 {
        if !old.exists() || std::fs::remove_file(&old).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    /// Serves files by the end of their address, until the test ends.
    fn serve(files: Vec<(String, Vec<u8>)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bound");
        let address = format!("http://{}", listener.local_addr().expect("address"));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.expect("accepted");
                let mut reader = BufReader::new(stream.try_clone().expect("cloned"));
                let mut request = String::new();
                reader.read_line(&mut request).expect("request");
                let mut header = String::new();
                while reader.read_line(&mut header).expect("header") > 2 {
                    header.clear();
                }
                let path = request.split(' ').nth(1).unwrap_or_default();
                let found = files.iter().find(|(name, _)| path.ends_with(name));
                let (status, body) =
                    found.map_or(("404 Not Found", &[][..]), |(_, body)| ("200 OK", body));
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(head.as_bytes()).expect("head");
                stream.write_all(body).ok();
            }
        });
        address
    }

    fn key() -> SecretKey {
        SecretKey::from_bytes(&[7; 32])
    }

    fn pack(content: &[u8]) -> Vec<u8> {
        ruzstd::encoding::compress_to_vec(content, ruzstd::encoding::CompressionLevel::Fastest)
    }

    fn release(version: Version, packed: &[u8]) -> Release {
        Release {
            version,
            packages: vec![Package {
                platform: PLATFORM.into(),
                file: "game.zst".into(),
                size: packed.len() as u64,
                hash: *blake3::hash(packed).as_bytes(),
            }],
        }
    }

    /// Runs an update against a server with this manifest and package; returns how it ended
    /// and what the executable became.
    fn attempt(name: &str, manifest: Vec<u8>, packed: Vec<u8>) -> (Stage, Vec<u8>) {
        let folder =
            std::env::temp_dir().join(format!("expansion-update-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("folder");
        let executable = folder.join("game");
        std::fs::write(&executable, b"old game").expect("written");
        let source = Source {
            address: serve(vec![
                (MANIFEST.into(), manifest),
                ("v1.3.0/game.zst".into(), packed),
            ]),
            signer: *key().public().as_bytes(),
            current: Version(1, 2, 0),
            already: None,
        };
        let end = source.update(&executable, &|_| {});
        let left = std::fs::read(&executable).expect("still there");
        std::fs::remove_dir_all(folder).expect("cleaned");
        (end, left)
    }

    #[test]
    fn a_newer_release_replaces_the_game() {
        let packed = pack(b"new game");
        let manifest = release(Version(1, 3, 0), &packed)
            .sign(&key())
            .expect("signed");
        let (end, left) = attempt("newer", manifest, packed);
        assert_eq!(end, Stage::Installed(Version(1, 3, 0)));
        assert_eq!(left, b"new game");
    }

    #[test]
    fn the_same_or_an_older_release_changes_nothing() {
        for version in [Version(1, 2, 0), Version(1, 1, 9)] {
            let packed = pack(b"other game");
            let manifest = release(version, &packed).sign(&key()).expect("signed");
            let (end, left) = attempt("same", manifest, packed);
            assert_eq!((end, &left[..]), (Stage::Settled, &b"old game"[..]));
        }
    }

    #[test]
    fn nobody_else_can_publish() {
        let packed = pack(b"evil game");
        let stranger = SecretKey::from_bytes(&[8; 32]);
        let manifest = release(Version(1, 3, 0), &packed)
            .sign(&stranger)
            .expect("signed");
        let (end, left) = attempt("stranger", manifest, packed);
        assert_eq!((end, &left[..]), (Stage::Settled, &b"old game"[..]));
    }

    #[test]
    fn a_swapped_package_is_refused() {
        let (good, evil) = (pack(b"good game"), pack(b"evil game"));
        assert_eq!(good.len(), evil.len());
        let manifest = release(Version(1, 3, 0), &good)
            .sign(&key())
            .expect("signed");
        let (end, left) = attempt("swapped", manifest, evil);
        assert_eq!(end, Stage::Failed(Fault::Tampered));
        assert_eq!(left, b"old game");
    }

    #[test]
    fn a_missing_package_or_a_garbled_manifest_leaves_the_game_alone() {
        let packed = pack(b"new game");
        let mut nowhere = release(Version(1, 3, 0), &packed);
        nowhere.packages[0].file = "gone.zst".into();
        let (end, left) = attempt("gone", nowhere.sign(&key()).expect("signed"), packed);
        assert_eq!(end, Stage::Failed(Fault::Interrupted));
        assert_eq!(left, b"old game");
        for garbage in [vec![], vec![1; 10], vec![0; 400]] {
            let (end, left) = attempt("garbage", garbage, Vec::new());
            assert_eq!((end, &left[..]), (Stage::Settled, &b"old game"[..]));
        }
    }

    #[test]
    fn versions_compare_by_number() {
        let read = |text: &str| text.parse::<Version>();
        assert!(read("0.10.0") > read("0.9.9"));
        assert_eq!(read("1.2"), Err(()));
        assert_eq!(read("1.2.3.4"), Err(()));
        assert_ne!(current_version(), Version(0, 0, 0));
    }

    #[test]
    fn the_real_signer_is_a_valid_key() {
        assert!(PublicKey::from_bytes(&SIGNER).is_ok());
        assert_ne!(SIGNER, [0; 32]);
    }
}
