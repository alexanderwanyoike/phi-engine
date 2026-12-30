//! 2D has no cloth: `rapier2d` has no cloth builder, and the cloth design keeps 2D cloth out of
//! scope. The shared physics world calls the same functions in both dimensions.

use std::collections::{BTreeMap, BTreeSet};

use phi_core::World;
use phi_scene::CollisionLayerNames;
use rapier2d::pipeline::PhysicsWorld as RapierWorld;

use crate::dim2::body::PhysicsBody;

#[derive(Default)]
pub(crate) struct ClothSync;

impl ClothSync {
    pub(crate) fn sync(
        &mut self,
        _world: &World,
        _layers: &CollisionLayerNames,
        _bodies: &BTreeMap<u32, PhysicsBody>,
        _rapier: &mut RapierWorld,
    ) {
    }

    pub(crate) fn has_soft_bodies(&self) -> bool {
        false
    }

    pub(crate) fn attachments(&self, _rapier: &RapierWorld) -> usize {
        0
    }

    pub(crate) fn write_back(
        &mut self,
        _world: &mut World,
        _bodies: &BTreeMap<u32, PhysicsBody>,
        _rapier: &RapierWorld,
    ) {
    }

    pub(crate) fn wake_up(&self, _rapier: &mut RapierWorld) {}

    pub(crate) fn wake_models(&self, _models: &BTreeSet<u64>, _rapier: &mut RapierWorld) {}

    pub(crate) fn clear(&mut self) {}
}
