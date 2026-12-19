use phi_core::{Vec2, Vec3, World};
use phi_render::FrameDesc;

use super::SkyView;

const ASPECT: f32 = 16.0 / 9.0;

fn view(position: Vec3, target: Vec3) -> SkyView {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = position;
    frame.camera_3d.target = target;
    SkyView::view(&frame.camera_3d, ASPECT, &frame)
}

#[test]
fn the_centre_ray_of_a_view_is_the_camera_forward() {
    let (position, target) = (Vec3::new(3.0, 2.0, 5.0), Vec3::new(0.0, 1.0, -2.0));

    let ray = view(position, target).view_ray(Vec2::ZERO);

    let forward = (target - position).normalize();
    assert!(ray.abs_diff_eq(forward, 1e-5), "{ray} is not {forward}");
}

#[test]
fn a_move_of_the_camera_does_not_change_the_ray() {
    let (position, target) = (Vec3::new(3.0, 2.0, 5.0), Vec3::new(0.0, 1.0, -2.0));
    let moved = Vec3::new(40.0, -7.0, 12.5);
    let (here, there) = (
        view(position, target),
        view(position + moved, target + moved),
    );

    for ndc in [Vec2::ZERO, Vec2::new(-0.8, 0.6), Vec2::new(0.9, -0.95)] {
        assert_eq!(here.view_ray(ndc), there.view_ray(ndc), "at {ndc}");
    }
}
