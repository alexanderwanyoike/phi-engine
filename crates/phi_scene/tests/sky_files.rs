use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{GameMaterial, GameMaterialLoader, MaterialKind, MaterialShaderUse, ScenePlugin};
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

#[test]
fn a_sky_material_refuses_stage_and_passes() {
    for (field, value, expected) in [
        (
            "stage",
            json!("after-tonemap"),
            "only a screen material can set stage",
        ),
        (
            "passes",
            json!([{"shader": SHADER}]),
            "only a mesh material can set passes",
        ),
    ] {
        let mut sky = sky_material();
        sky[field] = value;
        let mut app = app(reader(&sky));
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        server.load::<GameMaterial>(SKY).unwrap();
        let error = server
            .wait_ready(&[AssetPath::new(SKY).unwrap()], Duration::from_secs(2))
            .map_err(|error| error.to_string());
        let error = error.expect_err(field);
        assert!(error.contains(SKY), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn a_sky_material_does_not_name_its_shader_as_a_mesh_shader() {
    let path = AssetPath::new(SKY).unwrap();
    let uses: Vec<_> = GameMaterialLoader::shaders(sky_material().to_string().as_bytes(), &path)
        .unwrap()
        .collect();
    assert_eq!(uses.len(), 1);
    assert_eq!(uses[0].0.to_string(), SHADER);
    assert_ne!(uses[0].1, MaterialShaderUse::Mesh);
}
