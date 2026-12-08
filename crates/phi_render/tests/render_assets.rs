use std::{sync::Arc, time::Duration};

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_render::{FrameDesc, RenderPlugin};
use phi_scene::{Image, ScenePlugin};

fn png(color: [u8; 4]) -> Vec<u8> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(&color, 1, 1, ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

#[test]
fn the_frame_asset_view_changes_only_when_image_data_changes() {
    let path = "assets/images/red.png";
    let reader = MemoryReader::default();
    reader.insert(path, png([255, 0, 0, 255])).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader.clone()))
        .add_plugin(ScenePlugin)
        .add_plugin(RenderPlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Image>(path).unwrap();
    let path = AssetPath::new(path).unwrap();
    server
        .wait_ready(std::slice::from_ref(&path), Duration::from_secs(2))
        .unwrap();

    app.tick(0.0);
    let first = app
        .world
        .get_resource::<FrameDesc>()
        .unwrap()
        .assets
        .clone();
    app.tick(0.0);
    let second = app
        .world
        .get_resource::<FrameDesc>()
        .unwrap()
        .assets
        .clone();
    assert!(Arc::ptr_eq(&first, &second));

    reader
        .insert(path.file().as_str(), png([0, 255, 0, 255]))
        .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.wait_ready(&[path], Duration::from_secs(2)).unwrap();
    app.tick(0.0);
    let third = app
        .world
        .get_resource::<FrameDesc>()
        .unwrap()
        .assets
        .clone();
    assert!(!Arc::ptr_eq(&first, &third));
    assert_eq!(
        first.images.get(handle).unwrap().mips().unwrap()[0],
        [255, 0, 0, 255]
    );
    assert_eq!(
        third.images.get(handle).unwrap().mips().unwrap()[0],
        [0, 255, 0, 255]
    );
}
