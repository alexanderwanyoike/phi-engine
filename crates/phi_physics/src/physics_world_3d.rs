use std::collections::{btree_map::Entry, BTreeMap, HashSet};

use phi_core::{Entity, Time, World};
use phi_scene::{
    ancestors, has_interpolated_body_3d, Body, BodyImpulses3D, BodyPoses3D, CharacterBody,
    Collider3D, CollisionLayerNames, InterpolatedPose3D, PhysicsEvents, PhysicsTeleport3D,
    SceneRevision,
};

use crate::body_3d::{Body3D, BodyInput, KinematicSync};
use crate::dim::rapier::dynamics::RigidBody;
use crate::dim::rapier::parry::partitioning::Bvh;
use crate::dim::rapier::pipeline::PhysicsWorld;
use crate::trigger_collector_3d::TriggerCollector3D;
use crate::{compound_colliders_3d::collect_parts, dim::rapier_math, PhysicsSettings};

#[derive(Default)]
pub struct PhysicsWorld3D {
    rapier: PhysicsWorld,
    bodies: BTreeMap<u32, Body3D>,
    scene_revision: SceneRevision,
    triggers: TriggerCollector3D,
    query_bvh: Option<Bvh>,
    query_layers: CollisionLayerNames,
    /// The bodies under a singular parent in the last sync, so that each logs once.
    singular: HashSet<Entity>,
    #[cfg(test)]
    input_reads: usize,
    #[cfg(test)]
    query_builds: usize,
}

fn physics_entities(world: &World) -> impl Iterator<Item = Entity> + '_ {
    let without_collider = |entity: &Entity| world.get_component::<Collider3D>(*entity).is_none();
    let bodies = world.query::<Body>().into_iter().map(|(entity, _)| entity);
    let characters = world
        .query::<CharacterBody>()
        .into_iter()
        .map(|(entity, _)| entity)
        .filter(|entity| world.get_component::<Body>(*entity).is_none());
    world
        .query::<Collider3D>()
        .into_iter()
        .map(|(entity, _)| entity)
        .chain(bodies.chain(characters).filter(without_collider))
}

impl PhysicsWorld3D {
    pub(crate) fn sync(&mut self, world: &World, motion: KinematicSync) {
        self.reset_on_scene_load(world);
        self.query_layers = world
            .get_resource::<CollisionLayerNames>()
            .cloned()
            .unwrap_or_default();
        let layers = &self.query_layers;
        let was_singular = std::mem::take(&mut self.singular);
        let singular = &mut self.singular;
        let candidates = physics_entities(world);
        #[cfg(test)]
        let candidates = candidates.inspect(|_| self.input_reads += 1);
        let mut inputs: BTreeMap<_, _> = candidates
            .filter_map(|entity| match BodyInput::read(world, entity) {
                Ok(input) => input.map(|input| (entity.index, (entity, input))),
                Err(error) => {
                    if !was_singular.contains(&entity) {
                        tracing::warn!(
                            ?entity,
                            %error,
                            "Physics body disabled by a singular parent transform"
                        );
                    }
                    singular.insert(entity);
                    None
                }
            })
            .collect();
        let mut parts = collect_parts(world, &mut inputs);
        self.bodies.retain(|index, body| {
            if inputs
                .get(index)
                .is_some_and(|(entity, _)| *entity == body.entity)
            {
                true
            } else {
                self.query_bvh = None;
                self.rapier.remove_body(body.handle);
                false
            }
        });

        // Rapier determinism needs the same insertion order on each target.
        for (entity, input) in inputs.into_values() {
            let parts = parts.remove(&entity.index).unwrap_or_default();
            match self.bodies.entry(entity.index) {
                Entry::Occupied(mut entry) => {
                    if entry
                        .get_mut()
                        .sync(&input, &parts, &mut self.rapier, layers, motion)
                    {
                        self.query_bvh = None;
                    }
                }
                Entry::Vacant(entry) => {
                    self.query_bvh = None;
                    entry.insert(Body3D::insert(
                        entity,
                        &input,
                        &parts,
                        &mut self.rapier,
                        layers,
                    ));
                }
            }
        }
    }

    pub fn prepare_step(&mut self, world: &mut World) {
        self.prepare_queries(world);
        for body in self.bodies.values() {
            if body.is_moving()
                && has_interpolated_body_3d(world, body.entity)
                && world
                    .get_component::<InterpolatedPose3D>(body.entity)
                    .is_none()
            {
                world.insert_component(body.entity, InterpolatedPose3D::new(body.transform()));
            }
        }
    }

    pub fn step(&mut self, world: &mut World) {
        self.sync(world, KinematicSync::Move);
        let teleports = world
            .query::<PhysicsTeleport3D>()
            .into_iter()
            .map(|(entity, _)| entity)
            .collect::<Vec<_>>();
        for entity in teleports {
            world.remove_component::<PhysicsTeleport3D>(entity);
        }
        let mut impulses = world
            .remove_resource::<BodyImpulses3D>()
            .unwrap_or_default();
        for command in impulses.0.drain(..) {
            if let Some(body) = self
                .bodies
                .get(&command.entity.index)
                .filter(|body| body.entity == command.entity)
            {
                let rigid_body = &mut self.rapier.bodies[body.handle];
                if rigid_body.is_dynamic() {
                    // Rapier defers mass changes until its step. An impulse needs the new mass now.
                    rigid_body.recompute_mass_properties_from_colliders(&self.rapier.colliders);
                    rigid_body.apply_impulse(rapier_math::vector(command.impulse), true);
                }
            }
        }
        world.insert_resource(impulses);
        let mut poses = world.remove_resource::<BodyPoses3D>().unwrap_or_default();
        poses.0.clear();
        let stale: Vec<_> = world
            .query::<InterpolatedPose3D>()
            .into_iter()
            .filter_map(|(entity, _)| {
                (!self.bodies.get(&entity.index).is_some_and(|body| {
                    body.entity == entity
                        && body.is_moving()
                        && has_interpolated_body_3d(world, entity)
                }))
                .then_some(entity)
            })
            .collect();
        for entity in stale {
            world.remove_component::<InterpolatedPose3D>(entity);
        }
        let mut events = Vec::new();
        if !self.bodies.is_empty() || self.triggers.has_known_colliders() {
            let settings = world.resource_or_default::<PhysicsSettings>().clone();
            self.rapier.gravity = rapier_math::vector(settings.gravity);
            self.rapier.integration_parameters.dt = world.resource_or_default::<Time>().fixed_dt;
            events = self.triggers.step(&mut self.rapier, world);
            // An independent child pose must use the parent's new pose, not the previous step.
            let mut order: Vec<_> = self
                .bodies
                .values()
                .filter(|body| body.needs_writeback())
                .map(|body| (ancestors(world, body.entity).count(), body.entity.index))
                .collect();
            order.sort_unstable();
            for (_, index) in order {
                if self.query_bvh.is_some() && self.bodies[&index].moved_in_step(&self.rapier) {
                    self.query_bvh = None;
                }
                if let Some(pose) = self
                    .bodies
                    .get_mut(&index)
                    .and_then(|body| body.write_pose(&self.rapier, world))
                {
                    poses.0.push(pose);
                }
            }
            poses.0.sort_unstable_by_key(|pose| pose.entity.index);
            for body in self.bodies.values_mut() {
                if body.is_moving() && has_interpolated_body_3d(world, body.entity) {
                    let mut interpolation = world
                        .get_component::<InterpolatedPose3D>(body.entity)
                        .copied()
                        .unwrap_or_else(|| InterpolatedPose3D::new(body.transform()));
                    interpolation.advance(body.transform(), settings.interpolation);
                    world.insert_component(body.entity, interpolation);
                }
                body.remember_inherited_motion(world);
            }
        }
        world.insert_resource(poses);
        world.insert_resource(PhysicsEvents(events));
    }

    pub fn body(&self, entity: Entity) -> Option<&RigidBody> {
        let body = self.bodies.get(&entity.index)?;
        if body.entity != entity {
            return None;
        }
        self.rapier.bodies.get(body.handle)
    }

    pub(crate) fn reset_on_scene_load(&mut self, world: &World) {
        let revision = world
            .get_resource::<SceneRevision>()
            .copied()
            .unwrap_or_default();
        if self.scene_revision != revision {
            self.scene_revision = revision;
            self.rapier = PhysicsWorld::default();
            self.bodies.clear();
            self.triggers = TriggerCollector3D::default();
            self.query_bvh = None;
        }
    }
}

mod character;
mod queries;
mod shape_queries;

#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod mirror_tests;
#[cfg(test)]
mod parent_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod compound_tests;
#[cfg(test)]
mod floor_tests;
#[cfg(test)]
mod turning_tests;
