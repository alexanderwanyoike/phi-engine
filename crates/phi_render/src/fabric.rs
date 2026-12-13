mod panel;
#[cfg(test)]
mod tests;

use panel::{Contact, Panel, PIN};
use phi_core::{Entity, Name, Time, Vec3, World};
use phi_scene::{GlobalTransform3D, SkinnedMesh3D};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

#[derive(Default)]
struct Fabric {
    panels: HashMap<Entity, Panel>,
    offsets: HashMap<Entity, Vec3>,
}

struct PanelStep<'a> {
    panel: &'a mut Panel,
    points: &'a [Vec3],
    contacts: &'a [Contact],
}

fn step_panels(steps: &mut [PanelStep<'_>], dt: f32) {
    let solve = |batch: &mut [PanelStep<'_>]| {
        for step in batch {
            step.panel.step(step.points, dt, step.contacts);
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    if steps.len() >= 2 {
        let solved = std::thread::scope(|scope| {
            let (left, right) = steps.split_at_mut(steps.len() / 2);
            if std::thread::Builder::new()
                .spawn_scoped(scope, move || solve(left))
                .is_err()
            {
                return false;
            }
            solve(right);
            true
        });
        if solved {
            return;
        }
    }
    solve(steps);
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
    let mut live = HashMap::new();
    let mut grids = Vec::new();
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
        if sheets.is_empty() {
            continue;
        }
        let contacts = Rc::new(contacts);
        for grid in sheets.into_values() {
            if grid.len() <= PIN || grid.len() % 3 != 0 || !grid.keys().copied().eq(0..grid.len()) {
                continue;
            }
            let key = grid[&0].0;
            if let std::collections::hash_map::Entry::Vacant(entry) = live.entry(key) {
                let points: Vec<_> = grid.values().map(|p| p.1).collect();
                entry.insert((points, Rc::clone(&contacts)));
                grids.push(grid);
            }
        }
    }
    state.panels.retain(|key, _| live.contains_key(key));
    let mut steps: Vec<_> = state
        .panels
        .iter_mut()
        .map(|(key, panel)| {
            let (points, contacts) = &live[key];
            PanelStep {
                panel,
                points,
                contacts,
            }
        })
        .collect();
    step_panels(&mut steps, dt);
    for grid in grids {
        let key = grid[&0].0;
        let panel = state.panels.entry(key).or_insert_with(|| {
            let (points, contacts) = &live[&key];
            Panel::new(points, contacts)
        });
        for ((joint, p), q) in grid.values().zip(&panel.pos) {
            state.offsets.insert(*joint, *q - *p);
        }
    }
    world.insert_resource(state);
}
