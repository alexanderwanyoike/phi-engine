use std::collections::BTreeMap;

use phi_core::{Color, World};
use phi_scene::DebugLines;

use super::body::{body_type, BodyInput};
use super::compound_colliders::collect_parts;
use super::dim::rapier::dynamics::{RigidBodyBuilder, RigidBodySet};
use super::dim::rapier::geometry::ColliderSet;
use super::dim::rapier::math::Vector;
use super::dim::rapier::pipeline::{
    DebugColor, DebugRenderBackend, DebugRenderMode, DebugRenderObject, DebugRenderPipeline,
    DebugRenderStyle,
};
use super::dim::{self, rapier_math};
use super::physics_world::PhysicsWorld;
use crate::PhysicsSettings;

pub(crate) fn collect(world: &World) -> Option<DebugLines> {
    let settings = world.get_resource::<PhysicsSettings>()?;
    if !settings.debug_view {
        return None;
    }

    // An edit can change the scene before Rapier takes another step.
    let mut bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let physics = world.get_resource::<PhysicsWorld>();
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
    let (parts, _) = collect_parts(world, &mut inputs);
    for (index, (entity, input)) in inputs {
        let Some(parts) = parts.get(&index) else {
            continue;
        };
        let mut body = RigidBodyBuilder::new(body_type(input.settings.kind))
            .pose(rapier_math::pose(input.world_pose))
            .build();
        if let Some(simulated) = physics.and_then(|physics| physics.body(entity)) {
            *body.activation_mut() = *simulated.activation();
        }
        let parent = bodies.insert(body);
        for collider in parts
            .iter()
            .filter_map(|part| part.builder(&settings.layers))
        {
            colliders.insert_with_parent(collider, parent, &mut bodies);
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
        dim::add_line(self.0, start, end, linear_colour(color));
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
