use phi_asset::{AssetServer, MemoryReader};
use phi_core::{Mat4, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{load_scene_into_world, GltfLoader, Model, SceneDocument};

#[path = "../../phi_scene/tests/meshy_fixture/mod.rs"]
mod meshy_fixture;

const FILE: &str = "assets/models/meshy.glb";
const WIDTH: u32 = 384;
const HEIGHT: u32 = 240;
const SCENE: &str = include_str!("../../../tests/web/fixtures/meshy/scenes/main.scn");

fn frame() -> FrameDesc {
    let reader = MemoryReader::default();
    reader
        .insert(FILE, meshy_fixture::glb(meshy_fixture::Cells::default()))
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server.load::<Model>(FILE).unwrap();
    server.poll();
    let mut world = World::new();
    world.insert_resource(server);
    let scene: SceneDocument = serde_json::from_str(SCENE).unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    FrameDesc::extract(&world)
}

fn frames(level: RenderLevel, visible: &FrameDesc, displaced: &FrameDesc) -> (Vec<u8>, Vec<u8>) {
    if level == RenderLevel::Basic {
        let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
        renderer.render(visible, None).unwrap();
        let picture = renderer.rgba().to_vec();
        renderer.render(displaced, None).unwrap();
        (picture, renderer.rgba().to_vec())
    } else {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        (
            renderer.render_to_rgba8(visible, None).unwrap(),
            renderer.render_to_rgba8(displaced, None).unwrap(),
        )
    }
}

fn difference(a: &[u8], b: &[u8]) -> u32 {
    a[..3]
        .iter()
        .zip(&b[..3])
        .map(|(a, b)| u32::from(a.abs_diff(*b)))
        .sum()
}

#[test]
fn the_meshy_model_draws_on_full_standard_and_basic() {
    let visible = frame();
    assert_eq!(visible.meshes.len(), 1);
    assert!(visible.meshes[0].material.base_color_texture.is_some());
    assert!(visible.meshes[0].material.emissive_texture.is_some());
    assert!(visible.meshes[0]
        .material
        .metallic_roughness_texture
        .is_some());
    assert!(visible.meshes[0].material.normal_texture.is_some());
    let mut base_only = visible.clone();
    base_only.meshes[0].material.emissive_texture = None;
    let mut emissive_only = visible.clone();
    emissive_only.meshes[0].material.base_color_texture = None;
    let mut no_metal_rough = visible.clone();
    no_metal_rough.meshes[0].material.metallic_roughness_texture = None;
    let mut no_normal = visible.clone();
    no_normal.meshes[0].material.normal_texture = None;
    let mut displaced = visible.clone();
    displaced.meshes[0].transform = Mat4::from_translation(Vec3::new(1000.0, 0.0, 0.0));
    for level in [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic] {
        let (picture, background) = frames(level, &visible, &displaced);
        let (base_only_picture, emissive_only_picture) = frames(level, &base_only, &emissive_only);
        let (no_metal_rough_picture, no_normal_picture) =
            frames(level, &no_metal_rough, &no_normal);
        for (map, factor_only) in [
            ("emissive", &base_only_picture),
            ("base colour", &emissive_only_picture),
            ("metal and rough", &no_metal_rough_picture),
            ("normal", &no_normal_picture),
        ] {
            let changed = picture
                .chunks_exact(4)
                .zip(factor_only.chunks_exact(4))
                .filter(|(a, b)| difference(a, b) > 12)
                .count();
            if level == RenderLevel::Basic {
                assert_eq!(changed, 0);
            } else {
                assert!(
                    changed > 1_000,
                    "{level:?} {map} map changes only {changed} pixels"
                );
            }
        }
        let changed = picture
            .chunks_exact(4)
            .zip(background.chunks_exact(4))
            .filter(|(a, b)| difference(a, b) > 40)
            .count();
        assert!(changed > 5_000, "{level:?} changed only {changed} pixels");
        let center = ((HEIGHT / 2 * WIDTH + WIDTH / 2) * 4) as usize;
        assert!(
            difference(&picture[center..], &background[center..]) < 8,
            "{level:?} must show the hole in the ring"
        );
        assert_eq!(
            &picture[..4],
            &background[..4],
            "{level:?} must leave the corner unchanged"
        );
        if let Some(directory) = std::env::var_os("PHI_MESHY_CAPTURE_DIR") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).unwrap();
            image::RgbaImage::from_raw(WIDTH, HEIGHT, picture)
                .unwrap()
                .save(directory.join(format!("{level:?}.png")))
                .unwrap();
        }
    }
}

/// The `grooves` points of `tests/web/meshyModel.spec.ts`, which compares them with the desktop
/// captures of the web fixture at this size.
const WEB_GROOVES: [(f32, f32); 3] = [(0.709, 0.565), (0.322, 0.32), (0.284, 0.43)];
const WEB_WIDTH: u32 = 640;
const WEB_HEIGHT: u32 = 400;

#[test]
fn the_normal_map_changes_each_web_groove_point_on_full_and_standard() {
    let with_map = frame();
    let mut without_map = with_map.clone();
    without_map.meshes[0].material.normal_texture = None;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer =
            HeadlessRenderer::new_with_level(WEB_WIDTH, WEB_HEIGHT, Some(level)).unwrap();
        let mapped = renderer.render_to_rgba8(&with_map, None).unwrap();
        let smooth = renderer.render_to_rgba8(&without_map, None).unwrap();
        for (u, v) in WEB_GROOVES {
            let offset = (((v * WEB_HEIGHT as f32) as u32 * WEB_WIDTH
                + (u * WEB_WIDTH as f32) as u32)
                * 4) as usize;
            let change = difference(&mapped[offset..], &smooth[offset..]);
            assert!(
                change > 90,
                "{level:?}: the normal map changes ({u}, {v}) by only {change}"
            );
        }
    }
}
