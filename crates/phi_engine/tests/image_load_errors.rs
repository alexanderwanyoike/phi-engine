//! A script sees a missing image of an effect and of a material until a good save. The browser
//! test `tests/web/imageLoadErrors.spec.ts` runs the same fixture and expects the same report.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Name};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const FRAME: f32 = 1.0 / 60.0;
const IMAGE: &str = "assets/images/spark.png";
const ASSETS: [&str; 2] = [
    "assets/effects/sparks.vfx",
    "assets/materials/night-sky.mat",
];
/// The sky shader of the shader fixture. The browser test reads its compiled form from the web
/// build of that fixture, because a browser on Standard reads only compiled shaders.
const SHADER: &str = "assets/sky.wesl";
const RED: &[u8] = include_bytes!("fixtures/asset_reload/red.png");

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/image_load_errors")
}

fn read(path: &str) -> String {
    fs::read_to_string(fixture().join(path)).unwrap()
}

/// The fixture game, with its asset files in `reader` and no image file.
fn start(reader: &MemoryReader) -> App {
    for path in ASSETS {
        reader.insert(path, read(path).into_bytes()).unwrap();
    }
    let shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/web/fixtures/shaders");
    let shader = fs::read(shaders.join(SHADER)).unwrap();
    reader.insert(SHADER, shader).unwrap();
    LoadedProject::from_sources(
        &read("phi.toml"),
        BTreeMap::from([("scenes/main.scn".to_owned(), read("scenes/main.scn"))]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(fixture().join("scripts/index.ts")),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader.clone()))
    .unwrap()
}

/// The reports of the script, from the first to the last.
fn reports(app: &App) -> Vec<Value> {
    let mut reports: Vec<_> = app
        .world
        .query::<Name>()
        .into_iter()
        .filter_map(|(entity, name)| Some((entity.to_u64(), name.0.strip_prefix("errors ")?)))
        .collect();
    reports.sort_unstable_by_key(|(id, _)| *id);
    reports
        .into_iter()
        .map(|(_, report)| serde_json::from_str(report).unwrap())
        .collect()
}

fn step_until(app: &mut App, description: &str, ready: impl Fn(&[Value]) -> bool) {
    for _ in 0..600 {
        if ready(&reports(app)) {
            return;
        }
        app.step_frames(1, FRAME);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.first_error(), None);
    }
    panic!("{description}: {:?}", reports(app));
}

#[test]
fn a_script_sees_the_missing_image_of_an_effect_and_a_material_until_a_good_save() {
    let reader = MemoryReader::default();
    let mut app = start(&reader);
    let failed: Value = serde_json::from_str(&read("failed-report.json")).unwrap();
    step_until(
        &mut app,
        "the script did not report the missing image",
        |reports| reports.last() == Some(&failed),
    );

    reader.insert(IMAGE, RED.to_vec()).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(AssetPath::new(IMAGE).unwrap().file());
    let ready = json!({ "particles": null, "material": { "state": "ready" } });
    step_until(
        &mut app,
        "the good save did not clear the errors",
        |reports| reports.last() == Some(&ready),
    );
}
