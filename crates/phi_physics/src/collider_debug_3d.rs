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
    let settings = world.get_resource::<PhysicsSettings>()?;
    if !settings.debug_view {
        return None;
    }

    // An edit can change the scene before Rapier takes another step.
    let mut bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let physics = world.get_resource::<PhysicsWorld3D>();
    for entity in world.entities() {
        let Ok(Some(input)) = BodyInput::read(world, entity) else {
            continue;
        };
        let Some(data) = input.collider else {
            continue;
        };
        let mut body = RigidBodyBuilder::new(body_type(input.settings.kind))
            .pose(rapier_math::pose(input.world_transform))
            .build();
        if let Some(simulated) = physics.and_then(|physics| physics.body(entity)) {
            *body.activation_mut() = *simulated.activation();
        }
        let parent = bodies.insert(body);
        colliders.insert_with_parent(
            collider(entity, data, input.world_transform.scale, &settings.layers),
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
    // The HSL sectors follow Palette 0.7.6 (MIT, copyright 2015 Erik Hedvall).
    let sector = hue.rem_euclid(360.0) / 60.0;
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let intermediate = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let offset = lightness - chroma * 0.5;
    let [red, green, blue] = match sector as u8 {
        1 => [intermediate, chroma, 0.0],
        2 => [0.0, chroma, intermediate],
        3 => [0.0, intermediate, chroma],
        4 => [intermediate, 0.0, chroma],
        5 => [chroma, 0.0, intermediate],
        _ => [chroma, intermediate, 0.0],
    };
    Color::from_srgba(red + offset, green + offset, blue + offset, opacity)
}
