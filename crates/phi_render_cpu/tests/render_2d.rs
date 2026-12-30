use phi_core::{Color, Transform2D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_cpu::CpuRenderer;
use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D};

const CYAN: Color = Color::rgb(0.08, 0.92, 1.0);

#[test]
fn the_half_size_scene_draws_a_sprite_and_bloom_at_output_size() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::from_xy(0.0, 0.0).with_scale(2.5, 2.5));
    world.insert_component(
        entity,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(CYAN, 3.2, Shape2D::Circle)
        },
    );
    let mut frame = FrameDesc::extract(&world);
    let mut renderer = CpuRenderer::new(320, 180).expect("CPU renderer");
    assert_eq!(renderer.scene_dimensions(), (160, 90));
    assert_eq!(renderer.dimensions(), (320, 180));

    renderer.render(&frame, None).expect("bloom frame");
    let bloom = renderer.rgba().to_vec();
    let centre = (90 * 320 + 160) * 4;
    assert!(bloom[centre + 1] > 180 && bloom[centre + 2] > 180);
    frame.post = PostProcessSettings {
        bloom_enabled: false,
        ..frame.post
    };
    renderer.render(&frame, None).expect("frame without bloom");
    let outside = (90 * 320 + 185) * 4;
    assert!(
        bloom[outside + 1] > renderer.rgba()[outside + 1],
        "the bloom curve lights the pixels outside the sprite"
    );

    assert_eq!(renderer.stats().level, RenderLevel::Basic);
    assert_eq!(renderer.stats().pipelines_made_during_play, 0);
}

#[test]
fn an_empty_scene_draws_only_the_black_background() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    let mut frame = FrameDesc::extract(&world);
    frame.post.bloom_enabled = false;
    let mut renderer = CpuRenderer::new(80, 64).expect("CPU renderer");
    renderer.render(&frame, None).expect("empty scene");
    assert!(
        renderer
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| *pixel == [0, 0, 0, 255]),
        "the empty scene must contain only the camera background"
    );
}

#[test]
fn the_bloom_halo_falls_off_at_the_full_output_scale() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        half_height: 8.0,
        ..Default::default()
    });
    let light = world.spawn();
    world.insert_component(light, Transform2D::from_xy(0.0, 0.0).with_scale(0.65, 0.65));
    world.insert_component(
        light,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(CYAN, 10.0, Shape2D::Circle)
        },
    );
    let frame = FrameDesc::extract(&world);
    let mut renderer = CpuRenderer::new(256, 256).expect("CPU renderer");
    renderer.render(&frame, None).expect("bloom frame");

    let green_at = |offset: usize| renderer.rgba()[(128 * 256 + 128 + offset) * 4 + 1];
    let near = green_at(12);
    let far = green_at(56);
    assert!(
        near > 180,
        "expected a bright halo outside the lamp, got {near}"
    );
    assert!(
        u32::from(far) * 10 <= u32::from(near) * 3,
        "the halo is too wide: near {near}, far {far}"
    );
}

#[test]
fn a_2d_camera_that_clears_to_the_sky_draws_the_basic_gradient_behind_the_sprites() {
    use phi_core::Transform3D;
    use phi_scene::{CameraClear, Material3D, Mesh3D, MeshShape3D};

    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: CameraClear::Sky,
        ..Default::default()
    });
    let mut renderer = CpuRenderer::new(64, 48).expect("CPU renderer");
    renderer
        .render(&FrameDesc::extract(&world), None)
        .expect("2D frame");
    let two_d = renderer.rgba().to_vec();
    // A cube far below the camera, so the frame draws the 3D sky and no mesh shows.
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::from_xyz(0.0, -500.0, 0.0));
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::BLACK, 0.0, 1.0)),
    );
    renderer
        .render(&FrameDesc::extract(&world), None)
        .expect("3D frame");

    assert!(
        two_d == renderer.rgba(),
        "the 2D sky is not the gradient of the 3D sky"
    );
}

#[test]
fn a_half_height_below_the_limit_draws_as_the_limit_as_on_full_and_standard() {
    let picture = |half_height: f32| {
        let mut world = World::new();
        world.insert_resource(Camera2D {
            half_height,
            clear: phi_scene::CameraClear::Color(Color::BLACK),
            ..Default::default()
        });
        let entity = world.spawn();
        world.insert_component(entity, Transform2D::from_xy(0.1, 0.0).with_scale(0.2, 0.2));
        world.insert_component(
            entity,
            Sprite2D {
                shape_half_size: 0.82,
                ..Sprite2D::new(CYAN, 1.0, Shape2D::Quad)
            },
        );
        let mut renderer = CpuRenderer::new(64, 64).expect("CPU renderer");
        renderer
            .render(&FrameDesc::extract(&world), None)
            .expect("2D frame");
        renderer.rgba().to_vec()
    };

    assert!(picture(0.1) == picture(0.5), "the pictures differ");
}

#[test]
fn a_shape_sprite_fills_its_half_size_at_a_scale_of_1() {
    let row = |half_size: f32| {
        let mut world = World::new();
        world.insert_resource(Camera2D {
            half_height: 2.0,
            clear: phi_scene::CameraClear::Color(Color::BLACK),
            ..Default::default()
        });
        let entity = world.spawn();
        world.insert_component(entity, Transform2D::from_xy(0.0, 0.0));
        world.insert_component(
            entity,
            Sprite2D {
                shape_half_size: half_size,
                // No halo, so that only the shape lights the pixels.
                ..Sprite2D::new(CYAN, 0.8, Shape2D::Quad)
            },
        );
        let mut frame = FrameDesc::extract(&world);
        frame.post = PostProcessSettings {
            bloom_enabled: false,
            ..frame.post
        };
        let mut renderer = CpuRenderer::new(128, 128).expect("CPU renderer");
        renderer.render(&frame, None).expect("2D frame");
        let green = |world_x: f32| {
            let x = (64.0 + world_x * 32.0) as usize;
            renderer.rgba()[(64 * 128 + x) * 4 + 1]
        };
        (green(0.9), green(1.1), green(0.4), green(0.6))
    };

    let (inside, outside, _, _) = row(1.0);
    assert!(inside > 100, "the shape fills x = 0.9: {inside}");
    assert!(outside < 10, "the shape stops before x = 1.1: {outside}");
    let (_, _, inside, outside) = row(0.5);
    assert!(inside > 100, "the half size 0.5 fills x = 0.4: {inside}");
    assert!(
        outside < 10,
        "the half size 0.5 stops before x = 0.6: {outside}"
    );
}
