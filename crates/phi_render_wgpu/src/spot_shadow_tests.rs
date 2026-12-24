use phi_core::{Vec3, World};
use phi_render::{
    FrameDesc, RenderLevel, ShadowQuality, ShadowedLightLimit, SpotCone, SpotLightDesc,
};
use phi_scene::LayerMask;

use crate::shadow_atlas_layout::ShadowAtlasLayout;
use crate::spot_shadow::{selected_spot_lights, SpotProjection};

fn light(position: Vec3) -> SpotLightDesc {
    SpotLightDesc {
        position,
        direction: Vec3::new(-0.3, -0.7, 0.4).normalize(),
        color: phi_core::Color::WHITE,
        intensity: 8.0,
        range: 12.0,
        cone: SpotCone::new(0.25, 0.5),
        shadows: true,
        shadow_depth_bias: 0.02,
        shadow_normal_bias: 1.8,
        shadow_caster_mask: LayerMask::ALL,
    }
}

#[test]
fn a_spot_shadow_projection_contains_the_outer_cone() {
    let light = light(Vec3::new(1.0, 2.0, 3.0));
    let projection = SpotProjection::fit(&light, 256, ShadowQuality::High).unwrap();
    let clip = projection
        .clip_from_world
        .project_point3(light.position + light.direction * 4.0);
    assert!(clip.x.abs() < 0.00001, "{clip:?}");
    assert!(clip.y.abs() < 0.00001, "{clip:?}");
    let tangent = light.direction.cross(Vec3::Y).normalize();
    let edge = light.position + light.direction * 4.0 + tangent * (4.0 * 0.5_f32.tan());
    let clip = projection.clip_from_world.project_point3(edge);
    assert!(clip.x.abs().max(clip.y.abs()) <= 1.0);
    assert!((0.0..1.0).contains(&clip.z));
    assert!(projection.normal_offset_per_unit > 0.0);
}

#[test]
fn spot_shadows_choose_the_nearest_emitting_lights_up_to_the_limit() {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = Vec3::ZERO;
    for x in [9.0, 5.0, 8.0, 3.0, 2.0, 1.0, 4.0, 6.0, 7.0] {
        let mut candidate = light(Vec3::new(x, 0.0, 0.0));
        candidate.shadows = x != 1.0;
        frame.spot_lights.push(candidate);
    }
    let positions = |frame: &FrameDesc, level| {
        selected_spot_lights(frame, level)
            .into_iter()
            .map(|i| frame.spot_lights[i].position.x as i32)
            .collect::<Vec<_>>()
    };
    assert_eq!(positions(&frame, RenderLevel::Standard), [2, 3, 4, 5]);
    assert_eq!(
        positions(&frame, RenderLevel::Full),
        [2, 3, 4, 5, 6, 7, 8, 9]
    );
    frame.camera_3d.position.x = 10.0;
    frame.graphics.max_shadowed_spot_lights = ShadowedLightLimit::try_from(2).unwrap();
    assert_eq!(positions(&frame, RenderLevel::Standard), [9, 8]);
    assert!(positions(&frame, RenderLevel::Basic).is_empty());
}

#[test]
fn spot_slots_stay_after_all_reserved_point_faces() {
    for (level, count) in [(RenderLevel::Full, 8), (RenderLevel::Standard, 4)] {
        let layout = ShadowAtlasLayout::new(level, Default::default(), 8192);
        let last_point = layout.point_slot(count - 1, 5).unwrap();
        let mut spots = Vec::new();
        for light in 0..count {
            let slot = layout.spot_slot(light).unwrap();
            assert!(
                slot.origin[1] > last_point.origin[1]
                    || (slot.origin[1] == last_point.origin[1]
                        && slot.origin[0] >= last_point.origin[0] + last_point.side)
            );
            assert!(slot.origin[0] + slot.side <= layout.side());
            assert!(slot.origin[1] + slot.side <= layout.side());
            assert!(!spots.contains(&slot.origin));
            spots.push(slot.origin);
        }
        assert!(layout.spot_slot(count).is_none());
    }
}

#[test]
fn a_large_finite_normal_bias_keeps_the_shadow_projection_on_small_atlases() {
    let mut light = light(Vec3::new(1.0, 2.0, 3.0));
    light.shadow_normal_bias = 10.0;
    for resolution in [25, 32] {
        let projection = SpotProjection::fit(&light, resolution, ShadowQuality::High)
            .expect("a finite bias must not disable the shadow");
        assert!(projection.clip_from_world.is_finite());
        assert!(projection.normal_offset_per_unit.is_finite());
        assert!(projection.normal_offset_per_unit > 0.0);
    }
}

#[test]
fn a_wide_cone_keeps_a_front_facing_receiver_in_front_of_the_light() {
    let mut light = light(Vec3::new(1.0, 2.0, 3.0));
    light.cone = SpotCone::new(0.25, 89_f32.to_radians());
    for resolution in [25, 32, 256] {
        let projection = SpotProjection::fit(&light, resolution, ShadowQuality::High).unwrap();
        let receiver = light.position + light.direction * 4.0;
        let offset = receiver - light.direction * projection.normal_offset_per_unit * 4.0;
        assert!(
            (offset - light.position).dot(light.direction) > 0.0,
            "receiver behind the light at resolution {resolution}",
        );
    }
}

#[test]
fn an_invalid_near_light_cannot_use_a_valid_light_shadow_slot() {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = Vec3::ZERO;
    frame.graphics.max_shadowed_spot_lights = ShadowedLightLimit::try_from(1).unwrap();
    let mut invalid = light(Vec3::X);
    invalid.shadow_normal_bias = f32::NAN;
    frame.spot_lights.push(invalid);
    frame.spot_lights.push(light(Vec3::X * 2.0));
    assert_eq!(selected_spot_lights(&frame, RenderLevel::Standard), [1]);
}

#[test]
fn a_spot_light_with_no_caster_layers_leaves_its_shadow_slot_to_a_farther_light() {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = Vec3::ZERO;
    let mut near = light(Vec3::X);
    near.shadow_caster_mask = phi_scene::ViewLayerNames::default()
        .mask(&phi_scene::ViewLayerSelection::Names(Vec::new()))
        .unwrap();
    frame.spot_lights.push(near);
    frame.spot_lights.push(light(Vec3::X * 2.0));
    frame.graphics.max_shadowed_spot_lights = ShadowedLightLimit::try_from(1).unwrap();
    assert_eq!(selected_spot_lights(&frame, RenderLevel::Standard), [1]);
}
