use phi_asset::{AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{GltfLoader, Material3D, Mesh, Mesh3D, MeshSource3D};

#[path = "../../phi_scene/tests/gltf_fixture/mod.rs"]
mod gltf_fixture;

const SIDE: u32 = 256;

const FILE: &str = "assets/models/triangle.glb";

fn glb(offset: f32) -> Vec<u8> {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(70_000, &[69_996, 69_997, 69_998]);
    for vertex in bin[..70_000 * 12].chunks_exact_mut(12) {
        let x = f32::from_le_bytes(vertex[..4].try_into().unwrap()) + offset;
        vertex[..4].copy_from_slice(&x.to_le_bytes());
    }
    root["accessors"][0]["min"] = serde_json::json!([offset, 0.0, 0.0]);
    root["accessors"][0]["max"] = serde_json::json!([offset + 1.0, 1.0, 0.0]);
    gltf_fixture::glb(root, bin)
}

fn world(offset: f32) -> (World, MemoryReader) {
    let reader = MemoryReader::default();
    reader.insert(FILE, glb(offset)).unwrap();
    let mut server = AssetServer::new(reader.clone());
    server.add_loader(GltfLoader);
    let mesh = server
        .load::<Mesh>(&format!("{FILE}#Mesh0/Primitive0"))
        .unwrap();
    server.poll();
    assert!(server.assets::<Mesh>().get(mesh).is_some());
    let mut world = World::new();
    world.insert_resource(server);
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D::from_xyz(-0.35, -0.35, 0.0).with_uniform_scale(1.4),
    );
    world.insert_component(
        entity,
        Mesh3D {
            source: MeshSource3D::Asset(mesh),
            material: Material3D::emissive(Color::rgb(1.0, 0.2, 0.05), 1.0),
            visible: true,
        },
    );
    (world, reader)
}

fn extract(world: &World) -> FrameDesc {
    let mut frame = FrameDesc::extract(world);
    frame.camera_3d.position = Vec3::new(0.0, 0.0, 3.0);
    frame.camera_3d.target = Vec3::ZERO;
    frame.camera_3d.up = Vec3::Y;
    frame.post.bloom_enabled = false;
    frame
}

fn frame(offset: f32) -> FrameDesc {
    extract(&world(offset).0)
}

#[test]
fn full_draws_the_triangle_from_a_glb() {
    let mut renderer =
        HeadlessRenderer::new_with_level(SIDE, SIDE, Some(RenderLevel::Full)).unwrap();
    let mut frame = frame(0.0);
    let image = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.meshes[0].transform = phi_core::Mat4::from_translation(Vec3::new(1000.0, 0.0, 0.0));
    let empty = renderer.render_to_rgba8(&frame, None).unwrap();
    let center = ((SIDE / 2 * SIDE + SIDE / 2) * 4) as usize;
    assert!(image[center] > empty[center] + 40);
    assert_eq!(&image[0..4], &empty[0..4]);
}

#[test]
fn a_new_world_with_the_same_handle_does_not_reuse_old_mesh_data() {
    let mut renderer =
        HeadlessRenderer::new_with_level(SIDE, SIDE, Some(RenderLevel::Full)).unwrap();
    let visible = renderer.render_to_rgba8(&frame(0.0), None).unwrap();
    let shifted = renderer.render_to_rgba8(&frame(100.0), None).unwrap();
    let center = ((SIDE / 2 * SIDE + SIDE / 2) * 4) as usize;
    assert!(u16::from(visible[center]) > u16::from(shifted[center]) + 40);
}

#[test]
fn full_standard_and_basic_draw_the_same_mesh_silhouette() {
    let visible_frame = frame(0.0);
    let empty = frame(100.0);
    let center = ((SIDE / 2 * SIDE + SIDE / 2) * 4) as usize;
    for level in [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic] {
        let (image, background) = if level == RenderLevel::Basic {
            let mut renderer = phi_render_cpu::CpuRenderer::new(SIDE, SIDE).unwrap();
            renderer.render(&visible_frame, None).unwrap();
            let image = renderer.rgba().to_vec();
            renderer.render(&empty, None).unwrap();
            (image, renderer.rgba().to_vec())
        } else {
            let mut renderer = HeadlessRenderer::new_with_level(SIDE, SIDE, Some(level)).unwrap();
            assert_eq!(renderer.caps().level, level);
            (
                renderer.render_to_rgba8(&visible_frame, None).unwrap(),
                renderer.render_to_rgba8(&empty, None).unwrap(),
            )
        };
        assert!(
            u16::from(image[center]) > u16::from(background[center]) + 40,
            "{level:?}"
        );
        assert_eq!(&image[0..4], &background[0..4], "{level:?}");
        if let Some(directory) = std::env::var_os("PHI_MESH_CAPTURE_DIR") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).unwrap();
            image::RgbaImage::from_raw(SIDE, SIDE, image)
                .unwrap()
                .save(directory.join(format!("{level:?}.png")))
                .unwrap();
        }
    }
}

#[test]
fn reloading_the_same_mesh_changes_the_shared_view_and_gpu_data() {
    let (mut world, reader) = world(0.0);
    let before = extract(&world);
    world.insert_resource(before.clone());
    let unchanged = extract(&world);
    assert!(std::sync::Arc::ptr_eq(&before.assets, &unchanged.assets));
    reader.insert(FILE, glb(100.0)).unwrap();
    let path = phi_asset::AssetPath::new(FILE).unwrap();
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    let after = extract(&world);
    assert!(!std::sync::Arc::ptr_eq(&before.assets, &after.assets));

    let mut renderer =
        HeadlessRenderer::new_with_level(SIDE, SIDE, Some(RenderLevel::Full)).unwrap();
    let visible = renderer.render_to_rgba8(&before, None).unwrap();
    let shifted = renderer.render_to_rgba8(&after, None).unwrap();
    let center = ((SIDE / 2 * SIDE + SIDE / 2) * 4) as usize;
    assert!(u16::from(visible[center]) > u16::from(shifted[center]) + 40);
}
