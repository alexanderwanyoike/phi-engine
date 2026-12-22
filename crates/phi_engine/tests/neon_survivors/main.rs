//! Plays Neon Survivors without a window.

mod audio;
mod hits;
mod menu;

use std::path::Path;

use phi_core::App;
use phi_engine::LoadedProject;

const FRAME: f32 = 1.0 / 60.0;

fn start() -> App {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/neon_survivors");
    let mut app = LoadedProject::load(dir)
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads");
    app.startup();
    app
}
