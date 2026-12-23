use std::collections::{BTreeMap, HashMap};

use phi_core::{Entity, Name, World};
use phi_scene::ancestors;

/// The key of each named entity in a [`super::GameState`], and the number of entities that
/// share each key that is not unique.
pub(super) struct StateKeys {
    pub(super) entities: Vec<(Entity, String)>,
    pub(super) duplicates: BTreeMap<String, usize>,
}

impl StateKeys {
    /// `named` has the entities that give a value to the state, with their names.
    pub(super) fn of(world: &World, named: &[(Entity, &str)]) -> Self {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for (_, name) in named {
            *counts.entry(name).or_default() += 1;
        }
        let mut by_key: BTreeMap<String, Vec<Entity>> = BTreeMap::new();
        for &(entity, name) in named {
            let key = if counts[name] == 1 {
                name.to_owned()
            } else {
                path(world, entity, name)
            };
            by_key.entry(key).or_default().push(entity);
        }
        let mut keys = Self {
            entities: Vec::new(),
            duplicates: BTreeMap::new(),
        };
        for (key, entities) in by_key {
            if let [entity] = entities[..] {
                keys.entities.push((entity, key));
            } else {
                keys.duplicates.insert(key, entities.len());
            }
        }
        keys
    }
}

/// The names of the named ancestors from the top, then the name of the entity. An ancestor with
/// no value in the state is in the path too, because the path must tell instances apart.
fn path(world: &World, entity: Entity, name: &str) -> String {
    let mut names: Vec<&str> = ancestors(world, entity)
        .filter_map(|ancestor| world.get_component::<Name>(ancestor))
        .map(|Name(name)| name.as_str())
        .collect();
    names.reverse();
    names.push(name);
    names.join("/")
}
