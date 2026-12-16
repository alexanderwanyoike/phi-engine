use crate::sun_projection::SunView;
use phi_core::{Vec2, Vec3, World};
use phi_render::{Camera3DDesc, FrameDesc};

use crate::sun_projection::SunProjection;

#[test]
fn the_sun_normal_bias_uses_the_texel_diagonal() {
    let projection = SunProjection {
        clip_from_world: phi_core::Mat4::IDENTITY,
        texel_size: 0.25,
    };
    let bias = projection.normal_offset(1.8);
    assert!((bias - 0.6363961).abs() < 0.000001);
}

#[test]
fn the_sun_projection_contains_both_ends_of_the_camera_view() {
    let camera = Camera3DDesc {
        layer_mask: Default::default(),
        position: Vec3::new(2.0, 1.0, 3.0),
        target: Vec3::new(2.0, 1.0, 2.0),
        up: Vec3::Y,
        fov_y_degrees: 60.0,
        near: 0.1,
        far: 20.0,
    };
    let aspect = 2.0;
    let z = camera.near..camera.far;
    let frame = FrameDesc {
        camera_3d: camera,
        ..FrameDesc::extract(&World::new())
    };
    let projection = SunView::new(&frame, aspect)
        .unwrap()
        .fit(z.clone(), 1024)
        .unwrap();

    for distance in [z.start, z.end] {
        let half_height = distance * (camera.fov_y_degrees.to_radians() * 0.5).tan();
        for corner in [
            Vec2::ONE,
            -Vec2::ONE,
            Vec2::new(1.0, -1.0),
            Vec2::new(-1.0, 1.0),
        ] {
            let world = camera.position
                + Vec3::new(
                    corner.x * half_height * aspect,
                    corner.y * half_height,
                    -distance,
                );
            let clip = projection.clip_from_world.project_point3(world);
            assert!(
                clip.x.abs().max(clip.y.abs()) <= 1.0,
                "{world:?} -> {clip:?}"
            );
            assert!((0.0..=1.0).contains(&clip.z), "{world:?} -> {clip:?}");
        }
    }
}
