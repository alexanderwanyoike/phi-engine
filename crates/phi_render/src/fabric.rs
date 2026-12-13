mod panel;
#[cfg(test)]
mod tests;

use panel::{Contact, Panel, PIN};
use phi_core::{Entity, Name, Time, Vec3, World};
use phi_scene::{GlobalTransform3D, SkinnedMesh3D};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Default)]
struct Fabric {
    panels: HashMap<Entity, Panel>,
    offsets: HashMap<Entity, Vec3>,
}

pub fn offset(world: &World, joint: Entity) -> Option<Vec3> {
    world.get_resource::<Fabric>()?.offsets.get(&joint).copied()
}

pub fn simulate(world: &mut World) {
    let Some(time) = world.get_resource::<Time>() else {
        return;
    };
    if time.paused.is_some() {
        return;
    }
    let dt = time.delta;
    let mut state = world.remove_resource::<Fabric>().unwrap_or_default();
    state.offsets.clear();
    let mut seen = HashSet::new();
    let mut live = HashSet::new();
    for (_, skin) in world.query::<SkinnedMesh3D>() {
        if !seen.insert((skin.model_root, skin.skin)) {
            continue;
        }
        let mut sheets = BTreeMap::<&str, BTreeMap<usize, (Entity, Vec3)>>::new();
        let mut contacts = Vec::new();
        for &joint in &skin.joints {
            let Some(name) = world.get_component::<Name>(joint) else {
                continue;
            };
            let Some(t) = world.get_component::<GlobalTransform3D>(joint) else {
                continue;
            };
            let center = t.0.translation.into();
            let radius = match name.0.as_str() {
                "LeftArm" | "RightArm" => 0.078,
                "Spine" => 0.105,
                "Spine01" | "Spine02" | "Hips" => 0.13,
                "Head" => 0.135,
                _ => 0.0,
            };
            if radius > 0.0 {
                contacts.push(Contact {
                    center,
                    radius: radius * t.0.matrix3.x_axis.length(),
                });
            }
            let Some((id, index)) = name
                .0
                .strip_prefix("Fabric_")
                .and_then(|n| n.split_once('_'))
            else {
                continue;
            };
            let Ok(i) = index.parse() else { continue };
            sheets.entry(id).or_default().insert(i, (joint, center));
        }
        for grid in sheets.values() {
            if grid.len() <= PIN || grid.len() % 3 != 0 || !grid.keys().copied().eq(0..grid.len()) {
                continue;
            }
            let key = grid[&0].0;
            if !live.insert(key) {
                continue;
            }
            let points: Vec<_> = grid.values().map(|p| p.1).collect();
            let panel = state
                .panels
                .entry(key)
                .and_modify(|p| p.step(&points, dt, &contacts))
                .or_insert_with(|| Panel::new(&points, &contacts));
            for ((joint, p), q) in grid.values().zip(&panel.pos) {
                state.offsets.insert(*joint, *q - *p);
            }
        }
    }
    state.panels.retain(|key, _| live.contains(key));
    world.insert_resource(state);
}
