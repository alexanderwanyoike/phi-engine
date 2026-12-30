use std::collections::{BTreeMap, HashMap};

use phi_core::{Color, World};
use phi_scene::{BodyKind, DebugLines};

use super::body::{body_type, BodyInput};
use super::compound_colliders::collect_parts;
use super::dim::rapier::dynamics::{RigidBodyBuilder, RigidBodyHandle, RigidBodySet};
use super::dim::rapier::geometry::ColliderSet;
use super::dim::rapier::math::Vector;
use super::dim::rapier::pipeline::{
    DebugColor, DebugRenderBackend, DebugRenderMode, DebugRenderObject, DebugRenderPipeline,
    DebugRenderStyle,
};
use super::dim::{self, rapier_math};
use super::joint_lines::add_joint_lines;
use super::physics_world::PhysicsWorld;
use crate::collider_kind::ColliderKind;
use crate::PhysicsSettings;

/// White, so that a joint differs from each kind of collider.
pub(crate) const JOINT_COLOUR: Color = Color::WHITE;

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
    let mut kinds = HashMap::new();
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
        kinds.insert(parent, (input.settings.kind, input.is_character));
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
    .render_colliders(
        &mut LineCollector {
            lines: &mut lines,
            bodies: &bodies,
            kinds: &kinds,
        },
        &bodies,
        &colliders,
    );
    add_joint_lines(world, &mut lines, JOINT_COLOUR);
    dim::add_cloth_lines(world, &mut lines);
    Some(lines)
}

/// Rapier gives the shapes. Phi gives the colours, because Rapier sees a character only as a
/// kinematic body and has no colour for a sensor.
struct LineCollector<'a> {
    lines: &'a mut DebugLines,
    bodies: &'a RigidBodySet,
    kinds: &'a HashMap<RigidBodyHandle, (BodyKind, bool)>,
}

impl DebugRenderBackend for LineCollector<'_> {
    fn draw_line(
        &mut self,
        object: DebugRenderObject<'_>,
        start: Vector,
        end: Vector,
        _: DebugColor,
    ) {
        // `collect` asks only for `COLLIDER_SHAPES`. A mode such as `JOINTS` needs its own
        // colours here before its lines can show.
        let DebugRenderObject::Collider(_, collider) = object else {
            return;
        };
        let Some(parent) = collider.parent() else {
            return;
        };
        let (body, is_character) = self.kinds[&parent];
        let kind = ColliderKind::new(
            body,
            is_character,
            collider.is_sensor(),
            self.bodies[parent].is_sleeping(),
        );
        dim::add_line(self.lines, start, end, kind.colour());
    }
}
