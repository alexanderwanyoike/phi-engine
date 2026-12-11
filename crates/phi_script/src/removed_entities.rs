use std::collections::HashMap;

use phi_core::{Entity, EntityHashMap, World};

/// Forgets the entities that are no longer in the world, for example because another tool
/// removed them, and gives their script ids. The ids are sorted, so the scripts get them in the
/// same order on each run.
pub(crate) fn forget_removed_entities(
    world: &World,
    world_to_js: &mut EntityHashMap<i64>,
    js_to_world: &mut HashMap<i64, Entity>,
) -> Vec<i64> {
    let mut removed = Vec::new();
    world_to_js.retain(|&entity, &mut id| {
        let alive = world.is_alive(entity);
        if !alive {
            removed.push(id);
        }
        alive
    });
    for id in &removed {
        js_to_world.remove(id);
    }
    removed.sort_unstable();
    removed
}
