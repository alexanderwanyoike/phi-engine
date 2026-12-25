use phi_core::{Color, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera2D, CameraClear, ImageFilter, PostProcessSettings, RenderTextureSize, RenderTextures,
    Sprite2D, TextureCamera3D, TextureLink,
};

fn scene() -> (World, phi_core::Entity) {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("source".to_owned(), RenderTextureSize::Scale(0.5))].into()).unwrap();
    let source = textures.get("source").unwrap().0;
    world.insert_resource(textures);
    world.insert_resource(Camera2D {
        half_height: 2.0,
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let camera = world.spawn();
    world.insert_component(
        camera,
        Transform3D {
            position: Vec3::Z * 4.0,
            ..Default::default()
        },
    );
    world.insert_component(
        camera,
        TextureCamera3D {
            clear: CameraClear::Color(Color::rgb(0.1, 0.8, 0.1)),
            ..TextureCamera3D::new(source)
        },
    );
    let display = world.spawn();
    world.insert_component(
        display,
        Transform2D {
            scale: Vec2::splat(2.0),
            ..Default::default()
        },
    );
    world.insert_component(
        display,
        Sprite2D {
            image: Some(TextureLink::Render(source)),
            color: Color::rgb(0.5, 0.5, 0.5),
            filter: ImageFilter::Pixelated,
            shape_half_size: 0.82,
            ..Default::default()
        },
    );
    (world, camera)
}

fn center(rgba: &[u8], width: usize, height: usize) -> &[u8] {
    let index = (height / 2 * width + width / 2) * 4;
    &rgba[index..index + 4]
}

#[test]
fn a_sprite_samples_and_tints_the_current_render_texture_after_resize() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let (mut world, camera) = scene();
        let mut renderer = HeadlessRenderer::new_with_level(64, 64, Some(level)).unwrap();
        let frame = FrameDesc::extract(&world);
        let rgba = renderer.render_to_rgba8(&frame, None).unwrap();
        let pixel = center(&rgba, 64, 64);
        assert!(pixel[1] > pixel[0] + 40, "{level:?}: {pixel:?}");
        let mut untinted = frame.clone();
        untinted.sprites[0].color = Color::WHITE;
        let rgba = renderer.render_to_rgba8(&untinted, None).unwrap();
        assert!(center(&rgba, 64, 64)[1] > pixel[1] + 10);

        world
            .get_component_mut::<TextureCamera3D>(camera)
            .unwrap()
            .clear = CameraClear::Color(Color::rgb(0.8, 0.1, 0.1));
        renderer.resize(128, 96).unwrap();
        let rgba = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let pixel = center(&rgba, 128, 96);
        assert!(pixel[0] > pixel[1] + 40, "{level:?}: {pixel:?}");
    }
}

#[test]
fn basic_draws_the_sprite_factors_without_the_render_texture() {
    let (world, _) = scene();
    let mut frame = FrameDesc::extract(&world);
    let mut renderer = phi_render_cpu::CpuRenderer::new(64, 64).unwrap();
    renderer.render(&frame, None).unwrap();
    let actual = renderer.rgba().to_vec();
    assert!(center(&actual, 64, 64)[0] > 20);
    frame.sprites[0].image = None;
    renderer.render(&frame, None).unwrap();
    assert_eq!(renderer.rgba(), actual);
}
