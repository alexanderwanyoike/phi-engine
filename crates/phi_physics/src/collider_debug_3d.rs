use phi_core::{Color, Vec3, World};
use phi_scene::{DebugLine3D, DebugLines};
use rapier3d::dynamics::{RigidBodyBuilder, RigidBodySet};
use rapier3d::geometry::ColliderSet;
use rapier3d::math::Vector;
use rapier3d::pipeline::{
    DebugColor, DebugRenderBackend, DebugRenderMode, DebugRenderObject, DebugRenderPipeline,
    DebugRenderStyle,
};

use crate::body_3d::{body_type, BodyInput};
use crate::collider_3d::collider;
use crate::physics_world_3d::PhysicsWorld3D;
use crate::{rapier_math, PhysicsSettings};

pub(crate) fn collect(world: &World) -> Option<DebugLines> {
    if !world.get_resource::<PhysicsSettings>()?.debug_view {
        return None;
    }

    // An edit can change the scene before Rapier takes another step.
    let mut bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let physics = world.get_resource::<PhysicsWorld3D>();
    for entity in world.entities() {
        let Some(input) = BodyInput::read(world, entity) else {
            continue;
        };
        let Some(data) = input.collider else {
            continue;
        };
        let mut body = RigidBodyBuilder::new(body_type(input.settings.kind))
            .pose(rapier_math::pose(input.transform))
            .build();
        if let Some(simulated) = physics.and_then(|physics| physics.body(entity)) {
            *body.activation_mut() = *simulated.activation();
        }
        let parent = bodies.insert(body);
        colliders.insert_with_parent(
            collider(entity, data, input.transform.scale),
            parent,
            &mut bodies,
        );
    }
    let mut lines = DebugLines::default();
    DebugRenderPipeline::new(
        DebugRenderStyle::default(),
        DebugRenderMode::COLLIDER_SHAPES,
    )
    .render_colliders(&mut LineCollector(&mut lines), &bodies, &colliders);
    Some(lines)
}

struct LineCollector<'a>(&'a mut DebugLines);

impl DebugRenderBackend for LineCollector<'_> {
    fn draw_line(
        &mut self,
        _: DebugRenderObject<'_>,
        start: Vector,
        end: Vector,
        color: DebugColor,
    ) {
        self.0.lines_3d.push(DebugLine3D {
            start: Vec3::from_array(start.to_array()),
            end: Vec3::from_array(end.to_array()),
            color: linear_colour(color),
        });
    }
}

fn linear_colour([hue, saturation, lightness, opacity]: DebugColor) -> Color {
    // Rapier gives CSS HSL values. The scene uses linear RGB.
    let amplitude = saturation * lightness.min(1.0 - lightness);
    let channel = |offset: f32| {
        let phase = (offset + hue / 30.0).rem_euclid(12.0);
        let srgb = lightness - amplitude * (phase - 3.0).min(9.0 - phase).clamp(-1.0, 1.0);
        if srgb <= 0.04045 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    };
    Color::rgba(channel(0.0), channel(8.0), channel(4.0), opacity)
}
