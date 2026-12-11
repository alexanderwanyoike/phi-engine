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
