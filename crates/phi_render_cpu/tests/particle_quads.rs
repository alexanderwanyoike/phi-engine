//! Streaks and flat quads of 3D particles lie in the world, so Basic draws each part of them at
//! its own depth.

use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_render_cpu::CpuRenderer;
use phi_scene::{
    Camera3D, Environment, Material3D, Mesh3D, MeshShape3D, ParticleBlend, ParticleDraw,
    ParticleInstance, ParticleLook, ParticlePlace, ParticleQuadKind, Shape2D,
};

const SIZE: u32 = 128;
const FLOOR: ParticleQuadKind = ParticleQuadKind::Flat {
    x: Vec3::X,
    y: Vec3::Z,
};

/// A black world with a camera at (0, 0, 5) that looks at the origin.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 5.0),
        target: Vec3::ZERO,
        fov_y_degrees: 60.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        fog_color: Color::BLACK,
        ..Default::default()
    });
    world
}

/// Draws the world with one white square particle and gives the red value of the pixels in the
/// middle column.
fn draw(mut world: World, quad: ParticleQuadKind, particle: ParticleInstance) -> Vec<u8> {
    let entity = world.spawn();
    let mut frame = FrameDesc::extract(&world);
    // Bloom gives light to the pixels around the quad.
    frame.post.bloom_enabled = false;
    frame.particles.layer_bits = vec![1];
    frame.particles.draws.instances = vec![ParticleInstance {
        color: [1.0; 4],
        ..particle
    }];
    frame.particles.draws.draws = vec![ParticleDraw {
        entity,
        emitter: 0,
        place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
        blend: ParticleBlend::Alpha,
        look: ParticleLook::Shape(Shape2D::Quad),
        quad,
        flipbook: None,
        emissive: 1.0,
        soft_distance: 0.0,
        instances: 0..1,
    }];
    let mut renderer = CpuRenderer::new(SIZE, SIZE).expect("CPU renderer");
    renderer.render(&frame, None).expect("draw the particle");
    (0..SIZE)
        .map(|row| renderer.rgba()[4 * (row * SIZE + SIZE / 2) as usize])
        .collect()
}

#[test]
fn a_streak_that_ends_behind_the_camera_draws_its_visible_part() {
    let streak = ParticleInstance {
        position_size: [0.0, -1.0, 4.0, 0.5],
        axis_rotation: [0.0, 0.0, 12.0, 0.0],
        ..Default::default()
    };
    let column = draw(world(), ParticleQuadKind::Velocity, streak);
    assert!(column[SIZE as usize - 4] > 200, "the near part: {column:?}");
    assert!(column[84] > 200, "the far part: {column:?}");
    assert!(column[50] < 20, "above the streak: {column:?}");
}

#[test]
fn a_flat_quad_through_a_wall_draws_only_its_part_in_front() {
    let mut world = world();
    let wall = world.spawn();
    world.insert_component(wall, Transform3D::default());
    let black = Material3D::pbr(Color::BLACK, 0.0, 1.0);
    world.insert_component(wall, Mesh3D::new(MeshShape3D::Cube, black));
    world.get_component_mut::<Transform3D>(wall).unwrap().scale = Vec3::new(20.0, 20.0, 0.1);
    let floor = ParticleInstance {
        position_size: [0.0, -1.0, -0.5, 6.0],
        ..Default::default()
    };
    let column = draw(world, FLOOR, floor);
    // The wall cuts the quad at a slope of 1 / 5 below the middle, near row 86.
    assert!(column[92] > 200, "in front of the wall: {column:?}");
    assert!(column[80] < 20, "behind the wall: {column:?}");
}

#[test]
fn fog_hides_the_far_part_of_a_flat_quad_more_than_its_near_part() {
    let mut world = world();
    world.get_resource_mut::<Environment>().unwrap().fog_density = 0.2;
    let floor = ParticleInstance {
        position_size: [0.0, -1.0, -4.0, 17.6],
        ..Default::default()
    };
    let column = draw(world, FLOOR, floor);
    let (near, far) = (column[SIZE as usize - 8], column[76]);
    assert!(near > far + 60 && far > 0, "near {near}, far {far}");
}
