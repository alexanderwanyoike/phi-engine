use std::collections::{btree_map::Entry, BTreeMap, HashSet};

use phi_core::{Entity, Time, World};
use phi_scene::{
    ancestors, joined_body, update_joint_rests, Body, CharacterBody, CollisionLayerNames,
    PhysicsEvents, SceneRevision,
};

use super::body::{BodyInput, KinematicSync, PhysicsBody, TeleportShift};
use super::compound_colliders::collect_parts;
use super::dim::rapier::dynamics::RigidBody;
use super::dim::rapier::parry::partitioning::Bvh;
use super::dim::{
    self, has_interpolated_body, rapier_math, BodyImpulses, BodyPoses, ClothSync, Collider,
    InterpolatedPose, PhysicsTeleport, RapierWorld, Vect,
};
use super::drives::{Drives, ThisStep};
use super::event_collector::EventCollector;
use super::excepted_pairs::ExceptedPairs;
use super::joints::Joints;
use super::kinematic_sleep::count_rest;
use super::refused_mix::RefusedMix;
use super::teleports::Teleports;
use crate::{PhysicsCounts, PhysicsSettings};

#[derive(Default)]
pub struct PhysicsWorld {
    pub(super) rapier: RapierWorld,
    pub(super) bodies: BTreeMap<u32, PhysicsBody>,
    joints: Joints,
    drives: Drives,
    excepted_pairs: ExceptedPairs,
    pub(super) cloth: ClothSync,
    scene_revision: SceneRevision,
    events: EventCollector,
    query_bvh: Option<Bvh>,
    query_layers: CollisionLayerNames,
    /// The bodies under a singular parent in the last sync, so that each logs once.
    singular: HashSet<Entity>,
    /// The colliders that could not join their body in the last sync, so that each logs once.
    blocked: HashSet<Entity>,
    /// The entities with a refused mix of 2D and 3D in the last sync, so that each logs once.
    refused: HashSet<Entity>,
    /// The gravity of the last step, or `None` before the first step.
    last_gravity: Option<Vect>,
    #[cfg(test)]
    pub(super) input_reads: usize,
    #[cfg(test)]
    pub(super) query_builds: usize,
}

fn physics_entities(world: &World) -> impl Iterator<Item = Entity> + '_ {
    let without_collider = |entity: &Entity| world.get_component::<Collider>(*entity).is_none();
    let bodies = world.query::<Body>().into_iter().map(|(entity, _)| entity);
    let characters = world
        .query::<CharacterBody>()
        .into_iter()
        .map(|(entity, _)| entity)
        .filter(|entity| world.get_component::<Body>(*entity).is_none());
    world
        .query::<Collider>()
        .into_iter()
        .map(|(entity, _)| entity)
        .chain(bodies.chain(characters).filter(without_collider))
}

impl PhysicsWorld {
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
        let was_refused = std::mem::take(&mut self.refused);
        for (entity, _) in world.query::<Collider>() {
            if let Some(mix) = RefusedMix::of(world, entity) {
                if !was_refused.contains(&entity) {
                    tracing::warn!("{}", mix.warning(world, entity));
                }
                self.refused.insert(entity);
            }
        }
        let (mut parts, blocked) = collect_parts(world, &mut inputs);
        let was_blocked = std::mem::take(&mut self.blocked);
        for join in blocked {
            if !was_blocked.contains(&join.collider) {
                tracing::warn!("{}", join.warning(world));
            }
            self.blocked.insert(join.collider);
        }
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

        let teleports = Teleports::read(world);
        // Rapier determinism needs the same insertion order on each target.
        for (entity, input) in inputs.into_values() {
            let parts = parts.remove(&entity.index).unwrap_or_default();
            match self.bodies.entry(entity.index) {
                Entry::Occupied(mut entry) => {
                    if entry.get_mut().sync(
                        &input,
                        &parts,
                        &mut self.rapier,
                        layers,
                        motion,
                        &teleports,
                    ) {
                        self.query_bvh = None;
                    }
                }
                Entry::Vacant(entry) => {
                    self.query_bvh = None;
                    entry.insert(PhysicsBody::insert(
                        entity,
                        &input,
                        &parts,
                        &mut self.rapier,
                        layers,
                    ));
                }
            }
        }
        let changed = self
            .excepted_pairs
            .sync(world, &self.bodies, &mut self.rapier);
        self.cloth.wake_models(&changed, &mut self.rapier);
    }

    pub fn prepare_step(&mut self, world: &mut World) {
        // The step only appends, because another system can add an event to the same list.
        world.resource_or_default::<PhysicsEvents>().0.clear();
        self.prepare_queries(world);
        for body in self.bodies.values() {
            if body.is_moving()
                && has_interpolated_body(world, body.entity)
                && world
                    .get_component::<InterpolatedPose>(body.entity)
                    .is_none()
            {
                world.insert_component(body.entity, InterpolatedPose::new(body.transform()));
            }
        }
    }

    /// Adds its events to `PhysicsEvents`. Only `prepare_step` removes the events of the last step.
    pub fn step(&mut self, world: &mut World) {
        self.sync(world, KinematicSync::Move);
        update_joint_rests(world);
        self.joints.sync(world, &self.bodies, &mut self.rapier);
        let this_step = ThisStep {
            dt: world.resource_or_default::<Time>().fixed_dt,
            gravity: dim::gravity(world.resource_or_default::<PhysicsSettings>()),
        };
        self.drives
            .sync(world, &self.bodies, &mut self.rapier, this_step);
        self.cloth
            .sync(world, &self.query_layers, &self.bodies, &mut self.rapier);
        for body in self.bodies.values_mut() {
            body.is_placed = false;
        }
        let left = self.left_by_teleports(world);
        let teleports = world
            .query::<PhysicsTeleport>()
            .into_iter()
            .map(|(entity, _)| entity)
            .collect::<Vec<_>>();
        for entity in teleports {
            world.remove_component::<PhysicsTeleport>(entity);
        }
        let mut impulses = world.remove_resource::<BodyImpulses>().unwrap_or_default();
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
                    let impulse = rapier_math::vector(command.impulse);
                    match command.at {
                        Some(at) => rigid_body.apply_impulse_at_point(
                            impulse,
                            rapier_math::vector(at),
                            true,
                        ),
                        None => rigid_body.apply_impulse(impulse, true),
                    }
                }
            }
        }
        world.insert_resource(impulses);
        let mut poses = world.remove_resource::<BodyPoses>().unwrap_or_default();
        poses.0.clear();
        let stale: Vec<_> = world
            .query::<InterpolatedPose>()
            .into_iter()
            .filter_map(|(entity, _)| {
                let moves = self.bodies.get(&entity.index).is_some_and(|body| {
                    body.entity == entity
                        && body.is_moving()
                        && has_interpolated_body(world, entity)
                });
                (!moves && !dim::has_owned_pose_history(world, entity)).then_some(entity)
            })
            .collect();
        for entity in stale {
            world.remove_component::<InterpolatedPose>(entity);
        }
        let mut events = Vec::new();
        if !self.bodies.is_empty()
            || self.events.has_known_colliders()
            || self.cloth.has_soft_bodies()
        {
            let settings = world.resource_or_default::<PhysicsSettings>().clone();
            self.set_gravity(this_step.gravity);
            let parameters = &mut self.rapier.integration_parameters;
            parameters.dt = this_step.dt;
            parameters.normalized_max_corrective_velocity = dim::MAX_CORRECTION_SPEED;
            let own = self.bodies.values().map(|body| body.handle);
            for handle in own.chain(self.drives.hidden_bodies()) {
                count_rest(&mut self.rapier, handle, this_step.dt);
            }
            events = self
                .events
                .step(&mut self.rapier, &self.excepted_pairs, world);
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
            self.cloth.write_back(world, &self.bodies, &self.rapier);
            for body in self.bodies.values_mut() {
                if body.is_moving() && has_interpolated_body(world, body.entity) {
                    let mut interpolation = world
                        .get_component::<InterpolatedPose>(body.entity)
                        .copied()
                        .unwrap_or_else(|| InterpolatedPose::new(body.transform()));
                    if left.contains(&body.entity) {
                        interpolation = InterpolatedPose::new(body.transform());
                    } else {
                        interpolation.advance(body.transform(), settings.interpolation);
                    }
                    world.insert_component(body.entity, interpolation);
                }
                body.remember_inherited_motion(world);
                body.end_step();
            }
        }
        world.insert_resource(poses);
        world
            .resource_or_default::<PhysicsEvents>()
            .0
            .extend(events);
    }

    /// The bodies that stayed where they are while the nearest body above them moved with a
    /// teleport. Their local poses jump, so their pose histories start again.
    fn left_by_teleports(&self, world: &World) -> HashSet<Entity> {
        let shift = |entity: Entity| {
            self.bodies
                .get(&entity.index)
                .filter(|body| body.entity == entity)
                .and_then(PhysicsBody::teleport_shift)
        };
        self.bodies
            .values()
            .map(|body| body.entity)
            .filter(|&entity| {
                shift(entity) == Some(TeleportShift::Stayed)
                    && joined_body(world, entity)
                        .is_some_and(|above| shift(above) == Some(TeleportShift::Moved))
            })
            .collect()
    }

    /// Rapier does not apply a new gravity to a body or a soft body that sleeps, so a change wakes
    /// them.
    fn set_gravity(&mut self, gravity: Vect) {
        if self.last_gravity.is_some_and(|last| last != gravity) {
            for body in self.bodies.values() {
                if self.rapier.bodies[body.handle].is_dynamic() {
                    self.rapier.bodies[body.handle].wake_up(true);
                }
            }
            self.cloth.wake_up(&mut self.rapier);
        }
        self.last_gravity = Some(gravity);
        self.rapier.gravity = rapier_math::vector(gravity);
    }

    /// The body is dynamic in Rapier and sleeps, as the last sync left it. Rapier also lets a
    /// kinematic body with no speed sleep, and the change to dynamic wakes the body, so it sleeps
    /// again only after its steps as a dynamic body.
    pub fn is_settled(&self, entity: Entity) -> bool {
        self.body(entity)
            .is_some_and(|body| body.is_dynamic() && body.is_sleeping())
    }

    /// For tests and diagnostics.
    pub fn counts(&self) -> PhysicsCounts {
        PhysicsCounts {
            bodies: self.rapier.bodies.len(),
            colliders: self.rapier.colliders.len(),
            joints: self.rapier.impulse_joints().count(),
        }
    }

    /// For tests and diagnostics: the particles of cloth attached to a body.
    pub fn cloth_attachments(&self) -> usize {
        self.cloth.attachments(&self.rapier)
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
            self.rapier = RapierWorld::default();
            self.bodies.clear();
            self.joints = Joints::default();
            self.drives = Drives::default();
            self.excepted_pairs = ExceptedPairs::default();
            self.cloth.clear();
            self.events = EventCollector::default();
            self.query_bvh = None;
        }
    }
}

#[path = "physics_world/character.rs"]
mod character;
#[path = "physics_world/queries.rs"]
mod queries;
#[path = "physics_world/shape_queries.rs"]
mod shape_queries;
