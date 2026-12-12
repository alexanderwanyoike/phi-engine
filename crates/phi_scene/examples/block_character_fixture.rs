#[path = "../tests/gltf_fixture/block_character.rs"]
mod block_character;

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "give the output GLB path")
    })?;
    std::fs::write(path, block_character::block_character())
}
