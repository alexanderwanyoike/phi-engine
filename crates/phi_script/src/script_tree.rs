//! The tree that the scripts last had, so Rust can send the parent changes of other tools.
//!
//! As in `ScriptCopies`, this compares the world with a copy (ADR 0018).

use std::collections::{BTreeMap, HashMap};

use phi_core::{Entity, EntityHashMap, World};
use phi_scene::{ancestors, Children};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub(crate) struct ParentUpdate {
    id: i64,
    parent: Option<i64>,
    /// The child before this one, or `None` for the first child. An index is not sufficient,
    /// because the scripts can have a removed child or a spawn that Rust does not have.
    after: Option<i64>,
    #[serde(skip)]
    index: usize,
}

impl ParentUpdate {
    fn read(world: &World, world_to_js: &EntityHashMap<i64>, id: i64, entity: Entity) -> Self {
        let id_of = |entity: Entity| world_to_js.get(&entity).copied();
        let parent = ancestors(world, entity).next();
        let siblings = parent
            .and_then(|parent| world.get_component::<Children>(parent))
            .map_or(&[][..], Children::as_slice);
        let index = siblings.iter().position(|&child| child == entity);
        let index = index.unwrap_or_default();
        Self {
            id,
            parent: parent.and_then(id_of),
            after: siblings[..index].iter().rev().copied().find_map(id_of),
            index,
        }
    }
}

#[derive(Default)]
pub(crate) struct ScriptTree {
    children: EntityHashMap<Vec<Entity>>,
    /// The links that the scripts can have wrong: those of the parent changes that Rust refused,
    /// and those of a failed step and of its retry.
    unaccepted: BTreeMap<i64, ParentUpdate>,
    /// The step before failed. The scripts then join their pending changes with those of Rust, and
    /// the result can be different from the world. So the links of this step go one more time.
    retrying: bool,
}

impl ScriptTree {
    /// The links to send, with the children of each parent in their order.
    pub(crate) fn updates(
        &self,
        world: &World,
        world_to_js: &EntityHashMap<i64>,
        js_to_world: &HashMap<i64, Entity>,
        last_accepted_id: i64,
    ) -> Vec<ParentUpdate> {
        let is_new = |child| {
            world_to_js
                .get(&child)
                .is_none_or(|&id| id > last_accepted_id)
        };
        let unaccepted = self.unaccepted.keys().filter_map(|id| js_to_world.get(id));
        let mut updates = self.unaccepted.clone();
        for entity in self
            .moved(world, is_new)
            .into_iter()
            .chain(unaccepted.copied())
        {
            if let Some(&id) = world_to_js.get(&entity) {
                updates.insert(id, ParentUpdate::read(world, world_to_js, id, entity));
            }
        }
        let mut updates: Vec<_> = updates.into_values().collect();
        updates.sort_by_key(|update| (update.parent, update.index));
        updates
    }

    /// The entities that have another parent or another place among its children than in the copy.
    fn moved(&self, world: &World, is_new: impl Fn(Entity) -> bool) -> Vec<Entity> {
        let mut moved = Vec::new();
        for (parent, children) in world.query::<Children>() {
            let copy = self.children.get(&parent).map_or(&[][..], Vec::as_slice);
            if children.as_slice() == copy {
                continue;
            }
            let mut rest = copy.iter();
            for &child in children.as_slice() {
                if is_new(child) {
                    // The scripts add a new child at the end, so each child after it moved.
                    rest = [].iter();
                    continue;
                }
                let mut later = rest.clone();
                if later.any(|&copied| copied == child) {
                    rest = later;
                } else {
                    moved.push(child);
                }
            }
        }
        for (&parent, copy) in &self.children {
            let children = world.get_component::<Children>(parent);
            if children.is_none_or(|children| children.as_slice() != copy) {
                let roots = copy.iter().copied();
                moved.extend(roots.filter(|&child| ancestors(world, child).next().is_none()));
            }
        }
        moved
    }

    pub(crate) fn accept(&mut self, sent: Vec<ParentUpdate>) {
        self.unaccepted.clear();
        if self.retrying {
            self.keep(sent);
        }
    }

    pub(crate) fn retry(&mut self, sent: Vec<ParentUpdate>) {
        self.retrying = true;
        self.keep(sent);
    }

    fn keep(&mut self, sent: Vec<ParentUpdate>) {
        self.unaccepted
            .extend(sent.into_iter().map(|update| (update.id, update)));
    }

    pub(crate) fn changed(
        &mut self,
        world: &World,
        world_to_js: &EntityHashMap<i64>,
        id: i64,
        entity: Entity,
    ) {
        if self.retrying {
            self.refused(world, world_to_js, id, entity);
        } else {
            self.unaccepted.remove(&id);
        }
    }

    pub(crate) fn refused(
        &mut self,
        world: &World,
        world_to_js: &EntityHashMap<i64>,
        id: i64,
        entity: Entity,
    ) {
        let link = ParentUpdate::read(world, world_to_js, id, entity);
        self.unaccepted.insert(id, link);
    }

    /// After a successful step and its commands, the scripts have the tree of the world, apart from
    /// the unaccepted links.
    pub(crate) fn refresh(&mut self, world: &World) {
        self.retrying = false;
        self.children.clear();
        let children = world.query::<Children>().into_iter();
        self.children
            .extend(children.map(|(parent, children)| (parent, children.as_slice().to_vec())));
    }
}

#[cfg(test)]
mod tests {
    use phi_scene::{despawn_tree, set_parent, KeepTransform};

    use super::*;

    #[test]
    fn only_a_parent_change_of_a_tool_gives_data() {
        let mut world = World::new();
        let [cart, wagon, lamp, bell, new] = std::array::from_fn(|_| world.spawn());
        let put = |world: &mut World, child, parent| {
            set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
        };
        put(&mut world, lamp, cart);
        put(&mut world, bell, cart);
        let mut ids =
            EntityHashMap::from_iter([(cart, 1), (wagon, 2), (lamp, 3), (bell, 4), (new, 5)]);
        let entities = HashMap::from([(1, cart), (2, wagon), (3, lamp), (4, bell), (5, new)]);
        let mut tree = ScriptTree::default();
        assert_eq!(tree.updates(&world, &ids, &entities, 0), []);

        tree.refresh(&world);
        put(&mut world, new, cart);
        despawn_tree(&mut world, lamp);
        ids.remove(&lamp);
        assert_eq!(tree.updates(&world, &ids, &entities, 4), []);

        put(&mut world, bell, wagon);
        let sent = serde_json::to_value(tree.updates(&world, &ids, &entities, 4)).unwrap();
        assert_eq!(
            sent,
            serde_json::json!([{ "id": 4, "parent": 2, "after": null }])
        );
    }
}
