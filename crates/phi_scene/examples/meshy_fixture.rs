#[path = "../tests/meshy_fixture/mod.rs"]
mod meshy_fixture;

use std::path::PathBuf;

use meshy_fixture::Cells;

/// `meshy_fixture <output.glb> [--small]`. `--small` writes a model that an example can keep in git.
fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "give the output GLB path")
    })?);
    let cells = match args.next() {
        None => Cells::default(),
        Some(flag) if flag == "--small" => Cells { ring: 48, tube: 24 },
        Some(flag) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("unknown option {}", flag.to_string_lossy()),
            ))
        }
    };
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, meshy_fixture::glb(cells))
}
