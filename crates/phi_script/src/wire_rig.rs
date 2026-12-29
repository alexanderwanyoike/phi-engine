use phi_core::{EntityHashMap, World};
use phi_physics::PhysicsWorld3D;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct WireRig;

#[derive(Debug, Serialize)]
pub struct WireRigUpdate;

pub(crate) type AcceptedRigs = EntityHashMap<WireRig>;

pub(crate) struct RigUpdates {
    pub updates: Vec<WireRigUpdate>,
    pub current: AcceptedRigs,
}

pub(crate) fn read_rig_updates(
    _world: &World,
    _physics: Option<&PhysicsWorld3D>,
    _ids: &EntityHashMap<i64>,
    _accepted: &AcceptedRigs,
    _retry: bool,
) -> RigUpdates {
    RigUpdates {
        updates: Vec::new(),
        current: AcceptedRigs::default(),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
