use phi_core::{Color, Transform3D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    load_scene_into_world, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D,
    RenderTextureId, RenderTextureSize, RenderTextures, SceneDocument,
};
use serde_json::json;

fn cube_view() -> (World, RenderTextureId) {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(96, 64))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    world.insert_resource(textures);
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 18,
        "entities": [{
            "name": "Texture camera",
            "transform3d": {"position": [0.0, 0.0, 4.0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
            "texture_camera3d": {"target": "view", "clear": {"color": Color::BLACK}}
        }]
    }))
    .unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::default());
    world.insert_component(
        cube,
        Mesh3D::new(
            MeshShape3D::Cube,
            Material3D::emissive(Color::rgb(0.75, 0.15, 0.05), 2.0),
        ),
    );
    (world, target)
}

#[test]
fn the_texture_camera_draws_linear_cube_colour_on_full_and_standard() {
    let (world, target) = cube_view();
    let frame = FrameDesc::extract(&world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        let texture = renderer.read_render_texture(target).unwrap();
        assert_eq!((texture.width, texture.height), (96, 64));
        let pixel = texture.pixels[(32 * texture.width + 48) as usize];
        let red = if level == RenderLevel::Full { 1.5 } else { 1.0 };
        for (actual, expected) in pixel.into_iter().zip([red, 0.3, 0.1, 1.0]) {
            assert!((actual - expected).abs() < 0.025, "{level:?}: {pixel:?}");
        }
        let corner = texture.pixels[0];
        assert_eq!(corner, [0.0, 0.0, 0.0, 1.0]);
    }
}
