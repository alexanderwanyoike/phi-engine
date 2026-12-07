use phi_core::{Vec2, Vec3, World};
use phi_render::FrameDesc;

use crate::sun_projection::{cascade_depths, SunProjection};

#[test]
fn the_sun_cascades_have_geometric_splits_and_twenty_percent_overlap() {
    let standard: Vec<_> = cascade_depths(2).collect();
    assert_eq!(standard, [0.1..10.0, 8.0..150.0]);

    let full: Vec<_> = cascade_depths(4).collect();
    let ratio = 15.0_f32.cbrt();
    assert_eq!(full.len(), 4);
    assert_eq!(full[0], 0.1..10.0);
    assert_eq!(full[3].end, 150.0);
    for pair in full.windows(2) {
        assert!((pair[1].end / pair[0].end - ratio).abs() < 0.00001);
        assert!((pair[1].start - 0.8 * pair[0].end).abs() < 0.00001);
    }
    assert!(cascade_depths(0).next().is_none());
}

#[test]
fn the_sun_projection_stays_on_its_texels_when_the_camera_moves() {
    let mut frame = FrameDesc::extract(&World::new());
    frame.sun.direction = Vec3::NEG_Z;
    frame.camera_3d.position = Vec3::ZERO;
    frame.camera_3d.target = Vec3::NEG_Z;
    let fit = |frame: &FrameDesc| SunProjection::fit(frame, 1.0, 0.1..10.0, 1024).unwrap();
    let first = fit(&frame);
    let uv = |projection: SunProjection| {
        let clip = projection
            .clip_from_world
            .project_point3(Vec3::new(1.0, 1.0, -4.0));
        Vec2::new(clip.x, clip.y)
    };

    let move_camera = |frame: &mut FrameDesc, distance| {
        frame.camera_3d.position.x += distance;
        frame.camera_3d.target.x += distance;
    };
    move_camera(&mut frame, first.texel_size * 0.25);
    assert_eq!(uv(first), uv(fit(&frame)));

    move_camera(&mut frame, first.texel_size);
    let shift = uv(first) - uv(fit(&frame));
    assert!((shift.x - 2.0 / 1024.0).abs() < 0.000001);
    assert_eq!(shift.y, 0.0);
}
