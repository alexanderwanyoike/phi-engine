use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{GameMaterial, GameShaderSource, ScenePlugin};

const MATERIAL: &str = "assets/materials/stone.mat";
const SHADER: &str = "assets/shaders/stone.wesl";
const SOURCE: &str = "fn surface(s: SurfaceInput) -> Surface { return s.surface; }";

fn app(reader: MemoryReader) -> App {
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader));
    app.add_plugin(ScenePlugin);
    app
}

#[test]
fn material_loads_with_its_game_shader_source() {
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#).into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, SOURCE.as_bytes().to_vec()).unwrap();
    let mut app = app(reader);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let material = server.load::<GameMaterial>(MATERIAL).unwrap();
    let shader = server.load::<GameShaderSource>(SHADER).unwrap();
    server
        .wait_ready(
            &[
                AssetPath::new(MATERIAL).unwrap(),
                AssetPath::new(SHADER).unwrap(),
            ],
            Duration::from_secs(2),
        )
        .unwrap();
    let materials = server.assets::<GameMaterial>();
    let material = materials.get(material).unwrap();
    assert_eq!(material.path().to_string(), MATERIAL);
    assert_eq!(material.shader().path().to_string(), SHADER);
    assert_eq!(material.shader().source(), SOURCE);
    let shaders = server.assets::<GameShaderSource>();
    assert_eq!(shaders.get(shader).unwrap().source(), SOURCE);
}

#[test]
fn a_material_refuses_a_wrong_kind_or_shader_path() {
    for (text, expected) in [
        (
            r#"{"kind":"sprite","shader":"assets/shaders/stone.wesl"}"#,
            "sprite",
        ),
        (
            r#"{"kind":"mesh","shader":"assets/stone.png"}"#,
            "assets/stone.png",
        ),
        (
            r#"{"kind":"mesh","shader":"assets/shaders/stone.wesl#part"}"#,
            "#part",
        ),
        (r#"{"kind":"mesh"}"#, "shader"),
        (
            r#"{"kind":"mesh","shader":"assets/a.wesl","extra":0}"#,
            "extra",
        ),
        (
            r#"{"kind":"mesh","shader":"assets/a.wesl","passes":[{"shader":"assets/b.wesl","extra":0}]}"#,
            "extra",
        ),
    ] {
        let reader = MemoryReader::default();
        reader.insert(MATERIAL, text.as_bytes().to_vec()).unwrap();
        let mut app = app(reader);
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        server.load::<GameMaterial>(MATERIAL).unwrap();
        let error = server
            .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
            .unwrap_err()
            .to_string();
        assert!(error.contains(MATERIAL), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn material_load_errors_name_the_shader_file() {
    for source in [None, Some(vec![0xff])] {
        let reader = MemoryReader::default();
        reader
            .insert(
                MATERIAL,
                format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#).into_bytes(),
            )
            .unwrap();
        if let Some(bytes) = source {
            reader.insert(SHADER, bytes).unwrap();
        }
        let mut app = app(reader);
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        server.load::<GameMaterial>(MATERIAL).unwrap();
        let error = server
            .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
            .unwrap_err()
            .to_string();
        assert!(error.contains(SHADER), "{error}");
    }
}

#[test]
fn the_loader_keeps_shader_text_for_renderer_diagnostics() {
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#).into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, b"fn invalid(".to_vec()).unwrap();
    let mut app = app(reader);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    assert_eq!(
        server
            .assets::<GameMaterial>()
            .get(handle)
            .unwrap()
            .shader()
            .source(),
        "fn invalid("
    );
}

#[test]
fn a_material_loads_all_pass_shaders_and_refuses_invalid_culling() {
    for (cull, expected) in [("front", None), ("none", None), ("inside", Some("inside"))] {
        let reader = MemoryReader::default();
        let pass = "assets/shaders/hull.wesl";
        let mat = serde_json::json!({
            "kind":"mesh", "shader":SHADER, "passes":[
                {"shader":pass,"cull":cull,"params":{"width":2}},
                {"shader":pass}
            ]
        });
        reader
            .insert(MATERIAL, mat.to_string().into_bytes())
            .unwrap();
        reader.insert(SHADER, SOURCE.as_bytes().to_vec()).unwrap();
        reader.insert(pass, SOURCE.as_bytes().to_vec()).unwrap();
        let mut app = app(reader);
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        server.load::<GameMaterial>(MATERIAL).unwrap();
        let result =
            server.wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2));
        if let Some(expected) = expected {
            let error = result.unwrap_err().to_string();
            assert!(error.contains(expected), "{error}");
        } else {
            result.unwrap();
        }
    }
}
