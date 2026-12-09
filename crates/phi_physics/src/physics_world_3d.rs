use std::collections::{btree_map::Entry, BTreeMap};

use phi_core::{Entity, Time, World};
use phi_scene::{
    BodyImpulses3D, BodyPoses3D, CollisionLayerNames, InterpolatedPose3D, PhysicsEvents,
    PhysicsTeleport3D, SceneRevision,
};
use rapier3d::dynamics::RigidBody;
use rapier3d::parry::partitioning::Bvh;
use rapier3d::pipeline::PhysicsWorld;

use crate::body_3d::{Body3D, BodyInput, KinematicSync};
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
    pub(crate) fn sync(&mut self, world: &World, motion: KinematicSync) {
        self.query_bvh = None;
        self.reset_on_scene_load(world);
        self.query_layers = world
            .get_resource::<CollisionLayerNames>()
            .cloned()
            .unwrap_or_default();
        let layers = &self.query_layers;
        self.bodies.retain(|_, body| {
            if BodyInput::read(world, body.entity).is_some() {
                true
            } else {
                self.rapier.remove_body(body.handle);
                false
            }
        });

        // Rapier determinism needs the same insertion order on each target.
        for entity in world.entities() {
            let Some(input) = BodyInput::read(world, entity) else {
                continue;
            };
            match self.bodies.entry(entity.index) {
                Entry::Occupied(mut entry) => {
                    entry
                        .get_mut()
                        .sync(&input, &mut self.rapier, layers, motion)
                }
                Entry::Vacant(entry) => {
                    entry.insert(Body3D::insert(entity, &input, &mut self.rapier, layers));
                }
            }
        }
    }

    pub fn prepare_step(&mut self, world: &mut World) {
        self.sync(world, KinematicSync::Teleport);
        for body in self.bodies.values() {
            if body.is_moving()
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
                (!self
                    .bodies
                    .get(&entity.index)
                    .is_some_and(|body| body.entity == entity && body.is_moving()))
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
            for body in self.bodies.values_mut() {
                let before = body.transform();
                if let Some(pose) = body.write_pose(&self.rapier, world) {
                    poses.0.push(pose);
                }
                if body.is_moving() {
                    let mut interpolation = world
                        .get_component::<InterpolatedPose3D>(body.entity)
                        .copied()
                        .unwrap_or_else(|| InterpolatedPose3D::new(before));
                    interpolation.advance(body.transform(), settings.interpolation);
                    world.insert_component(body.entity, interpolation);
                }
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

#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod tests;
