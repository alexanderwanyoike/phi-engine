use std::collections::{btree_map::Entry, BTreeMap};

use phi_core::{Time, World};
use phi_scene::{DebugLines, SceneRevision};
use rapier3d::pipeline::PhysicsWorld;

use crate::body_3d::{Body3D, BodyInput};
use crate::collider_debug_3d::ColliderDebug3D;
use crate::{rapier_math, PhysicsSettings};

#[derive(Default)]
pub(crate) struct PhysicsWorld3D {
    rapier: PhysicsWorld,
    bodies: BTreeMap<u32, Body3D>,
    collider_debug: Option<ColliderDebug3D>,
    scene_revision: SceneRevision,
}

impl PhysicsWorld3D {
    pub fn sync(&mut self, world: &World) {
        self.reset_on_scene_load(world);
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
                Entry::Occupied(mut entry) => entry.get_mut().sync(&input, &mut self.rapier),
                Entry::Vacant(entry) => {
                    entry.insert(Body3D::insert(entity, &input, &mut self.rapier));
                }
            }
        }
    }

    pub fn step(&mut self, world: &mut World) {
        self.sync(world);
        if self.bodies.is_empty() {
            return;
        }
        let settings = world.resource_or_default::<PhysicsSettings>();
        self.rapier.gravity = rapier_math::vector(settings.gravity);
        self.rapier.integration_parameters.dt = world.resource_or_default::<Time>().fixed_dt;
        self.rapier.step();
        for body in self.bodies.values_mut() {
            body.write_pose(&self.rapier, world);
        }
    }

    pub fn publish_debug_lines(&mut self, world: &mut World) {
        self.reset_on_scene_load(world);
        if !world.resource_or_default::<PhysicsSettings>().debug_view {
            world.remove_resource::<DebugLines>();
            return;
        }

        // A capture can request a new scene before its first fixed step.
        if self.bodies.is_empty() {
            self.sync(world);
        }
        self.collider_debug
            .get_or_insert_with(ColliderDebug3D::default)
            .write(&self.rapier, world.resource_or_default::<DebugLines>());
    }

    fn reset_on_scene_load(&mut self, world: &World) {
        let revision = world
            .get_resource::<SceneRevision>()
            .copied()
            .unwrap_or_default();
        if self.scene_revision != revision {
            self.scene_revision = revision;
            self.rapier = PhysicsWorld::default();
            self.bodies.clear();
        }
    }
}

#[cfg(test)]
mod tests;
