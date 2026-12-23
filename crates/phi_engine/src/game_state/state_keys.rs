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
    pub(super) fn of(world: &World) -> Self {
        let named = world.query::<Name>();
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for (_, Name(name)) in &named {
            *counts.entry(name.as_str()).or_default() += 1;
        }
        let mut by_key: BTreeMap<String, Vec<Entity>> = BTreeMap::new();
        for (entity, Name(name)) in &named {
            let key = if counts[name.as_str()] == 1 {
                name.clone()
            } else {
                path(world, *entity, name)
            };
            by_key.entry(key).or_default().push(*entity);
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

/// The names of the named ancestors from the top, then the name of the entity.
fn path(world: &World, entity: Entity, name: &str) -> String {
    let mut names: Vec<&str> = ancestors(world, entity)
        .filter_map(|ancestor| world.get_component::<Name>(ancestor))
        .map(|Name(name)| name.as_str())
        .collect();
    names.reverse();
    names.push(name);
    names.join("/")
}
