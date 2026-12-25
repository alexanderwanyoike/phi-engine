use phi_core::{Color, Entity, Transform2D, Transform3D, Vec2, World};
use phi_render::{FrameDesc, RenderLevel, SPRITE_HOT_CORE_SCALE};
use phi_render_wgpu::{HeadlessRenderer, RenderTextureReadback};
use phi_scene::{
    set_parent, Camera2D, CameraClear, KeepTransform, PostProcessSettings, RenderTextureId,
    RenderTextureSize, RenderTextures, Sprite2D, TextureCamera2D, TextureCamera3D, TextureLink,
    ViewLayerNames, ViewLayerSelection,
};

fn world() -> (World, RenderTextureId, RenderTextureId) {
    let mut world = World::new();
    let textures = RenderTextures::new(
        [
            ("source".to_owned(), RenderTextureSize::Scale(0.5)),
            ("result".to_owned(), RenderTextureSize::Pixels(96, 64)),
        ]
        .into(),
    )
    .unwrap();
    let source = textures.get("source").unwrap().0;
    let result = textures.get("result").unwrap().0;
    world.insert_resource(textures);
    let names = ViewLayerNames::new(vec!["display".to_owned()]).unwrap();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        half_height: 2.0,
        layers: names
            .mask(&ViewLayerSelection::Names(vec!["display".to_owned()]))
            .unwrap(),
        ..Default::default()
    });
    world.insert_resource(names);
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    (world, source, result)
}

fn camera(
    world: &mut World,
    target: RenderTextureId,
    layer: &str,
    position: Vec2,
    order: i32,
) -> Entity {
    let layer_mask = world
        .get_resource::<ViewLayerNames>()
        .unwrap()
        .mask(&ViewLayerSelection::Names(vec![layer.to_owned()]))
        .unwrap();
    let camera = world.spawn();
    world.insert_component(
        camera,
        Transform2D {
            position,
            ..Default::default()
        },
    );
    world.insert_component(
        camera,
        TextureCamera2D {
            half_height: 2.0,
            clear: phi_scene::CameraClear::Color(Color::rgb(0.0, 0.0, 0.4)),
            layers: layer_mask,
            order,
            ..TextureCamera2D::new(target)
        },
    );
    camera
}

fn sprite(
    world: &mut World,
    layer: &str,
    position: Vec2,
    color: Color,
    image: Option<TextureLink>,
) -> Entity {
    let layer = world
        .get_resource::<ViewLayerNames>()
        .unwrap()
        .layer(layer)
        .unwrap();
    let entity = world.spawn();
    world.insert_component(entity, layer);
    world.insert_component(
        entity,
        Transform2D {
            position,
            scale: Vec2::splat(2.0),
            ..Default::default()
        },
    );
    world.insert_component(
        entity,
        Sprite2D {
            color,
            image,
            shape_half_size: 0.82,
            ..Default::default()
        },
    );
    entity
}

fn pixel(texture: &RenderTextureReadback, x: u32, y: u32) -> [f32; 4] {
    texture.pixels[(y * texture.width + x) as usize]
}

fn center(texture: &RenderTextureReadback) -> [f32; 4] {
    pixel(texture, texture.width / 2, texture.height / 2)
}

fn close(actual: [f32; 4], expected: [f32; 4]) {
    for (a, e) in actual.into_iter().zip(expected) {
        assert!(
            (a - e).abs() < 0.025,
            "{actual:?} differs from {expected:?}"
        );
    }
}

#[test]
fn a_parented_2d_camera_draws_its_layer_and_a_sprite_shows_the_view() {
    let (mut world, source, _) = world();
    let parent = world.spawn();
    world.insert_component(parent, Transform2D::from_xy(8.0, 0.0));
    let camera = camera(&mut world, source, "default", Vec2::new(2.0, 0.0), 0);
    set_parent(&mut world, camera, Some(parent), KeepTransform::Local).unwrap();
    sprite(
        &mut world,
        "default",
        Vec2::new(10.0, 0.0),
        Color::rgb(0.0, 0.8, 0.0),
        None,
    );
    sprite(
        &mut world,
        "display",
        Vec2::new(10.0, 0.0),
        Color::rgb(1.0, 0.0, 0.0),
        None,
    );
    sprite(
        &mut world,
        "display",
        Vec2::ZERO,
        Color::WHITE,
        Some(TextureLink::Render(source)),
    );
    // The analytic quad has the full inner-core mix at its centre.
    let center_green = 0.8 * (1.0 + (SPRITE_HOT_CORE_SCALE - 1.0) * 0.45);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(128, 96, Some(level)).unwrap();
        let frame = FrameDesc::extract(&world);
        let main = renderer.render_to_rgba8(&frame, None).unwrap();
        let target = renderer.read_render_texture(source).unwrap();
        assert_eq!((target.width, target.height), (64, 48));
        close(center(&target), [0.0, center_green, 0.0, 1.0]);
        close(pixel(&target, 1, 1), [0.0, 0.0, 0.4, 1.0]);
        let middle = (48 * 128 + 64) * 4;
        assert!(main[middle + 1] > main[middle] + 80);
        assert!(main[middle + 1] > main[middle + 2] + 80);
        // The same layer filter excludes the red sprite and a link to the current target.
        let mut inactive = frame.clone();
        inactive.views.clear();
        renderer.render_to_rgba8(&inactive, None).unwrap();
        close(
            center(&renderer.read_render_texture(source).unwrap()),
            [0.0, center_green, 0.0, 1.0],
        );
    }
}

#[test]
fn mixed_3d_and_2d_views_sample_earlier_current_and_later_previous_draws() {
    let (mut world, source, result) = world();
    let producer = world.spawn();
    world.insert_component(producer, Transform3D::from_xyz(0.0, 0.0, 4.0));
    world.insert_component(
        producer,
        TextureCamera3D {
            clear: CameraClear::Color(Color::rgb(0.0, 0.6, 0.0)),
            ..TextureCamera3D::new(source)
        },
    );
    camera(&mut world, result, "display", Vec2::ZERO, 1);
    sprite(
        &mut world,
        "display",
        Vec2::ZERO,
        Color::WHITE,
        Some(TextureLink::Render(source)),
    );
    // This sprite is visible to the result camera, but the camera must skip its own target.
    sprite(
        &mut world,
        "display",
        Vec2::ZERO,
        Color::WHITE,
        Some(TextureLink::Render(result)),
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(128, 96, Some(level)).unwrap();
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.0, 0.6, 0.0, 1.0],
        );
        let mut later = FrameDesc::extract(&world);
        later.views.reverse();
        let source_camera = later.views.last_mut().unwrap();
        let phi_render::ViewCamera::ThreeD(ref mut view) = source_camera.camera else {
            panic!("expected a 3D camera");
        };
        view.clear = CameraClear::Color(Color::rgb(0.7, 0.0, 0.0));
        renderer.render_to_rgba8(&later, None).unwrap();
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.0, 0.6, 0.0, 1.0],
        );
        renderer.render_to_rgba8(&later, None).unwrap();
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.7, 0.0, 0.0, 1.0],
        );
    }
}

#[test]
fn two_2d_texture_cameras_keep_their_own_projection_and_sprite_instances() {
    let (mut world, source, result) = world();
    camera(&mut world, source, "default", Vec2::new(10.0, 0.0), -1);
    camera(&mut world, result, "display", Vec2::ZERO, 0);
    sprite(
        &mut world,
        "default",
        Vec2::new(10.0, 0.0),
        Color::rgb(0.0, 0.8, 0.0),
        None,
    );
    sprite(
        &mut world,
        "display",
        Vec2::ZERO,
        Color::rgb(0.5, 0.5, 0.5),
        Some(TextureLink::Render(source)),
    );
    let source_green = 0.8 * (1.0 + (SPRITE_HOT_CORE_SCALE - 1.0) * 0.45);
    let frame = FrameDesc::extract(&world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(128, 96, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        renderer.render_to_rgba8(&frame, None).unwrap();
        close(
            center(&renderer.read_render_texture(source).unwrap()),
            [0.0, source_green, 0.0, 1.0],
        );
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.0, source_green * 0.5, 0.0, 1.0],
        );
        renderer.resize(192, 128).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        let source_tex = renderer.read_render_texture(source).unwrap();
        let result_tex = renderer.read_render_texture(result).unwrap();
        assert_eq!((source_tex.width, source_tex.height), (96, 64));
        assert_eq!((result_tex.width, result_tex.height), (96, 64));
        close(center(&result_tex), [0.0, source_green * 0.5, 0.0, 1.0]);
    }
}
