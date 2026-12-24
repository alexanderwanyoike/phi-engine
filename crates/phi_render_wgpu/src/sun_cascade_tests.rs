use crate::sun_projection::SunView;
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
    let fit = |frame: &FrameDesc| {
        SunView::new(frame, 1.0)
            .unwrap()
            .fit(0.1..10.0, 1024)
            .unwrap()
    };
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

#[test]
fn the_smallest_full_slot_contains_the_frustum_after_snapping() {
    let mut frame = FrameDesc::extract(&World::new());
    frame.sun.direction = Vec3::new(0.49026124, -0.87157554, 0.0);
    let camera = &mut frame.camera_3d;
    camera.position = Vec3::new(0.87157554, 0.49026124, 0.0) * 0.35;
    camera.target = camera.position + Vec3::NEG_Z;
    camera.up = Vec3::Y;
    camera.fov_y_degrees = 60.0;
    let aspect = 16.0 / 9.0;
    let half_height = 10.0 * 30.0_f32.to_radians().tan();
    let far_corner = camera.position + Vec3::new(half_height * aspect, half_height, -10.0);

    let projection = SunView::new(&frame, aspect)
        .unwrap()
        .fit(0.1..10.0, 64)
        .unwrap();
    let clip = projection.clip_from_world.project_point3(far_corner);

    assert!(
        clip.x.abs().max(clip.y.abs()) <= 1.0,
        "snapping clipped the far corner: {clip:?}"
    );
}

#[test]
fn the_smallest_full_slot_contains_biased_receivers_and_filter_taps() {
    let mut frame = FrameDesc::extract(&World::new());
    frame.sun.direction = Vec3::new(0.49026124, -0.87157554, 0.0);
    frame.sun.shadow_normal_bias = 1.8;
    let camera = &mut frame.camera_3d;
    camera.position = Vec3::new(0.87157554, 0.49026124, 0.0) * 0.35;
    camera.target = camera.position + Vec3::NEG_Z;
    camera.up = Vec3::Y;
    camera.fov_y_degrees = 60.0;
    let aspect = 16.0 / 9.0;
    let distance = 9.999;
    let half_height = distance * 30.0_f32.to_radians().tan() * 0.995;
    let receiver = camera.position + Vec3::new(half_height * aspect, half_height, -distance);
    let resolution = 64;
    let projection = SunView::new(&frame, aspect)
        .unwrap()
        .fit(0.1..10.0, resolution)
        .unwrap();
    let offset = Vec3::Y * projection.normal_offset(frame.sun.shadow_normal_bias)
        - frame.sun.direction.normalize() * frame.sun.shadow_depth_bias;
    let clip = projection.clip_from_world.project_point3(receiver + offset);
    let filter_margin = 2.5 * 2.0 / resolution as f32;

    assert!(
        clip.x.abs().max(clip.y.abs()) <= 1.0 - filter_margin,
        "biased receiver or Gaussian filter crosses the slot edge: {clip:?}"
    );
}

#[test]
fn the_sun_cascades_share_one_scan_of_the_shadow_casters() {
    use crate::sun_projection::CASTER_READS;
    use phi_core::{Transform3D, World};
    use phi_render::{FrameDesc, RenderLevel, ShadowQuality};
    use phi_scene::{Material3D, Mesh3D, MeshShape3D};
    let mut world = World::new();
    for _ in 0..3 {
        let id = world.spawn();
        world.insert_component(id, Transform3D::default());
        world.insert_component(id, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    }
    let mut frame = FrameDesc::extract(&world);
    frame.meshes[0].not_shadow_caster = true;
    frame.sun.shadows = true;
    frame.graphics.shadow_quality = ShadowQuality::High;
    let mut renderer =
        crate::HeadlessRenderer::new_with_level(32, 32, Some(RenderLevel::Standard)).unwrap();
    CASTER_READS.set(0);
    renderer.render_to_rgba8(&frame, None).unwrap();
    assert_eq!(CASTER_READS.get(), 2);
}

#[test]
fn the_sun_depth_range_reads_the_casters_of_the_sun_mask_only() {
    use crate::sun_projection::CASTER_READS;
    use phi_core::{Transform3D, World};
    use phi_render::{FrameDesc, RenderLevel, ShadowQuality};
    use phi_scene::{Material3D, Mesh3D, MeshShape3D, ViewLayerNames, ViewLayerSelection};
    let mut world = World::new();
    for _ in 0..3 {
        let id = world.spawn();
        world.insert_component(id, Transform3D::default());
        world.insert_component(id, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    }
    let mut frame = FrameDesc::extract(&world);
    let names = ViewLayerNames::new(vec!["hidden".to_owned(), "shown".to_owned()]).unwrap();
    frame.meshes[1].layer_bit = names.layer("hidden").unwrap().bit();
    frame.meshes[2].layer_bit = names.layer("shown").unwrap().bit();
    frame.sun.shadows = true;
    frame.sun.shadow_caster_mask = names
        .mask(&ViewLayerSelection::Names(vec![
            "default".to_owned(),
            "shown".to_owned(),
        ]))
        .unwrap();
    frame.point_lights.push(phi_render::PointLightDesc {
        position: phi_core::Vec3::new(0.0, 3.0, 0.0),
        color: phi_core::Color::WHITE,
        intensity: 10.0,
        radius: 8.0,
        shadows: true,
        shadow_depth_bias: 0.08,
        shadow_normal_bias: 0.6,
        shadow_caster_mask: names
            .mask(&ViewLayerSelection::Names(vec!["default".to_owned()]))
            .unwrap(),
    });
    frame.graphics.shadow_quality = ShadowQuality::High;
    let mut renderer =
        crate::HeadlessRenderer::new_with_level(32, 32, Some(RenderLevel::Standard)).unwrap();
    CASTER_READS.set(0);
    renderer.render_to_rgba8(&frame, None).unwrap();
    // Mesh 2 is outside the point light mask but still casts for the sun.
    assert_eq!(CASTER_READS.get(), 2, "the mesh outside the sun mask");
}
