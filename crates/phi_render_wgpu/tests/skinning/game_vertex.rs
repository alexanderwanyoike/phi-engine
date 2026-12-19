use std::{sync::Arc, time::Duration};

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::Mat4;
use phi_render::{RenderAssets, RenderTextureDesc, ViewCamera, ViewDesc};
use phi_scene::{
    GameMaterial, GameMaterialLoader, MeshSource3D, RenderTextureSize, RenderTextures,
    ViewLayerNames, ViewLayerSelection,
};
use serde_json::{json, Value};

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
    (
        reference,
        frame_with_vertex_material(SOURCE, json!({"shift": 0.75})),
    )
}

fn frame_with_vertex_material(source: &str, params: Value) -> FrameDesc {
    const SHADER: &str = "assets/shaders/move.wesl";
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            json!({"kind": "mesh", "shader": SHADER, "params": params})
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, source.as_bytes().to_vec()).unwrap();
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
    game
}

#[test]
fn a_changing_render_texture_moves_the_mesh_and_its_shadow_together() {
    const SOURCE: &str = r#"
import phi::material::hooks::Vertex;
import phi::view::clip;

@group(3) @binding(11) var height_map: texture_2d<f32>;

fn vertex(input: Vertex) -> Vertex {
    var out = input;
    let height = textureLoad(height_map, vec2<i32>(0), 0).r;
    out.position.x += height * 0.75;
    out.clip = clip(out.position);
    return out;
}
"#;
    let mut stationary = FrameDesc::extract(&lit_world(true));
    stationary.graphics.shadow_quality = ShadowQuality::High;
    stationary.graphics.ambient_occlusion = AmbientOcclusion::High;
    let mut displaced = stationary.clone();
    let strip = displaced
        .meshes
        .iter_mut()
        .find(|mesh| matches!(mesh.mesh, MeshSource3D::Asset(_)))
        .unwrap();
    strip.transform = Mat4::from_translation(Vec3::X * 0.75) * strip.transform;

    let mut game =
        frame_with_vertex_material(SOURCE, json!({"heightMap": {"render_texture": "height"}}));
    game.graphics = stationary.graphics;
    let size = RenderTextureSize::Pixels(16, 16);
    let targets = RenderTextures::new([("height".to_owned(), size)].into()).unwrap();
    let target = targets.get("height").unwrap().0;
    game.render_textures.push(RenderTextureDesc {
        id: target,
        name: "height".to_owned(),
        size,
    });
    game.views.push(ViewDesc {
        entity: World::new().spawn(),
        target,
        order: 0,
        camera: ViewCamera::TwoD(game.camera_2d),
    });

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let stationary = renderer.render_to_rgba8(&stationary, None).unwrap();
        let displaced = renderer.render_to_rgba8(&displaced, None).unwrap();
        assert!(different_pixels(&stationary, &displaced, 12) > 100);
        for (clear, expected) in [(Color::WHITE, &stationary), (Color::BLACK, &displaced)] {
            let mut camera = game.camera_2d;
            camera.clear = phi_scene::CameraClear::Color(clear);
            game.views[0].camera = ViewCamera::TwoD(camera);
            let actual = renderer.render_to_rgba8(&game, None).unwrap();
            let difference = different_pixels(expected, &actual, 12);
            assert!(
                difference <= 60,
                "{level:?} displacement differs at {difference} pixels"
            );
            assert_eq!(
                renderer.read_render_texture(target).unwrap().pixels[0][0],
                clear.r
            );
        }
    }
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
    let layers = ViewLayerNames::new(vec!["caster".to_owned()]).unwrap();
    let mask = layers
        .mask(&ViewLayerSelection::Names(vec!["default".to_owned()]))
        .unwrap();
    for frame in [&mut reference, &mut game] {
        frame.camera_3d.layer_mask = mask;
        frame
            .meshes
            .iter_mut()
            .find(|mesh| matches!(mesh.mesh, MeshSource3D::Asset(_)))
            .unwrap()
            .layer_bit = layers.layer("caster").unwrap().bit();
    }
    let mut no_shadow = reference.clone();
    no_shadow.graphics.shadow_quality = ShadowQuality::Off;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let lit = renderer.render_to_rgba8(&no_shadow, None).unwrap();
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        assert!(
            different_pixels(&lit, &expected, 15) > 40,
            "{level:?} reference shadow"
        );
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
    reference.graphics.ambient_occlusion = AmbientOcclusion::Off;
    let no_ao = renderer.render_to_rgba8(&reference, None).unwrap();
    reference.graphics.ambient_occlusion = AmbientOcclusion::High;
    game.graphics = reference.graphics;
    let expected = renderer.render_to_rgba8(&reference, None).unwrap();
    assert!(different_pixels(&no_ao, &expected, 4) > 40, "reference AO");
    let actual = renderer.render_to_rgba8(&game, None).unwrap();
    let difference = different_pixels(&expected, &actual, 6);
    assert!(difference <= 60, "moved AO differs at {difference} pixels");
}

#[test]
fn extra_passes_follow_the_skinned_silhouette_and_use_their_own_culling() {
    let hull = r#"
import phi::material::hooks::{Vertex, Surface, SurfaceInput};
import phi::view::pixel_offset;
struct Params { width: f32 }
@group(3) @binding(10) var<uniform> params: Params;

fn vertex(v: Vertex) -> Vertex {
    var out = v;
    out.clip = pixel_offset(v.clip, vec2<f32>(1., 0.), params.width);
    // The strip is flat. Put its second draw behind the first to avoid equal depths.
    out.clip.z += 0.0001 * out.clip.w;
    return out;
}
fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.emissive = vec3<f32>(1.5, 0., 0.);
    return out;
}
"#;
    let make = |cull: &str| {
        let reader = MemoryReader::default();
        let material = json!({
            "kind":"mesh","shader":"assets/base.wesl",
            "passes":[{"shader":"assets/hull.wesl","cull":cull,"params":{"width":6}}]
        });
        reader
            .insert(MATERIAL, material.to_string().into_bytes())
            .unwrap();
        reader.insert("assets/base.wesl", Vec::new()).unwrap();
        reader
            .insert("assets/hull.wesl", hull.as_bytes().to_vec())
            .unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GameMaterialLoader);
        let file = server.load::<GameMaterial>(MATERIAL).unwrap();
        server
            .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
            .unwrap();
        let mut frame = FrameDesc::extract(&posed_strip::strip_world(false));
        Arc::get_mut(&mut frame.assets).unwrap().materials = server.assets();
        frame.meshes[0].material.file = Some(file);
        frame.graphics.msaa = phi_render::Msaa::Off;
        frame
    };
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut reference = FrameDesc::extract(&posed_strip::strip_world(false));
        reference.graphics.msaa = phi_render::Msaa::Off;
        let base = renderer.render_to_rgba8(&reference, None).unwrap();
        for cull in ["none", "back", "front"] {
            let pixels = renderer.render_to_rgba8(&make(cull), None).unwrap();
            let red = |p: &[u8]| p[0] > p[1].saturating_add(80);
            let count = pixels.chunks_exact(4).filter(|p| red(p)).count();
            if cull == "front" {
                assert_eq!(count, 0);
            } else {
                assert!(count > 150, "{level:?} {cull}: {count}");
                for (i, _) in pixels.chunks_exact(4).enumerate().filter(|(_, p)| red(p)) {
                    assert!(i >= 6 && foreground(&base[(i - 6) * 4..]));
                    assert!(!foreground(&base[i * 4..]));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "skinned_hull.rs"]
mod skinned_hull;
