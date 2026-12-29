//! Tests `Hidden`, which hides an entity and all entities below it.

use phi_core::{Entity, Transform2D, Transform3D, World};
use phi_scene::{
    propagate_transforms, set_parent, visible_in_tree, visible_in_tree_now, Hidden, HiddenInTree,
    KeepTransform,
};

fn spawn_3d(world: &mut World, parent: Option<Entity>) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::default());
    if let Some(parent) = parent {
        set_parent(world, entity, Some(parent), KeepTransform::Local).unwrap();
    }
    entity
}

fn spawn_2d(world: &mut World, parent: Option<Entity>) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::default());
    if let Some(parent) = parent {
        set_parent(world, entity, Some(parent), KeepTransform::Local).unwrap();
    }
    entity
}

/// A root with a child and a grandchild.
fn tree(world: &mut World, spawn: fn(&mut World, Option<Entity>) -> Entity) -> [Entity; 3] {
    let root = spawn(world, None);
    let child = spawn(world, Some(root));
    let grandchild = spawn(world, Some(child));
    [root, child, grandchild]
}

fn visible(world: &World, entities: &[Entity]) -> Vec<bool> {
    entities
        .iter()
        .map(|&entity| visible_in_tree(world, entity))
        .collect()
}

fn markers(world: &World) -> usize {
    world
        .components::<HiddenInTree>()
        .map_or(0, |map| map.len())
}

#[test]
fn a_hidden_root_hides_its_tree_in_3d_and_2d() {
    for spawn in [spawn_3d, spawn_2d] {
        let mut world = World::new();
        let hidden = tree(&mut world, spawn);
        let shown = tree(&mut world, spawn);
        world.insert_component(hidden[0], Hidden);
        propagate_transforms(&mut world);
        assert_eq!(visible(&world, &hidden), [false; 3]);
        assert_eq!(visible(&world, &shown), [true; 3]);
    }
}

#[test]
fn a_hidden_child_hides_only_its_own_tree() {
    let mut world = World::new();
    let entities = tree(&mut world, spawn_3d);
    world.insert_component(entities[1], Hidden);
    propagate_transforms(&mut world);
    assert_eq!(visible(&world, &entities), [true, false, false]);
}

#[test]
fn a_parent_with_no_transform_or_of_the_other_kind_hides_its_children() {
    let mut world = World::new();
    let plain = world.spawn();
    let flat = spawn_2d(&mut world, None);
    let below_plain = spawn_3d(&mut world, Some(plain));
    let below_flat = spawn_3d(&mut world, Some(flat));
    world.insert_component(plain, Hidden);
    world.insert_component(flat, Hidden);
    propagate_transforms(&mut world);
    assert_eq!(
        visible(&world, &[plain, flat, below_plain, below_flat]),
        [false; 4]
    );
}

#[test]
fn a_new_parent_a_despawned_parent_and_a_new_child_are_correct_in_the_next_walk() {
    let mut world = World::new();
    let hidden = spawn_3d(&mut world, None);
    let shown = spawn_3d(&mut world, None);
    world.insert_component(hidden, Hidden);
    let moved_out = spawn_3d(&mut world, Some(hidden));
    let moved_in = spawn_3d(&mut world, Some(shown));
    let kept = spawn_3d(&mut world, Some(hidden));
    propagate_transforms(&mut world);
    assert_eq!(
        visible(&world, &[moved_out, moved_in, kept]),
        [false, true, false]
    );

    set_parent(&mut world, moved_out, Some(shown), KeepTransform::Local).unwrap();
    set_parent(&mut world, moved_in, Some(hidden), KeepTransform::Local).unwrap();
    let new_child = spawn_3d(&mut world, Some(hidden));
    propagate_transforms(&mut world);
    assert_eq!(
        visible(&world, &[moved_out, moved_in, new_child]),
        [true, false, false]
    );

    world.despawn(hidden);
    propagate_transforms(&mut world);
    assert_eq!(visible(&world, &[kept, moved_in, new_child]), [true; 3]);
}

#[test]
fn the_markers_go_in_the_walk_after_the_last_hidden_goes() {
    let mut world = World::new();
    let entities = tree(&mut world, spawn_3d);
    world.insert_component(entities[0], Hidden);
    propagate_transforms(&mut world);
    assert_eq!(markers(&world), 3);
    world.remove_component::<Hidden>(entities[0]);
    propagate_transforms(&mut world);
    assert_eq!(markers(&world), 0);
    assert_eq!(visible(&world, &entities), [true; 3]);
}

#[test]
fn a_world_with_no_hidden_has_no_markers() {
    let mut world = World::new();
    tree(&mut world, spawn_3d);
    tree(&mut world, spawn_2d);
    propagate_transforms(&mut world);
    assert_eq!(markers(&world), 0);
}

/// `visible_in_tree_now` reads the tree without the walk, for the extract of tools. Both must
/// agree on each entity.
#[test]
fn the_reader_of_the_walk_and_the_reader_now_agree() {
    let mut world = World::new();
    let plain = world.spawn();
    let in_3d = tree(&mut world, spawn_3d);
    let in_2d = tree(&mut world, spawn_2d);
    set_parent(&mut world, in_2d[0], Some(plain), KeepTransform::Local).unwrap();
    let mixed = spawn_2d(&mut world, Some(in_3d[2]));
    world.insert_component(in_3d[1], Hidden);
    world.insert_component(plain, Hidden);
    propagate_transforms(&mut world);
    for entity in in_3d.into_iter().chain(in_2d).chain([plain, mixed]) {
        assert_eq!(
            visible_in_tree(&world, entity),
            visible_in_tree_now(&world, entity),
            "the readers disagree on {entity:?}"
        );
    }
    assert_eq!(
        visible(&world, &[in_3d[0], in_3d[2], in_2d[2], mixed]),
        [true, false, false, false]
    );
}

#[test]
fn a_3d_parent_or_a_parent_with_no_transform_hides_its_2d_children() {
    let mut world = World::new();
    let plain = world.spawn();
    let deep = spawn_3d(&mut world, None);
    let below_plain = spawn_2d(&mut world, Some(plain));
    let below_deep = spawn_2d(&mut world, Some(deep));
    world.insert_component(plain, Hidden);
    world.insert_component(deep, Hidden);
    propagate_transforms(&mut world);
    assert_eq!(
        visible(&world, &[plain, deep, below_plain, below_deep]),
        [false; 4]
    );
}
