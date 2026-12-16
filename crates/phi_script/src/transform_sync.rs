use std::collections::{BTreeMap, HashMap, HashSet};

use phi_core::{Entity, EntityHashMap, Transform2D, Transform3D, World};
use phi_scene::{ChildOf, Children, WorldPosition};
use serde::Serialize;

use crate::wire_transforms::{TransformUpdate, WireTransforms, WorldLink, WorldPose};
use crate::world_reads::WorldReads;

#[derive(Default)]
pub(crate) struct TransformSync {
    accepted_world: HashMap<i64, WorldPose>,
    pending_local: BTreeMap<i64, WireTransforms>,
    script_parents: HashMap<i64, i64>,
    rejected_parents: BTreeMap<i64, ParentUpdate>,
    unaccepted_world: HashSet<i64>,
    removed_ids: Vec<i64>,
}

#[derive(Default)]
pub(crate) struct PhaseTransforms {
    pub(crate) world_updates: Vec<WorldLink>,
    pub(crate) local_updates: Vec<TransformUpdate>,
    pub(crate) parent_updates: Vec<ParentUpdate>,
    pub(crate) stale_tree: bool,
    pub(crate) removed_ids: Vec<i64>,
    pub(crate) reads: WorldReads,
    new_parents: HashMap<i64, i64>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct ParentUpdate {
    id: i64,
    parent: Option<i64>,
    parent_index: Option<usize>,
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
            self.accepted_world = outgoing.accepted_world;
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
        let mut new_parents = HashMap::new();
        let mut stale_tree = false;
        for (entity, link) in world.query::<ChildOf>() {
            let parent = link.parent();
            if !world.is_alive(parent) {
                continue;
            }
            let Some(&id) = world_to_js.get(&entity) else {
                continue;
            };
            world_values.insert(id, WorldPose::capture(world, entity));
            if let Some(&parent_id) = world_to_js.get(&parent) {
                if id > last_accepted_id {
                    new_parents.insert(id, parent_id);
                } else if self.script_parents.get(&id) != Some(&parent_id) {
                    stale_tree = true;
                }
            }
        }
        // External reparenting preserves the script link while its old parent is alive.
        for (&id, &parent_id) in &self.script_parents {
            if !script_knows_parent(world, js_to_world, parent_id)
                || self.rejected_parents.contains_key(&id)
            {
                continue;
            }
            if let Some(&entity) = js_to_world
                .get(&id)
                .filter(|&&entity| world.is_alive(entity))
            {
                if world.get_component::<ChildOf>(entity).is_none() {
                    stale_tree = true;
                }
                world_values
                    .entry(id)
                    .or_insert_with(|| WorldPose::capture(world, entity));
            }
        }

        let mut world_updates: Vec<_> = world_values
            .keys()
            .filter(|&&id| {
                id <= last_accepted_id
                    && (self.unaccepted_world.contains(&id)
                        || !self.accepted_world.contains_key(&id))
            })
            .map(|&id| WorldLink {
                id,
                use_local: false,
            })
            .collect();
        let previous_ids = self.accepted_world.keys().chain(&self.unaccepted_world);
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
            if self.script_parents.contains_key(&id) {
                retiring.insert(id, WorldPose::capture(world, js_to_world[&id]));
            }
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
        let mut parent_updates: Vec<_> = self.rejected_parents.values().copied().collect();
        for update in &mut parent_updates {
            if let Some(&entity) = js_to_world
                .get(&update.id)
                .filter(|&&entity| world.is_alive(entity))
            {
                let actual_parent = world.get_component::<ChildOf>(entity).map(ChildOf::parent);
                update.parent = actual_parent.and_then(|parent| world_to_js.get(&parent).copied());
                update.parent_index =
                    actual_parent.and_then(|parent| sibling_index(world, parent, entity));
            }
        }
        parent_updates.sort_by_key(|update| (update.parent, update.parent_index));
        PhaseTransforms {
            world_updates,
            local_updates,
            parent_updates,
            stale_tree,
            removed_ids: self.removed_ids.clone(),
            reads: WorldReads {
                children: world_values,
                retiring,
            },
            new_parents,
        }
    }

    pub(crate) fn retain_for_cleanup(
        &self,
        reads: &mut WorldReads,
        dead_ids: &[i64],
        ending_scene: bool,
    ) {
        if ending_scene {
            // The outgoing scripts still have the links of the last accepted phase.
            reads.children.extend(&self.accepted_world);
            return;
        }
        for id in dead_ids.iter().chain(&self.removed_ids) {
            if let Some(pose) = self.accepted_world.get(id) {
                reads.retiring.insert(*id, *pose);
            }
        }
    }

    pub(crate) fn accept(
        &mut self,
        world: &World,
        js_to_world: &HashMap<i64, Entity>,
        phase: PhaseTransforms,
    ) {
        self.script_parents.retain(|id, &mut parent_id| {
            phase.reads.children.contains_key(id)
                && script_knows_parent(world, js_to_world, parent_id)
        });
        self.script_parents.extend(phase.new_parents);
        for update in phase.parent_updates {
            if let Some(parent) = update.parent {
                self.script_parents.insert(update.id, parent);
            } else {
                self.script_parents.remove(&update.id);
            }
        }
        self.accepted_world = phase.reads.children;
        self.unaccepted_world.clear();
        self.pending_local.clear();
        self.rejected_parents.clear();
        self.removed_ids.clear();
    }

    pub(crate) fn retry(&mut self, phase: PhaseTransforms) {
        // A new child can reach onDestroy before its first successful step.
        for (id, pose) in phase.reads.children {
            self.accepted_world.entry(id).or_insert(pose);
        }
        // The script host can fail before or after applying any of these deltas.
        self.unaccepted_world
            .extend(phase.world_updates.into_iter().map(|update| update.id));
    }

    pub(crate) fn reparented(
        &mut self,
        world: &World,
        entity: Entity,
        id: i64,
        parent: Option<i64>,
        keep_world: bool,
    ) {
        self.rejected_parents.remove(&id);
        match parent {
            Some(parent) => {
                self.script_parents.insert(id, parent);
            }
            None => {
                if self.script_parents.remove(&id).is_some() {
                    self.unaccepted_world.insert(id);
                }
            }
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
        js_to_world: &HashMap<i64, Entity>,
        entity: Entity,
        id: i64,
    ) {
        let parent = self.script_parents.get(&id).copied();
        let parent_index = parent
            .and_then(|parent| js_to_world.get(&parent))
            .and_then(|&parent| sibling_index(world, parent, entity));
        self.rejected_parents.insert(
            id,
            ParentUpdate {
                id,
                parent,
                parent_index,
            },
        );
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

fn sibling_index(world: &World, parent: Entity, entity: Entity) -> Option<usize> {
    world
        .get_component::<Children>(parent)?
        .as_slice()
        .iter()
        .position(|&child| child == entity)
}

fn script_knows_parent(world: &World, js_to_world: &HashMap<i64, Entity>, id: i64) -> bool {
    js_to_world
        .get(&id)
        .is_some_and(|&entity| world.is_alive(entity))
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
        sync.accept(&world, &entities, sync.prepare(&world, &ids, &entities, 0));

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
        sync.accept(&world, &entities, first);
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
        sync.accept(&world, &entities, sync.prepare(&world, &ids, &entities, 2));
        assert!(sync
            .prepare(&world, &ids, &entities, 2)
            .world_updates
            .is_empty());
    }
}
