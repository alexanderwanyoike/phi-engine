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

use crate::body_3d::{Body3D, BodyInput, KinematicSync};
use crate::trigger_collector_3d::TriggerCollector3D;
use crate::{compound_colliders_3d::collect_parts, rapier_math, PhysicsSettings};

#[derive(Clone, Copy, PartialEq, Eq)]
struct SyncFingerprint {
    t3d_tick: u64,
    child_of_tick: u64,
    body_tick: u64,
    collider3d_tick: u64,
    collider2d_tick: u64,
    character_tick: u64,
    teleport_tick: u64,
    scene_revision: SceneRevision,
}

impl SyncFingerprint {
    fn read(world: &World) -> Self {
        Self {
            t3d_tick: world.component_change_tick::<Transform3D>(),
            child_of_tick: world.component_change_tick::<ChildOf>(),
            body_tick: world.component_change_tick::<Body>(),
            collider3d_tick: world.component_change_tick::<Collider3D>(),
            collider2d_tick: world.component_change_tick::<Collider2D>(),
            character_tick: world.component_change_tick::<CharacterBody>(),
            teleport_tick: world.component_change_tick::<PhysicsTeleport3D>(),
            scene_revision: world
                .get_resource::<SceneRevision>()
                .copied()
                .unwrap_or_default(),
        }
    }
}

#[derive(Default)]
pub struct PhysicsWorld3D {
    rapier: PhysicsWorld,
    bodies: BTreeMap<u32, Body3D>,
    scene_revision: SceneRevision,
    triggers: TriggerCollector3D,
    query_bvh: Option<Bvh>,
    query_layers: CollisionLayerNames,
    last_sync: Option<SyncFingerprint>,
}

impl PhysicsWorld3D {
    pub(crate) fn sync(&mut self, world: &World, motion: KinematicSync) {
        self.reset_on_scene_load(world);

        // Fast exit when there are no 3D physics entities at all.
        if self.bodies.is_empty()
            && world.component_len::<Collider3D>() == 0
            && world.component_len::<Body>() == 0
            && world.component_len::<CharacterBody>() == 0
        {
            return;
        }

        let fp = SyncFingerprint::read(world);
        let layers_same = match world.get_resource::<CollisionLayerNames>() {
            Some(l) => *l == self.query_layers,
            None => self.query_layers == CollisionLayerNames::default(),
        };
        if motion == KinematicSync::Teleport && layers_same && self.last_sync == Some(fp) {
            return;
        }

        self.query_bvh = None;
        if !layers_same {
            self.query_layers = world
                .get_resource::<CollisionLayerNames>()
                .cloned()
                .unwrap_or_default();
        }
        let layers = &self.query_layers;
        let mut inputs: BTreeMap<u32, (Entity, BodyInput<'_>)> = BTreeMap::new();
        let mut read_candidate = |entity: Entity| {
            if inputs.contains_key(&entity.index) {
                return;
            }
            match BodyInput::read(world, entity) {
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
        };
        for (entity, _) in world.iter_component::<Collider3D>() {
            read_candidate(entity);
        }
        for (entity, _) in world.iter_component::<Body>() {
            read_candidate(entity);
        }
        for (entity, _) in world.iter_component::<CharacterBody>() {
            read_candidate(entity);
        }
        let mut parts = collect_parts(world, &mut inputs);
        self.bodies.retain(|index, body| {
            if inputs
                .get(index)
                .is_some_and(|(entity, _)| *entity == body.entity)
            {
                true
            } else {
                self.rapier.remove_body(body.handle);
                false
            }
        });

        // Rapier determinism needs the same insertion order on each target.
        for (entity, input) in inputs.into_values() {
            let parts = parts.remove(&entity.index).unwrap_or_default();
            match self.bodies.entry(entity.index) {
                Entry::Occupied(mut entry) => {
                    entry
                        .get_mut()
                        .sync(&input, &parts, &mut self.rapier, layers, motion)
                }
                Entry::Vacant(entry) => {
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
        self.last_sync = Some(fp);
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
        // Record post-step world ticks so `prepare_queries` right after `step` does not re-sync
        // when no external edits occurred. Invalidate query_bvh because dynamic bodies moved.
        self.query_bvh = None;
        self.last_sync = Some(SyncFingerprint::read(world));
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
            self.last_sync = None;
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
