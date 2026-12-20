#[path = "../tests/meshy_fixture/mod.rs"]
mod meshy_fixture;

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "give the output GLB path")
    })?;
    std::fs::write(path, meshy_fixture::glb(meshy_fixture::Cells::default()))
}
