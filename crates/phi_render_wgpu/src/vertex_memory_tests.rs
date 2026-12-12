use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{AmbientOcclusion, FrameDesc, RenderLevel, ShadowQuality};
use phi_scene::{
    Camera3D, GameMaterial, GameMaterialLoader, Material3D, Mesh3D, MeshShape3D, RenderTextureSize,
    RenderTextures,
};

use super::HeadlessRenderer;

#[test]
fn a_frame_without_meshes_releases_the_vertex_texture_copy() {
    const SIDE: u32 = 512;
    const MATERIAL: &str = "assets/materials/vertex.mat";
    const SHADER: &str = "assets/shaders/vertex.wesl";
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            serde_json::json!({
                "kind": "mesh",
                "shader": SHADER,
                "params": {"paintMap": {"render_texture": "source"}},
            })
            .to_string()
            .into_bytes(),
        )
        .unwrap();
    reader
        .insert(
            SHADER,
            br#"
import phi::material::hooks::Vertex;
@group(3) @binding(11) var paint_map: texture_2d<f32>;
fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.clip.x += textureLoad(paint_map, vec2<i32>(0), 0).r;
    return out;
}
"#
            .to_vec(),
        )
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    let file = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();

    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(
        RenderTextures::new([("source".to_owned(), RenderTextureSize::Pixels(SIDE, SIDE))].into())
            .unwrap(),
    );
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::default());
    world.insert_component(
        cube,
        Mesh3D::new(
            MeshShape3D::Cube,
            Material3D::emissive(Color::WHITE, 1.0).with_file(Some(file)),
        ),
    );

    let mut frame = FrameDesc::extract(&world);
    frame.graphics.shadow_quality = ShadowQuality::Off;
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    let mut renderer = HeadlessRenderer::new_on_backend(
        64,
        64,
        Some(RenderLevel::Standard),
        wgpu::Backends::VULKAN,
    )
    .unwrap();
    let mut draw = |frame: &FrameDesc| {
        renderer.render_to_rgba8(frame, None).unwrap();
        renderer
            .device
            .get_internal_counters()
            .hal
            .texture_memory
            .read()
    };
    let with_copy = draw(&frame);
    frame.meshes.clear();
    let after_scene_change = draw(&frame);
    let copy_bytes = isize::try_from(SIDE * SIDE * 4).unwrap();
    assert!(
        with_copy - after_scene_change >= copy_bytes,
        "expected to release {copy_bytes} bytes, renderer released {}",
        with_copy - after_scene_change,
    );
}
