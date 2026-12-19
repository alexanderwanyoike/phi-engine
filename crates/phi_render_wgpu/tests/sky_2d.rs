//! The gradient sky of a 2D camera with `clear: "sky"`.

use phi_core::{Color, Transform3D, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera2D, CameraClear, Material3D, Mesh3D, MeshShape3D, PostProcessSettings};

const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    world.insert_resource(Camera2D {
        clear: CameraClear::Sky,
        ..Default::default()
    });
    world
}

#[test]
fn a_2d_sky_with_no_game_sky_is_the_screen_gradient_of_3d() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut world = world();
        let two_d = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        // A cube far below the camera, so the frame draws the 3D sky and no mesh shows.
        let cube = world.spawn();
        world.insert_component(cube, Transform3D::from_xyz(0.0, -500.0, 0.0));
        world.insert_component(
            cube,
            Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::BLACK, 0.0, 1.0)),
        );
        let three_d = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();

        assert!(
            two_d == three_d,
            "{level:?}: the 2D sky is not the 3D gradient"
        );
    }
}
