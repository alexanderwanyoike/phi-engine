use std::collections::{BTreeMap, HashMap, HashSet};

use phi_core::{Entity, Transform2D, Transform3D, World};
use phi_scene::{ChildOf, WorldPosition};

use crate::wire_transforms::{TransformUpdate, WireTransforms};

#[derive(Default)]
pub(crate) struct TransformSync {
    accepted_world: HashMap<i64, WireTransforms>,
    pending_local: BTreeMap<i64, LocalKinds>,
    script_children: HashSet<i64>,
    unaccepted_world: Option<HashSet<i64>>,
}

#[derive(Default)]
struct LocalKinds {
    two_d: bool,
    three_d: bool,
}

#[derive(Default)]
pub(crate) struct PhaseTransforms {
    pub(crate) world_updates: Vec<TransformUpdate>,
    pub(crate) local_updates: Vec<TransformUpdate>,
    world_values: HashMap<i64, WireTransforms>,
}

impl PhaseTransforms {
    pub(crate) fn world_value(&self, id: i64) -> WireTransforms {
        self.world_values.get(&id).copied().unwrap_or_default()
    }
}

impl TransformSync {
    pub(crate) fn prepare(
        &self,
        world: &World,
        world_to_js: &HashMap<Entity, i64>,
        js_to_world: &HashMap<i64, Entity>,
        last_accepted_id: i64,
    ) -> PhaseTransforms {
        let child_values = world
            .query::<ChildOf>()
            .into_iter()
            .filter_map(|(entity, link)| {
                let id = *world_to_js.get(&entity)?;
                world
                    .is_alive(link.parent())
                    .then(|| (id, WireTransforms::world(world, entity)))
            });
        let mut world_values: HashMap<_, _> = child_values.collect();
        // An external reparent preserves the parent link in the script copy.
        for id in &self.script_children {
            if let Some(&entity) = js_to_world
                .get(id)
                .filter(|&&entity| world.is_alive(entity))
            {
                world_values
                    .entry(*id)
                    .or_insert_with(|| WireTransforms::world(world, entity));
            }
        }

        let mut world_updates: Vec<_> = world_values
            .iter()
            .filter(|(&id, transforms)| {
                id <= last_accepted_id
                    && (self.unaccepted_world.is_some()
                        || self.accepted_world.get(&id) != Some(transforms))
            })
            .map(|(&id, &transforms)| TransformUpdate::snapshot(id, transforms))
            .collect();
        let previous_ids = self
            .accepted_world
            .keys()
            .chain(self.unaccepted_world.iter().flatten());
        let roots: HashSet<_> = previous_ids
            .copied()
            .filter(|id| {
                *id <= last_accepted_id
                    && !world_values.contains_key(id)
                    && js_to_world
                        .get(id)
                        .is_some_and(|&entity| world.is_alive(entity))
            })
            .collect();
        world_updates.extend(roots.into_iter().map(TransformUpdate::use_local));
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
                (!transforms.is_empty()).then_some(TransformUpdate::snapshot(id, transforms))
            })
            .collect();
        PhaseTransforms {
            world_updates,
            local_updates,
            world_values,
        }
    }

    pub(crate) fn accept(&mut self, phase: PhaseTransforms, previous_id: i64) {
        self.script_children
            .retain(|id| phase.world_values.contains_key(id));
        self.script_children
            .extend(phase.world_values.keys().filter(|&&id| id > previous_id));
        self.accepted_world = phase.world_values;
        self.unaccepted_world = None;
        self.pending_local.clear();
    }

    pub(crate) fn retry(&mut self, phase: PhaseTransforms) {
        // The script host can fail before or after applying the payload.
        self.unaccepted_world
            .get_or_insert_with(HashSet::new)
            .extend(phase.world_values.into_keys());
    }

    pub(crate) fn moved(&mut self, id: i64, position: WorldPosition) {
        let kinds = self.pending_local.entry(id).or_default();
        match position {
            WorldPosition::TwoD(_) => kinds.two_d = true,
            WorldPosition::ThreeD(_) => kinds.three_d = true,
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_scene::{propagate_transforms, set_parent, KeepTransform};

    use super::*;

    #[test]
    fn a_retry_resends_only_snapshots_that_could_have_changed() {
        let mut world = World::new();
        let root = world.spawn();
        let child = world.spawn();
        let sibling = world.spawn();
        for entity in [root, child, sibling] {
            world.insert_component(entity, Transform2D::default());
        }
        for entity in [child, sibling] {
            set_parent(&mut world, entity, Some(root), KeepTransform::Local).unwrap();
        }
        let ids = HashMap::from([(root, 1), (child, 2), (sibling, 3)]);
        let entities = HashMap::from([(1, root), (2, child), (3, sibling)]);
        let mut sync = TransformSync::default();
        propagate_transforms(&mut world);
        sync.accept(sync.prepare(&world, &ids, &entities, 0), 0);

        world.insert_component(child, Transform2D::from_xy(2.0, 0.0));
        propagate_transforms(&mut world);
        sync.retry(sync.prepare(&world, &ids, &entities, 3));
        world.insert_component(child, Transform2D::default());
        propagate_transforms(&mut world);
        let retry = sync.prepare(&world, &ids, &entities, 3);
        assert_eq!(retry.world_updates.len(), 1);
        assert_eq!(retry.world_updates[0].id, 2);
        assert_eq!(
            retry.world_updates[0].transforms.transform2d.unwrap().x,
            0.0
        );
    }

    #[test]
    fn a_child_delta_is_sent_again_until_a_phase_accepts_it() {
        let mut world = World::new();
        let root = world.spawn();
        let child = world.spawn();
        world.insert_component(root, Transform2D::from_xy(2.0, 0.0));
        world.insert_component(child, Transform2D::from_xy(3.0, 0.0));
        set_parent(&mut world, child, Some(root), KeepTransform::Local).unwrap();
        let ids = HashMap::from([(root, 1), (child, 2)]);
        let entities = HashMap::from([(1, root), (2, child)]);
        let mut sync = TransformSync::default();

        propagate_transforms(&mut world);
        let first = sync.prepare(&world, &ids, &entities, 0);
        assert!(
            first.world_updates.is_empty(),
            "new children have their own data"
        );
        sync.accept(first, 0);
        assert!(sync
            .prepare(&world, &ids, &entities, 2)
            .world_updates
            .is_empty());

        world.insert_component(root, Transform2D::from_xy(7.0, 0.0));
        propagate_transforms(&mut world);
        for _ in 0..2 {
            let phase = sync.prepare(&world, &ids, &entities, 2);
            let [update] = &phase.world_updates[..] else {
                panic!("send only the changed child");
            };
            assert_eq!(update.id, 2);
            assert_eq!(update.transforms.transform2d.unwrap().x, 10.0);
        }
        sync.accept(sync.prepare(&world, &ids, &entities, 2), 2);
        assert!(sync
            .prepare(&world, &ids, &entities, 2)
            .world_updates
            .is_empty());
    }
}
