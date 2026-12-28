//! What takes long to make, kept on disk: painted textures and finished models. Losing the
//! files costs a few seconds and nothing else.

use super::textures::{assembled, repeating};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use serde::{Serialize, de::DeserializeOwned};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

/// Most the folder may take, bytes. The models left unused for longest go first.
const LIMIT: u64 = 1_000_000_000;

/// Changes with the code that paints, so a texture never outlives its recipe.
static PAINTERS: LazyLock<blake3::Hash> = LazyLock::new(|| {
    let mut hash = blake3::Hasher::new();
    for source in [
        include_str!("textures.rs"),
        include_str!("noise.rs"),
        include_str!("blocks.rs"),
        include_str!("cache.rs"),
    ] {
        hash.update(source.as_bytes());
    }
    hash.finalize()
});

/// A model depends on too much of the game to say what, so it is only good for the very same
/// code. `build.rs` tells one from another.
static BUILD: LazyLock<blake3::Hash> =
    LazyLock::new(|| blake3::hash(env!("EXPANSION_BUILD").as_bytes()));

/// Bytes of each hash at the start of a file: the recipe, and what follows both.
const HASH: usize = blake3::OUT_LEN;

/// `~/.cache/expansion` on Linux, `%LOCALAPPDATA%\expansion\cache` on Windows.
fn directory() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).map(PathBuf::from);
    if cfg!(windows) {
        from("LOCALAPPDATA").map(|base| base.join("expansion/cache"))
    } else {
        from("XDG_CACHE_HOME")
            .or_else(|| from("HOME").map(|home| home.join(".cache")))
            .map(|base| base.join("expansion"))
    }
}

/// The images kept under this name, or freshly painted ones, which are then kept.
pub fn kept<const N: usize>(name: &str, paint: impl FnOnce() -> [Image; N]) -> [Image; N] {
    let Some(directory) = directory() else {
        return paint();
    };
    kept_in(&directory, name, paint)
}

fn kept_in<const N: usize>(
    directory: &Path,
    name: &str,
    paint: impl FnOnce() -> [Image; N],
) -> [Image; N] {
    let path = directory.join(name).with_extension("tex");
    let found = read(&path, &PAINTERS, open);
    if let Some(images) = found.and_then(|images| images.try_into().ok()) {
        return images;
    }
    let images = paint();
    keep(&path, &PAINTERS, pack(&images));
    images
}

/// The model kept under this name by this same build, or a new one, which is then kept.
pub fn model<T: Serialize + DeserializeOwned>(name: &str, make: impl FnOnce() -> T) -> T {
    let Some(directory) = directory() else {
        return make();
    };
    model_in(&directory, name, LIMIT, make)
}

fn model_in<T: Serialize + DeserializeOwned>(
    directory: &Path,
    name: &str,
    limit: u64,
    make: impl FnOnce() -> T,
) -> T {
    let path = models(directory).join(name).with_extension("mesh");
    if let Some(model) = read(&path, &BUILD, |body| postcard::from_bytes(body).ok()) {
        // Says when it was last of use, which is what `trim` goes by.
        let touched = std::fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::now()));
        if let Err(error) = touched {
            warn!("{name} may be thrown away too soon: {error}");
        }
        return model;
    }
    let model = make();
    keep(&path, &BUILD, postcard::to_allocvec(&model).ok());
    if let Err(error) = trim(directory, limit) {
        warn!("cache not trimmed: {error}");
    }
    model
}

fn models(directory: &Path) -> PathBuf {
    directory.join("models")
}

/// `None` for a file that is missing, damaged or made by another recipe.
fn read<T>(path: &Path, recipe: &blake3::Hash, open: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
    let file = std::fs::read(path).ok()?;
    let (made_by, rest) = file.split_at_checked(HASH)?;
    let (hash, body) = rest.split_at_checked(HASH)?;
    if made_by != recipe.as_bytes() || hash != blake3::hash(body).as_bytes() {
        return None;
    }
    open(body)
}

fn keep(path: &Path, recipe: &blake3::Hash, body: Option<Vec<u8>>) {
    let saved = body
        .ok_or_else(|| io::ErrorKind::Unsupported.into())
        .and_then(|body| save(path, recipe, &body));
    if let Err(error) = saved {
        warn!(
            "{} not kept, it will be made again: {error}",
            path.display()
        );
    }
}

fn save(path: &Path, recipe: &blake3::Hash, body: &[u8]) -> io::Result<()> {
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    // Two games may be opening at once, and neither should read half a file.
    let draft = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(
        &draft,
        [recipe.as_bytes(), blake3::hash(body).as_bytes(), body].concat(),
    )?;
    std::fs::rename(draft, path)
}

/// Path, size and when it was last of use.
type Kept = (PathBuf, u64, SystemTime);

/// Files of the cache in a folder. Anything else
/// somebody put there is left alone.
fn files(folder: &Path) -> io::Result<Vec<Kept>> {
    let entries = match std::fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        let ours = path
            .extension()
            .is_some_and(|kind| ["tex", "mesh", "tmp"].iter().any(|own| kind == *own));
        // Another game may have just thrown it away.
        if ours && let Ok(about) = path.metadata() {
            files.push((path, about.len(), about.modified()?));
        }
    }
    Ok(files)
}

/// Textures and models alike.
fn everything(directory: &Path) -> io::Result<Vec<Kept>> {
    let mut all = files(directory)?;
    all.extend(files(&models(directory))?);
    Ok(all)
}

/// Bytes on disk.
fn size_of(directory: &Path) -> io::Result<u64> {
    Ok(everything(directory)?.iter().map(|(_, size, _)| size).sum())
}

/// Throws models away, the longest unused first, until everything fits.
fn trim(directory: &Path, limit: u64) -> io::Result<()> {
    // Models are finished on several threads.
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock();
    let mut total = size_of(directory)?;
    if total <= limit {
        return Ok(());
    }
    let mut models = files(&models(directory))?;
    models.sort_by_key(|(_, _, used)| *used);
    for (path, size, _) in models {
        if total <= limit {
            break;
        }
        remove(&path)?;
        total -= size;
    }
    Ok(())
}

/// Throws away the models of other versions of the game, which nobody will read again.
pub fn retire() {
    if let Some(Err(error)) = directory().map(|directory| retire_in(&directory)) {
        warn!("models of other versions still on disk: {error}");
    }
}

fn retire_in(directory: &Path) -> io::Result<()> {
    for (path, ..) in files(&models(directory))? {
        let mut made_by = [0; HASH];
        let read = std::fs::File::open(&path).and_then(|mut file| file.read_exact(&mut made_by));
        if read.is_err() || made_by != *BUILD.as_bytes() {
            remove(&path)?;
        }
    }
    Ok(())
}

fn remove(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        Ok(()) | Err(_) => Ok(()),
    }
}

fn clear_in(directory: &Path) -> io::Result<()> {
    for (path, ..) in everything(directory)? {
        remove(&path)?;
    }
    Ok(())
}

/// Bytes the cache takes on disk.
pub fn size() -> u64 {
    directory()
        .and_then(|directory| size_of(&directory).ok())
        .unwrap_or_default()
}

/// Throws everything away. What is in use stays in memory.
pub fn clear() -> io::Result<()> {
    directory().map_or(Ok(()), |directory| clear_in(&directory))
}

/// Formats the painters use, by the number written in the file.
const FORMATS: [TextureFormat; 5] = [
    TextureFormat::Bc1RgbaUnormSrgb,
    TextureFormat::Bc1RgbaUnorm,
    TextureFormat::Bc5RgUnorm,
    TextureFormat::Rgba8UnormSrgb,
    TextureFormat::Rgba8Unorm,
];

fn pack(images: &[Image]) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    for image in images {
        let data = image.data.as_ref()?;
        let shape = &image.texture_descriptor;
        let format = FORMATS.iter().position(|format| *format == shape.format)?;
        for number in [
            shape.size.width,
            shape.size.height,
            shape.mip_level_count,
            format as u32,
            u32::from(image.sampler == repeating()),
            data.len() as u32,
        ] {
            body.extend(number.to_le_bytes());
        }
        body.extend(data);
    }
    Some(body)
}

fn open(mut body: &[u8]) -> Option<Vec<Image>> {
    let mut images = Vec::new();
    while !body.is_empty() {
        let mut numbers = [0u32; 6];
        for number in &mut numbers {
            let (bytes, rest) = body.split_first_chunk()?;
            (*number, body) = (u32::from_le_bytes(*bytes), rest);
        }
        let [width, height, levels, format, repeats, size] = numbers.map(|number| number as usize);
        let (data, rest) = body.split_at_checked(size)?;
        body = rest;
        let format = *FORMATS.get(format)?;
        let mut image = assembled(data.to_vec(), width, height, levels as u32, format);
        if repeats == 1 {
            image.sampler = repeating();
        }
        images.push(image);
    }
    Some(images)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::textures::with_mips;

    fn sample(shade: u8) -> [Image; 2] {
        let mut images = [(8, 4), (16, 16)].map(|(w, h)| {
            let texels = vec![shade; w * h * 4];
            with_mips(texels, w, h, TextureFormat::Rgba8UnormSrgb)
        });
        images[1].sampler = repeating();
        images
    }

    fn folder(name: &str) -> PathBuf {
        let place = format!("expansion-cache-{name}-{}", std::process::id());
        std::env::temp_dir().join(place)
    }

    #[test]
    fn a_kept_texture_is_not_painted_again() {
        let folder = folder("again");
        let first = kept_in(&folder, "sample", || sample(90));
        let second = kept_in(&folder, "sample", || -> [Image; 2] {
            unreachable!("painted twice")
        });
        for (a, b) in first.iter().zip(&second) {
            assert_eq!(a.data, b.data);
            assert_eq!(a.texture_descriptor, b.texture_descriptor);
            assert_eq!(a.asset_usage, b.asset_usage);
            assert_eq!(a.sampler, b.sampler);
        }
        std::fs::remove_dir_all(folder).expect("cleaned");
    }

    #[test]
    fn a_damaged_or_foreign_file_is_painted_again() {
        let folder = folder("damaged");
        let path = folder.join("sample.tex");
        kept_in(&folder, "sample", || sample(90));
        let whole = std::fs::read(&path).expect("kept");
        let mut flipped = whole.clone();
        flipped[HASH * 2 + 40] ^= 1;
        let mut foreign = whole.clone();
        foreign[0] ^= 1;
        let short = whole[..whole.len() - 9].to_vec();
        for bad in [flipped, foreign, short, Vec::new()] {
            std::fs::write(&path, bad).expect("written");
            let images = kept_in(&folder, "sample", || sample(7));
            assert_eq!(images[0].data.as_ref().expect("pixels")[0], 7);
            // The good copy is back on disk.
            assert_ne!(std::fs::read(&path).expect("kept").len(), 0);
            let again = kept_in(&folder, "sample", || sample(1));
            assert_eq!(again[0].data.as_ref().expect("pixels")[0], 7);
        }
        std::fs::remove_dir_all(folder).expect("cleaned");
    }

    #[test]
    fn a_folder_that_cannot_be_written_only_means_painting() {
        let file = folder("blocked");
        std::fs::write(&file, "not a folder").expect("written");
        let images = kept_in(&file, "sample", || sample(33));
        assert_eq!(images[1].data.as_ref().expect("pixels")[0], 33);
        std::fs::remove_file(file).expect("cleaned");
    }

    #[test]
    fn a_kept_model_is_not_made_again() {
        let folder = folder("model");
        let made = model_in(&folder, "ship", LIMIT, || vec![1.5f32, -2.0]);
        let again: Vec<f32> = model_in(&folder, "ship", LIMIT, || unreachable!("made twice"));
        assert_eq!(made, again);
        std::fs::remove_dir_all(folder).expect("cleaned");
    }

    #[test]
    fn a_damaged_model_or_one_from_another_build_is_made_again() {
        let folder = folder("foreign-model");
        let path = models(&folder).join("ship.mesh");
        model_in(&folder, "ship", LIMIT, || 7u32);
        let whole = std::fs::read(&path).expect("kept");
        for spot in [0, HASH, HASH * 2] {
            let mut bad = whole.clone();
            bad[spot] ^= 1;
            std::fs::write(&path, bad).expect("written");
            assert_eq!(model_in(&folder, "ship", LIMIT, || 9u32), 9);
        }
        std::fs::remove_dir_all(folder).expect("cleaned");
    }

    #[test]
    fn models_of_other_versions_are_thrown_away() {
        let folder = folder("retired");
        for name in ["ours", "theirs"] {
            model_in(&folder, name, LIMIT, || 7u32);
        }
        let theirs = models(&folder).join("theirs.mesh");
        let mut file = std::fs::read(&theirs).expect("kept");
        file[0] ^= 1;
        std::fs::write(&theirs, file).expect("written");
        retire_in(&folder).expect("retired");
        assert!(!theirs.exists());
        assert!(models(&folder).join("ours.mesh").exists());
        std::fs::remove_dir_all(folder).expect("cleaned");
    }

    #[test]
    fn the_models_unused_for_longest_make_room() {
        let folder = folder("room");
        kept_in(&folder, "sample", || sample(90));
        let textures = size_of(&folder).expect("measured");
        let make = |name: &str, limit| model_in(&folder, name, limit, || vec![3u8; 1_000]);
        make("first", LIMIT);
        let each = size_of(&folder).expect("measured") - textures;
        for (name, age) in [("second", 200), ("third", 100)] {
            make(name, LIMIT);
            let path = models(&folder).join(name).with_extension("mesh");
            let file = std::fs::File::options().write(true).open(path);
            let then = SystemTime::now() - std::time::Duration::from_secs(age);
            file.and_then(|f| f.set_modified(then)).expect("aged");
        }
        // Being read again makes the oldest one the newest.
        make("second", LIMIT);
        make("fourth", textures + each * 3);
        let there = |name: &str| models(&folder).join(name).with_extension("mesh").exists();
        assert!(!there("third"));
        assert!(there("first") && there("second") && there("fourth"));
        assert!(folder.join("sample.tex").exists());
        assert!(size_of(&folder).expect("measured") <= textures + each * 3);
        std::fs::remove_dir_all(folder).expect("cleaned");
    }

    #[test]
    fn clearing_takes_what_the_game_made_and_nothing_else() {
        let folder = folder("clear");
        clear_in(&folder).expect("nothing to clear");
        kept_in(&folder, "sample", || sample(90));
        model_in(&folder, "ship", LIMIT, || 7u32);
        let foreign = folder.join("notes.txt");
        std::fs::write(&foreign, "mine").expect("written");
        assert!(size_of(&folder).expect("measured") > 0);
        clear_in(&folder).expect("cleared");
        assert_eq!(size_of(&folder).expect("measured"), 0);
        assert!(foreign.exists());
        std::fs::remove_dir_all(folder).expect("cleaned");
    }
}
