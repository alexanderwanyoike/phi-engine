use std::collections::{BTreeMap, HashMap, HashSet};

use phi_core::{Entity, EntityHashMap, Transform2D, Transform3D, World};
use phi_scene::{ChildOf, WorldPosition};

use crate::script_tree::{ParentUpdate, ScriptTree};
use crate::wire_transforms::{TransformUpdate, WireTransforms, WorldLink, WorldPose};
use crate::world_reads::WorldReads;

#[derive(Default)]
pub(crate) struct TransformSync {
    retained_world: HashMap<i64, WorldPose>,
    pending_local: BTreeMap<i64, WireTransforms>,
    tree: ScriptTree,
    unaccepted_world: HashSet<i64>,
    removed_ids: Vec<i64>,
}

#[derive(Default)]
pub(crate) struct PhaseTransforms {
    pub(crate) world_updates: Vec<WorldLink>,
    pub(crate) local_updates: Vec<TransformUpdate>,
    pub(crate) parent_updates: Vec<ParentUpdate>,
    pub(crate) removed_ids: Vec<i64>,
    pub(crate) reads: WorldReads,
}

#[cfg(test)]
impl PhaseTransforms {
    pub(crate) fn world_value(&self, id: i64) -> WireTransforms {
        self.reads.read(id).unwrap().wire()
    }
}

impl TransformSync {
    pub(crate) fn reset_for_scene(&mut self, retry_cleanup: bool) {
        let outgoing = std::mem::take(self);
        if retry_cleanup {
            self.retained_world = outgoing.retained_world;
            self.removed_ids = outgoing.removed_ids;
        }
    }

    pub(crate) fn prepare(
        &self,
        world: &World,
        world_to_js: &EntityHashMap<i64>,
        js_to_world: &HashMap<i64, Entity>,
        last_accepted_id: i64,
    ) -> PhaseTransforms {
        let mut world_values = HashMap::new();
        for (entity, link) in world.query::<ChildOf>() {
            if world.is_alive(link.parent()) {
                if let Some(&id) = world_to_js.get(&entity) {
                    world_values.insert(id, WorldPose::capture(world, entity));
                }
            }
        }

        let mut world_updates: Vec<_> = world_values
            .keys()
            .filter(|&&id| {
                id <= last_accepted_id
                    && (self.unaccepted_world.contains(&id)
                        || !self.retained_world.contains_key(&id))
            })
            .map(|&id| WorldLink {
                id,
                use_local: false,
            })
            .collect();
        let previous_ids = self.retained_world.keys().chain(&self.unaccepted_world);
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
        let mut retiring = HashMap::new();
        for id in roots {
            retiring.insert(id, WorldPose::capture(world, js_to_world[&id]));
            world_updates.push(WorldLink {
                id,
                use_local: true,
            });
        }
        world_updates.sort_unstable_by_key(|update| update.id);

        let local_updates = self
            .pending_local
            .iter()
            .filter(|(id, _)| {
                js_to_world
                    .get(id)
                    .is_some_and(|&entity| world.is_alive(entity))
            })
            .map(|(&id, &transforms)| TransformUpdate { id, transforms })
            .collect();
        PhaseTransforms {
            world_updates,
            local_updates,
            parent_updates: self
                .tree
                .updates(world, world_to_js, js_to_world, last_accepted_id),
            removed_ids: self.removed_ids.clone(),
            reads: WorldReads {
                children: world_values,
                retiring,
            },
        }
    }

    pub(crate) fn retain_for_cleanup(
        &self,
        reads: &mut WorldReads,
        dead_ids: &[i64],
        ending_scene: bool,
    ) {
        if ending_scene {
            // Outgoing scripts can still read their child poses during cleanup.
            reads.children.extend(&self.retained_world);
            return;
        }
        for id in dead_ids.iter().chain(&self.removed_ids) {
            if let Some(pose) = self.retained_world.get(id) {
                reads.retiring.insert(*id, *pose);
            }
        }
    }

    pub(crate) fn accept(&mut self, phase: PhaseTransforms) {
        self.retained_world = phase.reads.children;
        self.unaccepted_world.clear();
        self.pending_local.clear();
        self.tree.accept(phase.parent_updates);
        self.removed_ids.clear();
    }

    pub(crate) fn retry(&mut self, phase: PhaseTransforms) {
        // An update can see a new pose before it throws. Cleanup must see that pose too.
        self.retained_world.extend(phase.reads.children);
        // The script host can fail before or after applying any of these deltas.
        self.unaccepted_world
            .extend(phase.world_updates.into_iter().map(|update| update.id));
        self.tree.retry(phase.parent_updates);
    }

    pub(crate) fn refresh_tree(&mut self, world: &World) {
        self.tree.refresh(world);
    }

    pub(crate) fn reparented(
        &mut self,
        world: &World,
        world_to_js: &EntityHashMap<i64>,
        entity: Entity,
        id: i64,
        parent: Option<i64>,
        keep_world: bool,
    ) {
        self.tree.changed(world, world_to_js, id, entity);
        if parent.is_none() {
            self.unaccepted_world.insert(id);
        }
        if keep_world {
            let local = WireTransforms {
                transform2d: world.get_component::<Transform2D>(entity).map(Into::into),
                transform3d: world.get_component::<Transform3D>(entity).map(Into::into),
            };
            self.pending_local.insert(id, local);
        }
    }

    pub(crate) fn reject_parent(
        &mut self,
        world: &World,
        world_to_js: &EntityHashMap<i64>,
        entity: Entity,
        id: i64,
    ) {
        self.tree.refused(world, world_to_js, id, entity);
    }

    pub(crate) fn removed(&mut self, id: i64) {
        self.removed_ids.push(id);
    }

    pub(crate) fn moved(
        &mut self,
        world: &World,
        entity: Entity,
        id: i64,
        position: WorldPosition,
    ) {
        let local = self.pending_local.entry(id).or_default();
        match position {
            WorldPosition::TwoD(_) => {
                local.transform2d = world.get_component::<Transform2D>(entity).map(Into::into)
            }
            WorldPosition::ThreeD(_) => {
                local.transform3d = world.get_component::<Transform3D>(entity).map(Into::into)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_scene::{propagate_transforms, set_parent, KeepTransform};

    use super::*;

    #[test]
    fn a_retry_reads_the_current_pose_without_sending_a_delta() {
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
        let ids = EntityHashMap::from_iter([(root, 1), (child, 2), (sibling, 3)]);
        let entities = HashMap::from([(1, root), (2, child), (3, sibling)]);
        let mut sync = TransformSync::default();
        propagate_transforms(&mut world);
        sync.accept(sync.prepare(&world, &ids, &entities, 0));

        world.insert_component(child, Transform2D::from_xy(2.0, 0.0));
        propagate_transforms(&mut world);
        sync.retry(sync.prepare(&world, &ids, &entities, 3));
        world.insert_component(child, Transform2D::default());
        propagate_transforms(&mut world);
        let retry = sync.prepare(&world, &ids, &entities, 3);
        assert!(retry.world_updates.is_empty());
        assert_eq!(retry.world_value(2).transform2d.unwrap().x, 0.0);
    }

    #[test]
    fn moving_a_parent_does_not_add_pose_data_to_the_step() {
        let mut world = World::new();
        let root = world.spawn();
        let child = world.spawn();
        world.insert_component(root, Transform2D::from_xy(2.0, 0.0));
        world.insert_component(child, Transform2D::from_xy(3.0, 0.0));
        set_parent(&mut world, child, Some(root), KeepTransform::Local).unwrap();
        let ids = EntityHashMap::from_iter([(root, 1), (child, 2)]);
        let entities = HashMap::from([(1, root), (2, child)]);
        let mut sync = TransformSync::default();

        propagate_transforms(&mut world);
        let first = sync.prepare(&world, &ids, &entities, 0);
        assert!(
            first.world_updates.is_empty(),
            "new children use the parent link"
        );
        sync.accept(first);
        assert!(sync
            .prepare(&world, &ids, &entities, 2)
            .world_updates
            .is_empty());

        world.insert_component(root, Transform2D::from_xy(7.0, 0.0));
        propagate_transforms(&mut world);
        for _ in 0..2 {
            let phase = sync.prepare(&world, &ids, &entities, 2);
            assert!(phase.world_updates.is_empty());
            assert_eq!(phase.world_value(2).transform2d.unwrap().x, 10.0);
        }
        sync.accept(sync.prepare(&world, &ids, &entities, 2));
        assert!(sync
            .prepare(&world, &ids, &entities, 2)
            .world_updates
            .is_empty());
    }
}
