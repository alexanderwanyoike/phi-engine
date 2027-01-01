//! A project folder whose saved files change the running game, drawn without a window.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_core::App;
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_render::FrameDesc;
use phi_render_wgpu::HeadlessRenderer;
use serde_json::Value;

pub const FRAME: f32 = 1.0 / 60.0;
pub const SIZE: u32 = 32;

pub fn project(scene: &Value, files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    let manifest = "[project]\nname = \"Reload\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \"scripts/index.js\"\n";
    let scene = scene.to_string();
    let project_files = [
        (MANIFEST_FILE, manifest.as_bytes()),
        ("scenes/main.scn", scene.as_bytes()),
    ];
    for (file, bytes) in project_files.iter().chain(files) {
        let file = path.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }
    folder
}

pub fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    app.step_frames(1, FRAME);
    app
}

/// Saves `bytes` to `file` as an editor does: a new file that replaces the old one.
pub fn save(file: &Path, bytes: &[u8]) {
    let temporary = file.with_extension("new");
    fs::write(&temporary, bytes).unwrap();
    fs::rename(temporary, file).unwrap();
}

/// The colour in the middle row of the next frame, at each pixel column of `columns`.
pub fn colours<const N: usize>(
    renderer: &mut HeadlessRenderer,
    app: &App,
    columns: [u32; N],
) -> [[u8; 3]; N] {
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let pixels = renderer.render_to_rgba8(frame, None).unwrap();
    columns.map(|column| {
        let offset = ((SIZE / 2 * SIZE + column) * 4) as usize;
        pixels[offset..offset + 3].try_into().unwrap()
    })
}

/// Steps the game until `ready` is true for the drawn colours and the renderer. The file watch
/// sends its events from another thread, and a debug build composes the shaders slowly, so the
/// test waits for 20 seconds at most.
pub fn wait_for_colours<const N: usize>(
    app: &mut App,
    renderer: &mut HeadlessRenderer,
    columns: [u32; N],
    description: &str,
    ready: impl Fn([[u8; 3]; N], &HeadlessRenderer) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let colours = colours(renderer, app, columns);
        if ready(colours, renderer) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "{description}: {colours:?} {:?}",
            renderer.material_states()
        );
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}
