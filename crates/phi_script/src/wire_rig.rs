use phi_core::{Entity, EntityHashMap, World};
use phi_physics::PhysicsWorld3D;
use phi_ragdoll::is_settled;
use phi_scene::{
    ancestors, ragdoll_state, rig_part_bones, Body, BodyKind, ClipPose, PhysicsRig, RagdollState,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct WireRig {
    state: RagdollState,
    settled: bool,
    /// In tree order.
    parts: Vec<WireRigPart>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct WireRigPart {
    id: i64,
    bone: String,
    /// The index of the nearest part above it.
    above: Option<usize>,
    started: bool,
    kind: BodyKind,
}

impl WireRig {
    fn read(
        world: &World,
        physics: Option<&PhysicsWorld3D>,
        ids: &EntityHashMap<i64>,
        model: Entity,
    ) -> Option<Self> {
        let bones = rig_part_bones(world, model);
        let entities: Vec<Entity> = bones.iter().map(|&(part, _)| part).collect();
        let parts = bones
            .iter()
            .map(|&(part, bone)| {
                Some(WireRigPart {
                    id: *ids.get(&part)?,
                    bone: bone.to_owned(),
                    above: ancestors(world, part)
                        .take_while(|&entity| entity != model)
                        .find_map(|entity| entities.iter().position(|&found| found == entity)),
                    started: world.get_component::<ClipPose>(part).is_some(),
                    kind: world
                        .get_component::<Body>(part)
                        .map_or(BodyKind::Kinematic, |body| body.kind),
                })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            state: ragdoll_state(world, model),
            settled: physics.is_some_and(|physics| is_settled(world, physics, model)),
            parts,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct WireRigUpdate {
    id: i64,
    rig: WireRig,
}

/// The rig of each model, as the scripts last accepted it.
pub(crate) type AcceptedRigs = EntityHashMap<WireRig>;

pub(crate) struct RigUpdates {
    pub updates: Vec<WireRigUpdate>,
    pub current: AcceptedRigs,
}

/// The rigs that changed since the scripts accepted them, or all rigs with `retry`, because the
/// scripts change their copy of a rig at the call of a start or a stop.
pub(crate) fn read_rig_updates(
    world: &World,
    physics: Option<&PhysicsWorld3D>,
    ids: &EntityHashMap<i64>,
    accepted: &AcceptedRigs,
    retry: bool,
) -> RigUpdates {
    let mut updates = Vec::new();
    let mut current = AcceptedRigs::default();
    for (model, _) in world.query::<PhysicsRig>() {
        let Some(&id) = ids.get(&model) else {
            continue;
        };
        let Some(rig) = WireRig::read(world, physics, ids, model) else {
            continue;
        };
        if retry || accepted.get(&model) != Some(&rig) {
            updates.push(WireRigUpdate {
                id,
                rig: rig.clone(),
            });
        }
        current.insert(model, rig);
    }
    // The query has the order of a hash map.
    updates.sort_by_key(|update| update.id);
    RigUpdates { updates, current }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
