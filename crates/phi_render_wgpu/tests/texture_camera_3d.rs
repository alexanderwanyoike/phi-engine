use phi_core::{Color, Entity, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::{HeadlessRenderer, RenderTextureReadback};
use phi_scene::{
    load_scene_into_world, CameraClear, DirectionalLight, Environment, Material3D, Mesh3D,
    MeshShape3D, RenderTextureId, RenderTextureSize, RenderTextures, SceneDocument,
    TextureCamera3D,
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
        "version": 19,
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
        save_picture(&texture, &format!("{level:?}-cube.png"));
    }
}

fn spawn_camera(world: &mut World, camera: TextureCamera3D, position: Vec3) -> Entity {
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D {
            position,
            ..Default::default()
        },
    );
    world.insert_component(entity, camera);
    entity
}

fn center(texture: &RenderTextureReadback) -> [f32; 4] {
    texture.pixels[(texture.height / 2 * texture.width + texture.width / 2) as usize]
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
fn the_last_active_camera_clears_and_draws_the_shared_target() {
    let (mut world, target) = cube_view();
    let original = world.query::<TextureCamera3D>()[0].0;
    let green = Color::rgb(0.12, 0.45, 0.2);
    let other = spawn_camera(
        &mut world,
        TextureCamera3D {
            order: -1,
            clear: CameraClear::Color(green),
            ..TextureCamera3D::new(target)
        },
        Vec3::new(15.0, 0.0, 4.0),
    );
    spawn_camera(
        &mut world,
        TextureCamera3D {
            order: 100,
            active: false,
            clear: CameraClear::Color(Color::WHITE),
            ..TextureCamera3D::new(target)
        },
        Vec3::new(15.0, 0.0, 4.0),
    );
    let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(RenderLevel::Full)).unwrap();
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    close(
        center(&renderer.read_render_texture(target).unwrap()),
        [1.5, 0.3, 0.1, 1.0],
    );

    world
        .get_component_mut::<TextureCamera3D>(other)
        .unwrap()
        .order = 0;
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    close(
        center(&renderer.read_render_texture(target).unwrap()),
        green.to_array(),
    );

    world
        .get_component_mut::<TextureCamera3D>(other)
        .unwrap()
        .active = false;
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    let last = renderer.read_render_texture(target).unwrap();
    close(center(&last), [1.5, 0.3, 0.1, 1.0]);

    world
        .get_component_mut::<TextureCamera3D>(original)
        .unwrap()
        .active = false;
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    assert_eq!(
        renderer.read_render_texture(target).unwrap().pixels,
        last.pixels
    );
}

#[test]
fn separate_views_keep_their_own_projection_and_resize_only_scaled_targets() {
    let (mut world, target) = cube_view();
    let textures = RenderTextures::new(
        [
            ("view".to_owned(), RenderTextureSize::Pixels(96, 64)),
            ("window-scale".to_owned(), RenderTextureSize::Scale(0.5)),
        ]
        .into(),
    )
    .unwrap();
    let scaled = textures.get("window-scale").unwrap().0;
    assert_eq!(textures.get("view").unwrap().0, target);
    world.insert_resource(textures);
    let green = Color::rgb(0.12, 0.45, 0.2);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let empty = renderer.read_render_texture(scaled).unwrap();
        assert_eq!((empty.width, empty.height), (160, 90));
        assert!(empty
            .pixels
            .iter()
            .all(|pixel| *pixel == [0.0, 0.0, 0.0, 1.0]));
        let other = spawn_camera(
            &mut world,
            TextureCamera3D {
                order: 2,
                clear: CameraClear::Color(green),
                ..TextureCamera3D::new(scaled)
            },
            Vec3::new(15.0, 0.0, 4.0),
        );

        let frame = FrameDesc::extract(&world);
        let main = renderer.render_to_rgba8(&frame, None).unwrap();
        let mut reference = frame.clone();
        reference.views.clear();
        assert_eq!(main, renderer.render_to_rgba8(&reference, None).unwrap());
        let fixed = renderer.read_render_texture(target).unwrap();
        let second = renderer.read_render_texture(scaled).unwrap();
        close(
            center(&fixed),
            [
                if level == RenderLevel::Full { 1.5 } else { 1.0 },
                0.3,
                0.1,
                1.0,
            ],
        );
        close(center(&second), green.to_array());

        renderer.resize(640, 360).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        let second = renderer.read_render_texture(scaled).unwrap();
        assert_eq!((second.width, second.height), (320, 180));
        close(center(&second), green.to_array());
        let fixed = renderer.read_render_texture(target).unwrap();
        assert_eq!((fixed.width, fixed.height), (96, 64));
        world.despawn(other);
    }
}

#[test]
fn basic_ignores_texture_views_and_keeps_the_main_view() {
    let (world, _) = cube_view();
    let frame = FrameDesc::extract(&world);
    let mut renderer = phi_render_cpu::CpuRenderer::new(320, 180).unwrap();
    renderer.render(&frame, None).unwrap();
    let expected = renderer.rgba().to_vec();
    let mut reference = frame;
    reference.views.clear();
    reference.render_textures.clear();
    renderer.render(&reference, None).unwrap();
    assert_eq!(renderer.rgba(), expected);
}

#[test]
fn a_sky_camera_draws_even_when_the_scene_has_no_meshes() {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("sky".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap();
    let target = textures.get("sky").unwrap().0;
    world.insert_resource(textures);
    spawn_camera(&mut world, TextureCamera3D::new(target), Vec3::ZERO);
    let color = Color::rgb(0.15, 0.4, 0.2);
    world.insert_resource(Environment {
        sky_zenith: color,
        sky_horizon: color,
        ..Default::default()
    });
    let frame = FrameDesc::extract(&world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        close(
            center(&renderer.read_render_texture(target).unwrap()),
            color.to_array(),
        );
    }
}

fn save_picture(texture: &RenderTextureReadback, name: &str) {
    let Some(dir) = std::env::var_os("PHI_TEXTURE_CAMERA_CAPTURE_DIR") else {
        return;
    };
    let to_srgb = |value: f32| {
        let value = value.clamp(0.0, 1.0);
        let srgb = if value <= 0.0031308 {
            value * 12.92
        } else {
            1.055 * value.powf(1.0 / 2.4) - 0.055
        };
        (srgb * 255.0).round() as u8
    };
    let picture = image::RgbaImage::from_fn(texture.width, texture.height, |x, y| {
        let [r, g, b, a] = texture.pixels[(y * texture.width + x) as usize];
        image::Rgba([
            to_srgb(r),
            to_srgb(g),
            to_srgb(b),
            (a.clamp(0.0, 1.0) * 255.0).round() as u8,
        ])
    });
    picture.save(std::path::Path::new(&dir).join(name)).unwrap();
}

#[test]
fn a_texture_camera_clips_the_wall_in_front_of_an_oblique_world_plane() {
    use phi_scene::ClipPlane;
    let (mut world, original) = cube_view();
    let textures = RenderTextures::new(
        [
            ("view".to_owned(), RenderTextureSize::Pixels(320, 180)),
            (
                "view-clipped".to_owned(),
                RenderTextureSize::Pixels(320, 180),
            ),
        ]
        .into(),
    )
    .unwrap();
    assert_eq!(textures.get("view").unwrap().0, original);
    let clipped = textures.get("view-clipped").unwrap().0;
    world.insert_resource(textures);

    let wall = world.spawn();
    world.insert_component(
        wall,
        Transform3D {
            position: Vec3::new(0.0, 0.0, 2.0),
            scale: Vec3::new(2.5, 2.5, 0.1),
            ..Default::default()
        },
    );
    world.insert_component(
        wall,
        Mesh3D::new(
            MeshShape3D::Cube,
            Material3D::emissive(Color::rgb(0.1, 0.8, 0.2), 1.0),
        ),
    );
    let camera = spawn_camera(
        &mut world,
        TextureCamera3D {
            clear: CameraClear::Color(Color::BLACK),
            clip_plane: Some(ClipPlane {
                point: Vec3::new(0.0, 0.0, 1.0),
                normal: Vec3::new(0.5, 0.0, -1.0),
            }),
            ..TextureCamera3D::new(clipped)
        },
        Vec3::new(0.0, 0.0, 4.0),
    );

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        let main = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let before = renderer.read_render_texture(original).unwrap();
        let after = renderer.read_render_texture(clipped).unwrap();
        close(center(&before), [0.1, 0.8, 0.2, 1.0]);
        close(
            center(&after),
            [
                if level == RenderLevel::Full { 1.5 } else { 1.0 },
                0.3,
                0.1,
                1.0,
            ],
        );
        close(after.pixels[0], [0.0, 0.0, 0.0, 1.0]);
        save_picture(&before, &format!("{level:?}-clip-before.png"));
        save_picture(&after, &format!("{level:?}-clip-after.png"));

        let previous = world
            .get_component_mut::<TextureCamera3D>(camera)
            .unwrap()
            .clip_plane
            .take();
        assert_eq!(
            main,
            renderer
                .render_to_rgba8(&FrameDesc::extract(&world), None)
                .unwrap()
        );
        assert_eq!(
            renderer.read_render_texture(clipped).unwrap().pixels,
            before.pixels
        );
        world
            .get_component_mut::<TextureCamera3D>(camera)
            .unwrap()
            .clip_plane = previous;
    }
}

#[test]
fn an_invalid_clip_plane_keeps_the_last_texture_and_does_not_stop_the_main_view() {
    use phi_scene::ClipPlane;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let (mut world, target) = cube_view();
        let camera = world.query::<TextureCamera3D>()[0].0;
        let cube = world.query::<Mesh3D>()[0].0;
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        let first = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let before = renderer.read_render_texture(target).unwrap();
        world
            .get_component_mut::<Mesh3D>(cube)
            .unwrap()
            .material
            .emissive = Color::rgb(0.05, 0.4, 0.1);
        for z in [-1000.0, 5.0] {
            world
                .get_component_mut::<TextureCamera3D>(camera)
                .unwrap()
                .clip_plane = Some(ClipPlane {
                point: Vec3::new(0.0, 0.0, z),
                normal: Vec3::NEG_Z,
            });
            let main = renderer
                .render_to_rgba8(&FrameDesc::extract(&world), None)
                .unwrap();
            assert_ne!(main, first);
            assert_eq!(
                renderer.read_render_texture(target).unwrap().pixels,
                before.pixels
            );
        }
        world
            .get_component_mut::<TextureCamera3D>(camera)
            .unwrap()
            .clip_plane = Some(ClipPlane {
            point: Vec3::new(0.0, 0.0, 1.0),
            normal: Vec3::NEG_Z,
        });
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        close(
            center(&renderer.read_render_texture(target).unwrap()),
            [0.1, 0.8, 0.2, 1.0],
        );
    }
}
