use std::collections::{BTreeMap, BTreeSet};

use phi_core::World;

use super::body::PhysicsBody;
use super::dim::RapierWorld;

/// The 2D physics makes no joints yet (docs/ARCHITECTURE.md, "Joints").
#[derive(Default)]
pub(crate) struct Joints;

impl Joints {
    pub(crate) fn sync(
        &mut self,
        _world: &World,
        _bodies: &BTreeMap<u32, PhysicsBody>,
        _new_bodies: &BTreeSet<u32>,
        _rapier: &mut RapierWorld,
    ) {
    }
}
