//! Painted textures kept on disk, so only the first launch has to paint them. Losing the
//! files costs a few seconds and nothing else.

use super::textures::{assembled, repeating};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Changes with the code that paints, so a file never outlives its recipe.
static RECIPE: LazyLock<blake3::Hash> = LazyLock::new(|| {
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
    let found = std::fs::read(&path).ok().and_then(|file| open(&file));
    if let Some(images) = found.and_then(|images| images.try_into().ok()) {
        return images;
    }
    let images = paint();
    if let Err(error) = save(&path, &images) {
        warn!("{name} not kept, it will be painted again: {error}");
    }
    images
}

fn save(path: &Path, images: &[Image]) -> io::Result<()> {
    let Some(body) = pack(images) else {
        return Err(io::ErrorKind::Unsupported.into());
    };
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    // Two games may be opening at once, and neither should read half a file.
    let draft = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(
        &draft,
        [RECIPE.as_bytes(), blake3::hash(&body).as_bytes(), &*body].concat(),
    )?;
    std::fs::rename(draft, path)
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

/// `None` for a file that is damaged or was painted by another version.
fn open(file: &[u8]) -> Option<Vec<Image>> {
    let (recipe, rest) = file.split_at_checked(HASH)?;
    let (hash, mut body) = rest.split_at_checked(HASH)?;
    if recipe != RECIPE.as_bytes() || hash != blake3::hash(body).as_bytes() {
        return None;
    }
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
}
