use std::collections::{btree_map::Entry, BTreeMap};

use phi_core::{Time, World};
use phi_scene::{ancestors, BodyImpulses3D, BodyPoses3D, CollisionLayerNames, SceneRevision};
use rapier3d::parry::partitioning::Bvh;
use rapier3d::pipeline::PhysicsWorld;

use crate::body_3d::{Body3D, BodyInput, KinematicSync};
use crate::{compound_colliders_3d::collect_parts, rapier_math, PhysicsSettings};

#[derive(Default)]
pub struct PhysicsWorld3D {
    rapier: PhysicsWorld,
    bodies: BTreeMap<u32, Body3D>,
    scene_revision: SceneRevision,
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
        let mut inputs: BTreeMap<_, _> = world
            .entities()
            .into_iter()
            .filter_map(|entity| match BodyInput::read(world, entity) {
                Ok(input) => input.map(|input| (entity.index, (entity, input))),
                Err(parent) => {
                    tracing::warn!(
                        ?entity,
                        ?parent,
                        "Physics body disabled by a singular parent transform"
                    );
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
        if !self.bodies.is_empty() {
            let settings = world.resource_or_default::<PhysicsSettings>();
            self.rapier.gravity = rapier_math::vector(settings.gravity);
            self.rapier.integration_parameters.dt = world.resource_or_default::<Time>().fixed_dt;
            self.rapier.step();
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
                body.remember_inherited_motion(world);
            }
        }
        world.insert_resource(poses);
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
            self.query_bvh = None;
        }
    }
}

mod character;
mod queries;

#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod parent_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod compound_tests;
