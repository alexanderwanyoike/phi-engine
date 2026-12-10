use std::collections::BTreeMap;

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
use crate::compound_colliders_3d::{collect_compound_parts, ColliderPart};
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
    let mut inputs: BTreeMap<_, _> = world
        .entities()
        .into_iter()
        .filter_map(|entity| {
            BodyInput::read(world, entity)
                .ok()
                .flatten()
                .map(|input| (entity.index, (entity, input)))
        })
        .collect();
    let compound_parts = collect_compound_parts(world, &mut inputs);
    for (index, (entity, input)) in inputs {
        let compound = compound_parts.get(&index);
        let single = compound.is_none().then(|| {
            input.collider.map(|data| ColliderPart {
                entity,
                data,
                relative: phi_core::Transform3D::default().with_scale(input.world_transform.scale),
            })
        });
        let parts: &[ColliderPart<'_>] = match (compound, &single) {
            (Some(vec), _) => vec.as_slice(),
            (None, Some(Some(part))) => std::slice::from_ref(part),
            _ => continue,
        };
        let mut body = RigidBodyBuilder::new(body_type(input.settings.kind))
            .pose(rapier_math::pose(input.world_transform))
            .build();
        if let Some(simulated) = physics.and_then(|physics| physics.body(entity)) {
            *body.activation_mut() = *simulated.activation();
        }
        let parent = bodies.insert(body);
        for part in parts {
            colliders.insert_with_parent(part.builder(&settings.layers), parent, &mut bodies);
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use phi_core::Transform3D;
    use phi_scene::Collider3D;

    #[test]
    fn debug_lines_follow_the_scaled_collider_offset() {
        let mut world = World::new();
        world.insert_resource(PhysicsSettings {
            debug_view: true,
            ..Default::default()
        });
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform3D::from_xyz(2.0, 0.0, 0.0).with_scale(Vec3::splat(2.0)),
        );
        world.insert_component(
            entity,
            Collider3D {
                offset: Vec3::new(4.0, 0.0, 0.0),
                ..Default::default()
            },
        );
        let lines = collect(&world).unwrap().lines_3d;
        assert!(!lines.is_empty());
        let x = lines.iter().flat_map(|line| [line.start.x, line.end.x]);
        let min = x.clone().fold(f32::INFINITY, f32::min);
        let max = x.fold(f32::NEG_INFINITY, f32::max);
        assert_eq!((min, max), (9.0, 11.0));
    }
}
