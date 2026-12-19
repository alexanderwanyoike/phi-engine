//! The loader links the image of each emitter, so that the image loads with the effect.

use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetLoader, AssetPath, AssetServer, LoadState, MemoryReader};
use phi_core::App;
use phi_scene::{EffectLoader, Image, ParticleEffect, ScenePlugin};
use serde_json::json;

const SMOKE: &str = "assets/effects/smoke.vfx";
const SMOKE_IMAGE: &str = "assets/images/smoke.png";
const GLOW_IMAGE: &str = "assets/images/glow.png";

fn smoke_file() -> Vec<u8> {
    json!({ "emitters": [
        { "name": "smoke", "lifetime": 1, "image": SMOKE_IMAGE },
        { "name": "dust", "lifetime": 1, "image": SMOKE_IMAGE },
        { "name": "sparks", "lifetime": 1 },
        { "name": "glow", "lifetime": 1, "image": GLOW_IMAGE },
    ] })
    .to_string()
    .into_bytes()
}

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(&[255; 4], 1, 1, ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

#[test]
fn the_loader_links_each_image_path_once() {
    let dependencies = EffectLoader
        .discover_dependencies(&smoke_file(), &AssetPath::new(SMOKE).unwrap())
        .unwrap();
    assert!(dependencies.bytes.is_empty());
    assert_eq!(
        dependencies.links,
        [
            AssetPath::new(GLOW_IMAGE).unwrap(),
            AssetPath::new(SMOKE_IMAGE).unwrap()
        ]
    );
}

#[test]
fn a_held_effect_loads_its_images() {
    let reader = MemoryReader::default();
    reader.insert(SMOKE, smoke_file()).unwrap();
    reader.insert(SMOKE_IMAGE, png()).unwrap();
    reader.insert(GLOW_IMAGE, png()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([AssetPath::new(SMOKE).unwrap()]);
    server.wait_held(Duration::from_secs(2)).unwrap();
    for image in [SMOKE_IMAGE, GLOW_IMAGE] {
        assert_eq!(
            server.state(&AssetPath::new(image).unwrap()),
            Some(&LoadState::Ready),
            "{image}"
        );
    }
}

#[test]
fn a_loaded_effect_holds_the_handle_of_each_image() {
    let reader = MemoryReader::default();
    reader.insert(SMOKE, smoke_file()).unwrap();
    reader.insert(SMOKE_IMAGE, png()).unwrap();
    reader.insert(GLOW_IMAGE, png()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let effect = server.load::<ParticleEffect>(SMOKE).unwrap();
    server
        .wait_ready(&[AssetPath::new(SMOKE).unwrap()], Duration::from_secs(2))
        .unwrap();
    let smoke = server.load::<Image>(SMOKE_IMAGE).unwrap();
    let glow = server.load::<Image>(GLOW_IMAGE).unwrap();
    let effects = server.assets::<ParticleEffect>();
    let handles: Vec<_> = effects
        .get(effect)
        .unwrap()
        .emitters()
        .iter()
        .map(|emitter| emitter.image_handle())
        .collect();
    assert_eq!(handles, [Some(smoke), Some(smoke), None, Some(glow)]);
}
