//! Headless pictures of a mesh and the point lights of its light list.

use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, PointLightDesc};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera3D, DirectionalLight, LayerMask, Material3D, Mesh3D, MeshShape3D};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 90;

fn frame_with_a_cube(point_lights: Vec<PointLightDesc>) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 1.5, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::from_xyz(0.0, 0.0, 0.0));
    world.insert_component(cube, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    FrameDesc {
        point_lights,
        ..FrameDesc::extract(&world)
    }
}

fn light(position: Vec3) -> PointLightDesc {
    PointLightDesc {
        position,
        color: Color::rgb(1.0, 0.7, 0.4),
        intensity: 6.0,
        radius: 4.0,
        shadows: false,
        shadow_depth_bias: 0.08,
        shadow_normal_bias: 0.6,
        shadow_caster_mask: LayerMask::ALL,
    }
}

fn render(frame: &FrameDesc) -> Vec<u8> {
    let mut renderer = HeadlessRenderer::new(WIDTH, HEIGHT).expect("headless renderer");
    renderer.render_to_rgba8(frame, None).expect("a frame")
}

#[test]
fn a_light_after_the_first_16_lights_the_mesh_that_it_reaches() {
    let near = light(Vec3::new(0.0, 1.2, 1.2));
    let mut lights: Vec<PointLightDesc> = (0..16)
        .map(|i| light(Vec3::new(100.0 + i as f32 * 10.0, 0.0, 0.0)))
        .collect();
    lights.push(near);

    let unlit = render(&frame_with_a_cube(Vec::new()));
    let only_near = render(&frame_with_a_cube(vec![near]));
    let all = render(&frame_with_a_cube(lights));

    assert_ne!(only_near, unlit, "the near light must light the cube");
    assert!(
        all == only_near,
        "the 17th light must light the cube as when it is the only light"
    );
}
