//! A frame with a loaded game sky material, for the Basic tests. Basic does not read the
//! shader, so the shader file is empty.

use std::{sync::Arc, time::Duration};

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_render::{FrameDesc, RenderAssets};
use phi_scene::{GameMaterial, GameMaterialLoader};

const MATERIAL: &str = "assets/sky.mat";

/// Gives the frame a game sky, with only the sky material in its assets.
pub fn add_game_sky(frame: &mut FrameDesc) {
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            br#"{"kind":"sky","shader":"assets/sky.wesl"}"#.to_vec(),
        )
        .unwrap();
    reader.insert("assets/sky.wesl", Vec::new()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    let sky = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    frame.sky.material = Some(sky);
    frame.assets = Arc::new(RenderAssets {
        materials: server.assets(),
        ..Default::default()
    });
}
