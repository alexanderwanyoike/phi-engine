//! The maps with `Entity` and `TypeId` keys use fast hashers, as in Bevy.

use std::any::TypeId;
use std::hash::BuildHasher;

use phi_core::{Entity, EntityHashMap, TypeIdMap};

#[test]
fn an_entity_hashes_to_its_bits_times_the_fibonacci_constant() {
    let entity = Entity {
        index: 7,
        generation: 3,
    };
    assert_eq!(
        EntityHashMap::<()>::default().hasher().hash_one(entity),
        entity.to_u64().wrapping_mul(0x9e37_79b9_0000_0001)
    );
}

#[test]
fn an_entity_map_finds_inserts_and_removes_each_generation_of_an_index() {
    let mut map = EntityHashMap::default();
    for index in 0..1_000 {
        for generation in 0..3 {
            map.insert(Entity { index, generation }, (index, generation));
        }
    }
    assert_eq!(map.len(), 3_000);
    assert_eq!(
        map.remove(&Entity {
            index: 500,
            generation: 1
        }),
        Some((500, 1))
    );
    assert_eq!(
        map.get(&Entity {
            index: 500,
            generation: 1
        }),
        None
    );
    assert_eq!(
        map.get(&Entity {
            index: 500,
            generation: 2
        }),
        Some(&(500, 2))
    );
    assert_eq!(
        map.get(&Entity {
            index: 999,
            generation: 0
        }),
        Some(&(999, 0))
    );
}

#[test]
fn a_type_id_map_keeps_one_value_for_each_type() {
    let mut map = TypeIdMap::default();
    map.insert(TypeId::of::<u8>(), "u8");
    map.insert(TypeId::of::<String>(), "String");
    map.insert(TypeId::of::<Entity>(), "Entity");
    assert_eq!(map.get(&TypeId::of::<String>()), Some(&"String"));
    assert_eq!(map.remove(&TypeId::of::<u8>()), Some("u8"));
    assert_eq!(map.len(), 2);
}
