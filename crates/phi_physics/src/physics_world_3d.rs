use std::collections::{btree_map::Entry, BTreeMap};

use phi_core::{Entity, Time, World};
use phi_scene::{BodyImpulses3D, BodyPoses3D, CollisionLayerNames, PhysicsEvents, SceneRevision};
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

    pub(crate) fn step(&mut self, world: &mut World) {
        self.sync(world, KinematicSync::Move);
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
        let mut events = Vec::new();
        if !self.bodies.is_empty() || self.triggers.has_known_colliders() {
            let settings = world.resource_or_default::<PhysicsSettings>();
            self.rapier.gravity = rapier_math::vector(settings.gravity);
            self.rapier.integration_parameters.dt = world.resource_or_default::<Time>().fixed_dt;
            events = self.triggers.step(&mut self.rapier, world);
            poses.0.extend(
                self.bodies
                    .values_mut()
                    .filter_map(|body| body.write_pose(&self.rapier, world)),
            );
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

mod queries;

#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod tests;
