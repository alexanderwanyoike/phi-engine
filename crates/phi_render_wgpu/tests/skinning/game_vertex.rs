use std::{sync::Arc, time::Duration};

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::Mat4;
use phi_render::RenderAssets;
use phi_scene::{GameMaterial, GameMaterialLoader, MeshSource3D};

use super::*;

const MATERIAL: &str = "assets/materials/move.mat";
const SOURCE: &str = r#"
import phi::material::hooks::Vertex;
import phi::view::clip;

struct Params { shift: f32 }
@group(3) @binding(10) var<uniform> params: Params;

fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.position += vec3<f32>(params.shift, 0.0, 0.0);
    out.clip = clip(out.position);
    return out;
}
"#;

fn displaced_frames() -> (FrameDesc, FrameDesc) {
    let mut reference = FrameDesc::extract(&lit_world(true));
    let reference_strip = reference
        .meshes
        .iter_mut()
        .find(|mesh| matches!(mesh.mesh, MeshSource3D::Asset(_)))
        .unwrap();
    reference_strip.transform = Mat4::from_translation(Vec3::X * 0.75) * reference_strip.transform;

    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            br#"{"kind":"mesh","shader":"assets/shaders/move.wesl","params":{"shift":0.75}}"#
                .to_vec(),
        )
        .unwrap();
    reader
        .insert("assets/shaders/move.wesl", SOURCE.as_bytes().to_vec())
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    let file = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    let mut game = FrameDesc::extract(&lit_world(false));
    game.assets = Arc::new(RenderAssets {
        images: game.assets.images.clone(),
        meshes: game.assets.meshes.clone(),
        skins: game.assets.skins.clone(),
        materials: server.assets(),
        ..Default::default()
    });
    game.meshes
        .iter_mut()
        .find(|mesh| mesh.skin.is_some())
        .unwrap()
        .material
        .file = Some(file);
    (reference, game)
}

#[test]
fn a_game_vertex_hook_moves_a_skinned_mesh_after_skinning() {
    let (mut reference, mut game) = displaced_frames();
    reference.graphics.shadow_quality = ShadowQuality::Off;
    reference.graphics.ambient_occlusion = AmbientOcclusion::Off;
    game.graphics = reference.graphics;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        let actual = renderer.render_to_rgba8(&game, None).unwrap();
        let difference = different_pixels(&expected, &actual, 6);
        assert!(
            difference <= 60,
            "{level:?} moved mesh differs at {difference} pixels"
        );
    }
}

#[test]
fn a_game_vertex_hook_moves_the_shadow_of_a_skinned_mesh() {
    let (mut reference, mut game) = displaced_frames();
    reference.graphics.shadow_quality = ShadowQuality::High;
    reference.graphics.ambient_occlusion = AmbientOcclusion::Off;
    game.graphics = reference.graphics;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        let actual = renderer.render_to_rgba8(&game, None).unwrap();
        let difference = different_pixels(&expected, &actual, 12);
        assert!(
            difference <= 60,
            "{level:?} moved shadow differs at {difference} pixels"
        );
    }
}

#[test]
fn a_game_vertex_hook_moves_the_mesh_in_the_ao_prepass() {
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Full)).unwrap();
    if renderer.caps().limits.max_storage_textures_per_shader_stage < 5 {
        return;
    }
    let (mut reference, mut game) = displaced_frames();
    reference.graphics.shadow_quality = ShadowQuality::Off;
    reference.graphics.ambient_occlusion = AmbientOcclusion::High;
    game.graphics = reference.graphics;
    let expected = renderer.render_to_rgba8(&reference, None).unwrap();
    let actual = renderer.render_to_rgba8(&game, None).unwrap();
    let difference = different_pixels(&expected, &actual, 6);
    assert!(difference <= 60, "moved AO differs at {difference} pixels");
}
