use phi_core::{Vec3, World};
use phi_render::{FrameDesc, RenderLevel, ShadowedLightLimit};
use phi_scene::PointLight;

use crate::point_shadow::{point_shadow_projections, selected_point_lights, POINT_FACE_AXES};
use crate::shadow_atlas_layout::ShadowAtlasLayout;

#[test]
fn each_point_light_face_projects_its_major_axis_to_the_centre() {
    let position = Vec3::new(1.2, 2.5, -3.0);
    let views = point_shadow_projections(position, 12.0);
    for (axis, projection) in POINT_FACE_AXES.into_iter().zip(views) {
        let clip = projection.project_point3(position + axis * 4.0);
        assert!(clip.x.abs() < 0.00001, "{axis:?} {clip:?}");
        assert!(clip.y.abs() < 0.00001, "{axis:?} {clip:?}");
        assert!((0.0..=1.0).contains(&clip.z));
    }
}

#[test]
fn the_nearest_shadowed_lights_follow_the_camera_and_limit() {
    let mut world = World::new();
    for x in [9.0, 5.0, 8.0, 3.0, 2.0, 1.0, 4.0, 6.0, 7.0] {
        let light = world.spawn();
        world.insert_component(light, phi_core::Transform3D::from_xyz(x, 0.0, 0.0));
        world.insert_component(
            light,
            PointLight {
                shadows: x != 1.0,
                ..PointLight::new(phi_core::Color::WHITE, 5.0, 8.0)
            },
        );
    }
    let mut frame = FrameDesc::extract(&world);
    frame.camera_3d.position = Vec3::ZERO;

    let positions = |frame: &FrameDesc, level| {
        selected_point_lights(frame, level)
            .into_iter()
            .map(|i| frame.point_lights[i].position.x as i32)
            .collect::<Vec<_>>()
    };
    assert_eq!(positions(&frame, RenderLevel::Standard), [2, 3, 4, 5]);
    assert_eq!(
        positions(&frame, RenderLevel::Full),
        [2, 3, 4, 5, 6, 7, 8, 9]
    );
    frame.camera_3d.position.x = 10.0;
    assert_eq!(positions(&frame, RenderLevel::Standard), [9, 8, 7, 6]);
    frame.graphics.max_shadowed_point_lights = ShadowedLightLimit::try_from(2).unwrap();
    assert_eq!(positions(&frame, RenderLevel::Standard), [9, 8]);
    assert!(positions(&frame, RenderLevel::Basic).is_empty());
}

#[test]
fn six_faces_fit_in_the_atlas_for_every_shadowed_point_light() {
    for (level, count) in [(RenderLevel::Full, 8), (RenderLevel::Standard, 4)] {
        let layout = ShadowAtlasLayout::new(level, Default::default(), 8192);
        let sun_bottom = layout.sun_slot(0).unwrap().side;
        let mut slots = Vec::new();
        for light in 0..count {
            for face in 0..6 {
                let slot = layout.point_slot(light, face).unwrap();
                assert!(slot.origin[1] >= sun_bottom);
                assert!(slot.origin[0] + slot.side <= layout.side());
                assert!(slot.origin[1] + slot.side <= layout.side());
                for previous in &slots {
                    let previous: &crate::shadow_atlas_layout::ShadowSlot = previous;
                    assert!(
                        previous.origin[0] + previous.side <= slot.origin[0]
                            || slot.origin[0] + slot.side <= previous.origin[0]
                            || previous.origin[1] + previous.side <= slot.origin[1]
                            || slot.origin[1] + slot.side <= previous.origin[1]
                    );
                }
                slots.push(slot);
            }
        }
        assert!(layout.point_slot(count, 0).is_none());
    }
}

#[test]
fn a_point_light_with_no_caster_layers_leaves_its_shadow_slot_to_a_farther_light() {
    let mut world = World::new();
    for x in [1.0, 2.0] {
        let light = world.spawn();
        world.insert_component(light, phi_core::Transform3D::from_xyz(x, 0.0, 0.0));
        world.insert_component(
            light,
            PointLight {
                shadows: true,
                ..PointLight::new(phi_core::Color::WHITE, 5.0, 8.0)
            },
        );
    }
    let mut frame = FrameDesc::extract(&world);
    frame.camera_3d.position = Vec3::ZERO;
    let near = frame
        .point_lights
        .iter()
        .position(|light| light.position.x == 1.0)
        .unwrap();
    frame.point_lights[near].shadow_caster_mask = phi_scene::ViewLayerNames::default()
        .mask(&phi_scene::ViewLayerSelection::Names(Vec::new()))
        .unwrap();
    frame.graphics.max_shadowed_point_lights = ShadowedLightLimit::try_from(1).unwrap();
    assert_eq!(
        selected_point_lights(&frame, RenderLevel::Standard),
        [1 - near]
    );
}
