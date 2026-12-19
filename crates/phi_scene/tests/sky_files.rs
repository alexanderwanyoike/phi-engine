use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{GameMaterial, MaterialKind, ScenePlugin};
use serde_json::{json, Value};

const SKY: &str = "assets/materials/space-sky.mat";
const SHADER: &str = "assets/shaders/space.wesl";
const SOURCE: &str = "fn sky(input: SkyInput) -> vec3<f32> { return vec3<f32>(0.0); }";

fn reader(sky: &Value) -> MemoryReader {
    let reader = MemoryReader::default();
    reader.insert(SKY, sky.to_string().into_bytes()).unwrap();
    reader.insert(SHADER, SOURCE.as_bytes().to_vec()).unwrap();
    reader
}

fn app(reader: MemoryReader) -> App {
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    app
}

fn sky_material() -> Value {
    json!({"kind": "sky", "shader": SHADER, "params": {"starDensity": 1.0}})
}

#[test]
fn a_sky_material_file_loads_with_the_sky_kind() {
    let mut app = app(reader(&sky_material()));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<GameMaterial>(SKY).unwrap();
    let loaded = server.wait_ready(&[AssetPath::new(SKY).unwrap()], Duration::from_secs(2));
    assert!(loaded.is_ok(), "{loaded:?}");
    let materials = server.assets::<GameMaterial>();
    let material = materials.get(handle).unwrap();
    assert_eq!(material.kind(), MaterialKind::Sky);
    assert_eq!(material.shader().path().to_string(), SHADER);
}
