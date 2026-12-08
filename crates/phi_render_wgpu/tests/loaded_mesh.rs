use phi_asset::{AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{GltfLoader, Material3D, Mesh, Mesh3D, MeshSource3D};

#[path = "../../phi_scene/tests/gltf_fixture/mod.rs"]
mod gltf_fixture;

const SIDE: u32 = 256;

fn frame() -> FrameDesc {
    let file = "assets/models/triangle.glb";
    let (root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let reader = MemoryReader::default();
    reader.insert(file, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let mesh = server
        .load::<Mesh>(&format!("{file}#Mesh0/Primitive0"))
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
    let mut frame = FrameDesc::extract(&world);
    frame.camera_3d.position = Vec3::new(0.0, 0.0, 3.0);
    frame.camera_3d.target = Vec3::ZERO;
    frame.camera_3d.up = Vec3::Y;
    frame.post.bloom_enabled = false;
    frame
}

#[test]
fn full_draws_the_triangle_from_a_glb() {
    let mut renderer =
        HeadlessRenderer::new_with_level(SIDE, SIDE, Some(RenderLevel::Full)).unwrap();
    let mut frame = frame();
    let image = renderer.render_to_rgba8(&frame, None).unwrap();
    frame.meshes[0].transform = phi_core::Mat4::from_translation(Vec3::new(1000.0, 0.0, 0.0));
    let empty = renderer.render_to_rgba8(&frame, None).unwrap();
    let center = ((SIDE / 2 * SIDE + SIDE / 2) * 4) as usize;
    assert!(image[center] > empty[center] + 40);
    assert_eq!(&image[0..4], &empty[0..4]);
}
