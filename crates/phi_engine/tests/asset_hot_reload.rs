//! Tests the desktop project watcher with real files and asset handles.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_asset::{Asset, AssetServer, Handle};
use phi_core::App;
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_scene::Image;

const FRAME: f32 = 1.0 / 60.0;
const IMAGE: &str = "assets/images/nested/hero.png";
const RED: &[u8] = include_bytes!("fixtures/asset_reload/red.png");
const BLUE: &[u8] = include_bytes!("fixtures/asset_reload/blue.png");

fn project() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    fs::create_dir_all(path.join("scenes")).unwrap();
    fs::create_dir_all(path.join("assets/images/nested")).unwrap();
    fs::write(
        path.join(MANIFEST_FILE),
        "[project]\nname = \"Asset reload\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \"scripts/index.ts\"\n",
    )
    .unwrap();
    fs::write(
        path.join("scenes/main.scn"),
        "{\"version\":1,\"entities\":[]}",
    )
    .unwrap();
    folder
}

fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    app.step_frames(1, FRAME);
    app
}

fn server(app: &App) -> &AssetServer {
    app.world.get_resource::<AssetServer>().unwrap()
}

fn wait_for(app: &mut App, description: &str, mut ready: impl FnMut(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready(app) {
        assert!(Instant::now() < deadline, "{description}");
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn load<T: Asset>(app: &mut App, path: &str) -> Handle<T> {
    let handle = app
        .world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .load::<T>(path)
        .unwrap();
    wait_for(app, path, |app| {
        server(app).assets::<T>().get(handle).is_some()
    });
    handle
}

#[test]
fn a_png_save_raises_the_version_of_the_same_handle() {
    let project = project();
    let file = project.path().join(IMAGE);
    fs::write(&file, RED).unwrap();
    let mut app = start(project.path());
    let handle = load::<Image>(&mut app, IMAGE);
    let initial = server(&app).assets::<Image>();
    let version = initial.version(handle).unwrap();
    assert_eq!(
        &initial.get(handle).unwrap().mips().unwrap()[0][..4],
        &[240, 20, 30, 255]
    );

    fs::write(&file, BLUE).unwrap();
    wait_for(&mut app, "the saved PNG did not reload", |app| {
        server(app)
            .assets::<Image>()
            .version(handle)
            .is_some_and(|v| v > version)
    });

    let current = server(&app).assets::<Image>();
    assert_eq!(
        &current.get(handle).unwrap().mips().unwrap()[0][..4],
        &[30, 60, 230, 255]
    );
    assert_eq!(server(&app).path(handle).unwrap().to_string(), IMAGE);
}
