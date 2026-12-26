//! Puts the icon inside the Windows executable.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=assets/icon.ico");
    embed_resource::compile("assets/expansion.rc", embed_resource::NONE).manifest_optional()?;
    Ok(())
}
