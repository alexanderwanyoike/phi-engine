use std::collections::{BTreeMap, HashMap};

use phi_core::{Entity, Transform2D, Transform3D, World};
use phi_scene::{ChildOf, WorldPosition};

use crate::wire_transforms::{TransformUpdate, WireTransforms};

#[derive(Default)]
pub(crate) struct TransformSync {
    accepted_world: HashMap<i64, WireTransforms>,
    pending_local: BTreeMap<i64, LocalKinds>,
}

#[derive(Default)]
struct LocalKinds {
    two_d: bool,
    three_d: bool,
}

pub(crate) struct PhaseTransforms {
    pub(crate) world_updates: Vec<TransformUpdate>,
    pub(crate) local_updates: Vec<TransformUpdate>,
    world_values: HashMap<i64, WireTransforms>,
}

impl TransformSync {
    pub(crate) fn prepare(
        &self,
        world: &World,
        world_to_js: &HashMap<Entity, i64>,
        js_to_world: &HashMap<i64, Entity>,
        last_accepted_id: i64,
    ) -> PhaseTransforms {
        let mut world_values = HashMap::new();
        let mut world_updates = Vec::new();
        for (entity, link) in world.query::<ChildOf>() {
            if !world.is_alive(link.parent()) {
                continue;
            }
            let Some(&id) = world_to_js.get(&entity) else {
                continue;
            };
            let transforms = WireTransforms::world(world, entity);
            let previous = self.accepted_world.get(&id).copied().unwrap_or_default();
            if id <= last_accepted_id && transforms != previous {
                world_updates.push(TransformUpdate { id, transforms });
            }
            if !transforms.is_empty() {
                world_values.insert(id, transforms);
            }
        }
        world_updates.sort_unstable_by_key(|update| update.id);

        let local_updates = self
            .pending_local
            .iter()
            .filter_map(|(&id, kinds)| {
                let &entity = js_to_world.get(&id)?;
                let transforms = WireTransforms {
                    transform2d: kinds
                        .two_d
                        .then(|| world.get_component::<Transform2D>(entity))
                        .flatten()
                        .map(Into::into),
                    transform3d: kinds
                        .three_d
                        .then(|| world.get_component::<Transform3D>(entity))
                        .flatten()
                        .map(Into::into),
                };
                (!transforms.is_empty()).then_some(TransformUpdate { id, transforms })
            })
            .collect();
        PhaseTransforms {
            world_updates,
            local_updates,
            world_values,
        }
    }

    pub(crate) fn accept(&mut self, phase: PhaseTransforms) {
        self.accepted_world = phase.world_values;
        self.pending_local.clear();
    }

    pub(crate) fn moved(&mut self, id: i64, position: WorldPosition) {
        let kinds = self.pending_local.entry(id).or_default();
        match position {
            WorldPosition::TwoD(_) => kinds.two_d = true,
            WorldPosition::ThreeD(_) => kinds.three_d = true,
        }
    }
}
