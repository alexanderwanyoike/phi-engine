//! A system that reads one component of many entities looks up the table of that component once.

use phi_core::World;

#[derive(Debug, PartialEq)]
struct Speed(u32);

#[test]
fn the_table_of_a_component_has_each_entity_that_has_it() {
    let mut world = World::new();
    assert!(world.components::<Speed>().is_none());
    let fast = world.spawn();
    let still = world.spawn();
    world.insert_component(fast, Speed(9));

    let table = world
        .components::<Speed>()
        .expect("a table after the first insert");

    assert_eq!(table.get(&fast), Some(&Speed(9)));
    assert_eq!(table.get(&still), None);
    assert_eq!(table.len(), 1);
}
