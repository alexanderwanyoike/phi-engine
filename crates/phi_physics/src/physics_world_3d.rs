use std::collections::{btree_map::Entry, BTreeMap};

use phi_core::{Entity, Time, Transform3D, World};
use phi_scene::{
    ancestors, has_interpolated_body_3d, Body, BodyImpulses3D, BodyPoses3D, CharacterBody, ChildOf,
    Collider2D, Collider3D, CollisionLayerNames, InterpolatedPose3D, PhysicsEvents,
    PhysicsTeleport3D, SceneRevision,
};
use rapier3d::dynamics::RigidBody;
use rapier3d::parry::partitioning::Bvh;
use rapier3d::pipeline::PhysicsWorld;

use crate::body_3d::{Body3D, BodyInput, KinematicSync, WorldPresence};
use crate::compound_colliders_3d::{collect_compound_parts, ColliderPart};
use crate::trigger_collector_3d::TriggerCollector3D;
use crate::{rapier_math, PhysicsSettings};

#[derive(Default)]
pub struct PhysicsWorld3D {
    rapier: PhysicsWorld,
    bodies: BTreeMap<u32, Body3D>,
    scene_revision: SceneRevision,
    triggers: TriggerCollector3D,
    query_bvh: Option<Bvh>,
    query_layers: CollisionLayerNames,
}

impl PhysicsWorld3D {
    pub(crate) fn sync(&mut self, world: &World, motion: KinematicSync) -> bool {
        self.reset_on_scene_load(world);

        let colliders = world.query::<Collider3D>();
        let bodies = world.query::<Body>();
        let characters = world.query::<CharacterBody>();

        // Fast exit when there are no 3D physics entities at all.
        if self.bodies.is_empty()
            && colliders.is_empty()
            && bodies.is_empty()
            && characters.is_empty()
        {
            return false;
        }

        let layers_same = match world.get_resource::<CollisionLayerNames>() {
            Some(l) => *l == self.query_layers,
            None => self.query_layers == CollisionLayerNames::default(),
        };
        let mut bvh_dirty = !layers_same;
        if !layers_same {
            self.query_layers = world
                .get_resource::<CollisionLayerNames>()
                .cloned()
                .unwrap_or_default();
        }
        let layers = &self.query_layers;

        let hints = WorldPresence {
            has_collider_2d: !world.query::<Collider2D>().is_empty(),
            has_body: !bodies.is_empty(),
            has_character: !characters.is_empty(),
            has_child_of: !world.query::<ChildOf>().is_empty(),
            has_teleport: !world.query::<PhysicsTeleport3D>().is_empty(),
        };

        // Fast path when there are no parent-child links (no compound colliders possible):
        // collect inputs into a contiguous Vec sorted by entity.index instead of a BTreeMap.
        if !hints.has_child_of {
            let mut list: Vec<(Entity, BodyInput<'_>)> =
                Vec::with_capacity(colliders.len() + bodies.len() + characters.len());
            for (entity, collider) in colliders {
                match BodyInput::read_with_hints(world, entity, Some(collider), hints) {
                    Ok(Some(input)) => list.push((entity, input)),
                    Ok(None) => {}
                    Err(error) => {
                        tracing::warn!(
                            ?entity,
                            %error,
                            "Physics body disabled by a singular parent transform"
                        );
                    }
                }
            }
            for (entity, _) in bodies {
                if world.get_component::<Collider3D>(entity).is_some() {
                    continue;
                }
                match BodyInput::read_with_hints(world, entity, None, hints) {
                    Ok(Some(input)) => list.push((entity, input)),
                    Ok(None) => {}
                    Err(error) => {
                        tracing::warn!(
                            ?entity,
                            %error,
                            "Physics body disabled by a singular parent transform"
                        );
                    }
                }
            }
            for (entity, _) in characters {
                if world.get_component::<Collider3D>(entity).is_some()
                    || world.get_component::<Body>(entity).is_some()
                {
                    continue;
                }
                match BodyInput::read_with_hints(world, entity, None, hints) {
                    Ok(Some(input)) => list.push((entity, input)),
                    Ok(None) => {}
                    Err(error) => {
                        tracing::warn!(
                            ?entity,
                            %error,
                            "Physics body disabled by a singular parent transform"
                        );
                    }
                }
            }
            // Rapier determinism needs the same entity.index order on each target.
            list.sort_unstable_by_key(|(entity, _)| entity.index);

            self.bodies.retain(|index, body| {
                let keep = list
                    .binary_search_by_key(index, |(e, _)| e.index)
                    .ok()
                    .is_some_and(|pos| list[pos].0 == body.entity);
                if !keep {
                    self.rapier.remove_body(body.handle);
                    bvh_dirty = true;
                }
                keep
            });

            for (entity, input) in list {
                let single = input.collider.map(|data| ColliderPart {
                    entity,
                    data,
                    relative: Transform3D::default().with_scale(input.world_transform.scale),
                });
                let parts: &[ColliderPart<'_>] = match &single {
                    Some(part) => std::slice::from_ref(part),
                    None => &[],
                };
                match self.bodies.entry(entity.index) {
                    Entry::Occupied(mut entry) => {
                        if entry
                            .get_mut()
                            .sync(&input, parts, &mut self.rapier, layers, motion)
                        {
                            bvh_dirty = true;
                        }
                    }
                    Entry::Vacant(entry) => {
                        entry.insert(Body3D::insert(
                            entity,
                            &input,
                            parts,
                            &mut self.rapier,
                            layers,
                        ));
                        bvh_dirty = true;
                    }
                }
            }

            if bvh_dirty {
                self.query_bvh = None;
            }
            return bvh_dirty;
        }

        let mut inputs: BTreeMap<u32, (Entity, BodyInput<'_>)> = BTreeMap::new();
        for (entity, collider) in colliders {
            match BodyInput::read_with_hints(world, entity, Some(collider), hints) {
                Ok(Some(input)) => {
                    inputs.insert(entity.index, (entity, input));
                }
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(
                        ?entity,
                        %error,
                        "Physics body disabled by a singular parent transform"
                    );
                }
            }
        }
        for (entity, _) in bodies {
            if inputs.contains_key(&entity.index) {
                continue;
            }
            match BodyInput::read_with_hints(world, entity, None, hints) {
                Ok(Some(input)) => {
                    inputs.insert(entity.index, (entity, input));
                }
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(
                        ?entity,
                        %error,
                        "Physics body disabled by a singular parent transform"
                    );
                }
            }
        }
        for (entity, _) in characters {
            if inputs.contains_key(&entity.index) {
                continue;
            }
            match BodyInput::read_with_hints(world, entity, None, hints) {
                Ok(Some(input)) => {
                    inputs.insert(entity.index, (entity, input));
                }
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(
                        ?entity,
                        %error,
                        "Physics body disabled by a singular parent transform"
                    );
                }
            }
        }

        let mut compound_parts = if hints.has_body || hints.has_character {
            collect_compound_parts(world, &mut inputs)
        } else {
            BTreeMap::new()
        };
        self.bodies.retain(|index, body| {
            if inputs
                .get(index)
                .is_some_and(|(entity, _)| *entity == body.entity)
            {
                true
            } else {
                self.rapier.remove_body(body.handle);
                bvh_dirty = true;
                false
            }
        });

        // Rapier determinism needs the same insertion order on each target.
        for (entity, input) in inputs.into_values() {
            let compound = if compound_parts.is_empty() {
                None
            } else {
                compound_parts.remove(&entity.index)
            };
            let single = compound.is_none().then(|| {
                input.collider.map(|data| ColliderPart {
                    entity,
                    data,
                    relative: Transform3D::default().with_scale(input.world_transform.scale),
                })
            });
            let parts: &[ColliderPart<'_>] = match (&compound, &single) {
                (Some(vec), _) => vec.as_slice(),
                (None, Some(Some(part))) => std::slice::from_ref(part),
                _ => &[],
            };
            match self.bodies.entry(entity.index) {
                Entry::Occupied(mut entry) => {
                    if entry
                        .get_mut()
                        .sync(&input, parts, &mut self.rapier, layers, motion)
                    {
                        bvh_dirty = true;
                    }
                }
                Entry::Vacant(entry) => {
                    entry.insert(Body3D::insert(
                        entity,
                        &input,
                        parts,
                        &mut self.rapier,
                        layers,
                    ));
                    bvh_dirty = true;
                }
            }
        }

        if bvh_dirty {
            self.query_bvh = None;
        }
        bvh_dirty
    }

    pub fn prepare_step(&mut self, world: &mut World) {
        self.sync(world, KinematicSync::Teleport);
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
            if self.bodies.values().any(Body3D::is_moving) {
                self.query_bvh = None;
            }
            // An independent child pose must use the parent's new pose, not the previous step.
            let mut order: Vec<_> = self
                .bodies
                .values()
                .filter(|body| body.needs_writeback())
                .map(|body| (ancestors(world, body.entity).count(), body.entity.index))
                .collect();
            order.sort_unstable();
            for (_, index) in order {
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
mod parent_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod compound_tests;
