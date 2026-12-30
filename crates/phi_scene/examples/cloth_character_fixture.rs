#[path = "../tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "give the output GLB path")
    })?;
    std::fs::write(
        path,
        cloth_character::cloth_character(cloth_character::TAIL_ROWS),
    )
}
