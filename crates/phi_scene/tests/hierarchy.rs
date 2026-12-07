//! Tests the tree of entities: parents, children and the removal of a tree.

use phi_core::{Entity, World};
use phi_scene::{
    ancestors, descendants, despawn_tree, set_parent, ChildOf, Children, HierarchyError,
    KeepTransform,
};

fn attach(world: &mut World, child: Entity, parent: Entity) {
    set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
}

fn parent_of(world: &World, child: Entity) -> Option<Entity> {
    world.get_component::<ChildOf>(child).map(ChildOf::parent)
}

fn children_of(world: &World, parent: Entity) -> Vec<Entity> {
    world
        .get_component::<Children>(parent)
        .map(|children| children.as_slice().to_vec())
        .unwrap_or_default()
}

#[test]
fn a_new_child_goes_at_the_end_of_the_children() {
    let mut world = World::new();
    let parent = world.spawn();
    let [a, b, c] = [world.spawn(), world.spawn(), world.spawn()];

    attach(&mut world, b, parent);
    attach(&mut world, a, parent);
    attach(&mut world, c, parent);

    assert_eq!(children_of(&world, parent), [b, a, c]);
    assert_eq!(parent_of(&world, a), Some(parent));
}

#[test]
fn a_child_that_moves_to_another_parent_leaves_its_old_parent() {
    let mut world = World::new();
    let [old, new] = [world.spawn(), world.spawn()];
    let [a, b] = [world.spawn(), world.spawn()];
    attach(&mut world, a, old);
    attach(&mut world, b, old);

    attach(&mut world, a, new);

    assert_eq!(children_of(&world, old), [b]);
    assert_eq!(children_of(&world, new), [a]);
    assert_eq!(parent_of(&world, a), Some(new));
}

#[test]
fn the_same_parent_again_moves_the_child_to_the_end() {
    let mut world = World::new();
    let parent = world.spawn();
    let [a, b] = [world.spawn(), world.spawn()];
    attach(&mut world, a, parent);
    attach(&mut world, b, parent);

    attach(&mut world, a, parent);

    assert_eq!(children_of(&world, parent), [b, a]);
}

#[test]
fn no_parent_makes_the_child_a_root_and_removes_empty_children() {
    let mut world = World::new();
    let [parent, child] = [world.spawn(), world.spawn()];
    attach(&mut world, child, parent);

    set_parent(&mut world, child, None, KeepTransform::Local).unwrap();

    assert_eq!(parent_of(&world, child), None);
    assert!(world.get_component::<Children>(parent).is_none());
}

#[test]
fn an_entity_cannot_be_its_own_parent() {
    let mut world = World::new();
    let entity = world.spawn();

    let error = set_parent(&mut world, entity, Some(entity), KeepTransform::Local).unwrap_err();

    assert!(matches!(
        error,
        HierarchyError::Cycle { child, parent }
            if child == entity.to_u64() && parent == entity.to_u64()
    ));
    assert_eq!(parent_of(&world, entity), None);
}

#[test]
fn a_descendant_cannot_be_the_parent_and_the_tree_does_not_change() {
    let mut world = World::new();
    let [root, middle, leaf] = [world.spawn(), world.spawn(), world.spawn()];
    attach(&mut world, middle, root);
    attach(&mut world, leaf, middle);

    let error = set_parent(&mut world, root, Some(leaf), KeepTransform::Local).unwrap_err();

    assert!(matches!(
        error,
        HierarchyError::Cycle { child, parent }
            if child == root.to_u64() && parent == leaf.to_u64()
    ));
    assert_eq!(
        error.to_string(),
        format!(
            "entity {} is in the tree of entity {}, so it cannot be its parent",
            leaf.to_u64(),
            root.to_u64()
        )
    );
    assert_eq!(parent_of(&world, root), None);
    assert!(world.get_component::<Children>(leaf).is_none());
}

#[test]
fn the_cycle_check_follows_the_parents_also_when_children_was_removed() {
    let mut world = World::new();
    let [root, leaf] = [world.spawn(), world.spawn()];
    attach(&mut world, leaf, root);
    world.remove_component::<Children>(root);

    let result = set_parent(&mut world, root, Some(leaf), KeepTransform::Local);

    assert!(matches!(result, Err(HierarchyError::Cycle { .. })));
    assert_eq!(parent_of(&world, root), None);
}

#[test]
fn an_unknown_child_or_parent_gives_an_error() {
    let mut world = World::new();
    let alive = world.spawn();
    let gone = world.spawn();
    world.despawn(gone);

    let child_error = set_parent(&mut world, gone, Some(alive), KeepTransform::Local).unwrap_err();
    let parent_error = set_parent(&mut world, alive, Some(gone), KeepTransform::Local).unwrap_err();

    assert!(matches!(child_error, HierarchyError::EntityNotFound(id) if id == gone.to_u64()));
    assert!(matches!(parent_error, HierarchyError::ParentNotFound(id) if id == gone.to_u64()));
    assert_eq!(parent_of(&world, alive), None);
}

#[test]
fn descendants_are_depth_first_in_child_order() {
    let mut world = World::new();
    let [root, a, a1, a2, b, b1] = [
        world.spawn(),
        world.spawn(),
        world.spawn(),
        world.spawn(),
        world.spawn(),
        world.spawn(),
    ];
    attach(&mut world, a, root);
    attach(&mut world, b, root);
    attach(&mut world, a1, a);
    attach(&mut world, a2, a);
    attach(&mut world, b1, b);

    assert_eq!(descendants(&world, root), [a, a1, a2, b, b1]);
    assert_eq!(ancestors(&world, b1).collect::<Vec<_>>(), [b, root]);
    assert!(descendants(&world, b1).is_empty());
    assert_eq!(ancestors(&world, root).count(), 0);
}

#[test]
fn despawn_tree_removes_a_subtree_and_the_link_from_its_parent() {
    let mut world = World::new();
    let [root, keep, remove, child, grandchild] = [
        world.spawn(),
        world.spawn(),
        world.spawn(),
        world.spawn(),
        world.spawn(),
    ];
    attach(&mut world, keep, root);
    attach(&mut world, remove, root);
    attach(&mut world, child, remove);
    attach(&mut world, grandchild, child);

    assert!(despawn_tree(&mut world, remove));

    for gone in [remove, child, grandchild] {
        assert!(!world.is_alive(gone));
    }
    assert!(world.is_alive(root) && world.is_alive(keep));
    assert_eq!(children_of(&world, root), [keep]);
    assert!(!despawn_tree(&mut world, remove));
}

#[test]
fn a_deep_tree_does_not_overflow_the_stack() {
    const DEPTH: usize = 100_000;
    let mut world = World::new();
    let leaf = world.spawn();
    let mut root = leaf;
    // From the leaf up, so each cycle check walks the ancestors of a new root only.
    for _ in 0..DEPTH {
        let parent = world.spawn();
        attach(&mut world, root, parent);
        root = parent;
    }

    assert_eq!(ancestors(&world, leaf).count(), DEPTH);
    assert_eq!(descendants(&world, root).len(), DEPTH);
    assert!(matches!(
        set_parent(&mut world, root, Some(leaf), KeepTransform::Local),
        Err(HierarchyError::Cycle { .. })
    ));

    assert!(despawn_tree(&mut world, root));
    assert_eq!(world.entity_count(), 0);
}

#[test]
fn a_child_whose_parent_was_removed_with_world_despawn_acts_as_a_root() {
    let mut world = World::new();
    let [parent, child, grandchild, other] =
        [world.spawn(), world.spawn(), world.spawn(), world.spawn()];
    attach(&mut world, child, parent);
    attach(&mut world, grandchild, child);

    world.despawn(parent);

    assert_eq!(ancestors(&world, grandchild).collect::<Vec<_>>(), [child]);
    attach(&mut world, child, other);
    assert_eq!(children_of(&world, other), [child]);
    assert!(despawn_tree(&mut world, other));
    assert_eq!(world.entity_count(), 0);
}

#[test]
fn the_tree_skips_a_child_that_was_removed_with_world_despawn() {
    let mut world = World::new();
    let [parent, gone, kept, grandchild] =
        [world.spawn(), world.spawn(), world.spawn(), world.spawn()];
    attach(&mut world, gone, parent);
    attach(&mut world, kept, parent);
    attach(&mut world, grandchild, gone);

    world.despawn(gone);

    assert_eq!(descendants(&world, parent), [kept]);
    assert!(despawn_tree(&mut world, parent));
    assert!(!world.is_alive(kept));
    assert!(world.is_alive(grandchild));
}
