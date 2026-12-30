use phi_core::{Entity, World};
use phi_scene::{ClothBody, PhysicsRig, RigCloth};

use crate::cloth_rest::ClothRest;
use crate::piece_scale::{anchor_scale, has_inverse, scale_changed};
use crate::start_new_cloth::entry;

/// What the live state of a piece asks of its entry (HLDD 8.2).
enum Change {
    /// The piece is off, or its scale has no inverse, so the clip owns its bones again.
    Stop,
    /// A new entry from the rest shape at the place of now, in `start_new_cloth`.
    Restart,
    /// A new build with the new values, which keeps the particles.
    Tune,
}

/// Stops, restarts and tunes the entries of the pieces that `SetCloth` or a scale changed. It runs
/// before `start_new_cloth`, which then starts each piece with no entry that can run.
pub(crate) fn change_cloth(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<ClothBody>()
        .into_iter()
        .map(|(model, _)| model)
        .collect();
    for model in models {
        for (index, change) in changes(world, model) {
            apply(world, model, index, change);
        }
    }
}

fn changes(world: &World, model: Entity) -> Vec<(usize, Change)> {
    let (Some(cloth), Some(rest)) = (
        world.get_component::<RigCloth>(model),
        world.get_component::<ClothRest>(model),
    ) else {
        return Vec::new();
    };
    let mut changes = Vec::new();
    for (index, ((piece, shape), built)) in cloth
        .pieces
        .iter()
        .zip(&rest.shapes)
        .zip(&rest.builds)
        .enumerate()
    {
        let Some(built) = built else {
            continue;
        };
        let change = if !piece.enabled || !has_inverse(world, piece, shape) {
            Change::Stop
        } else if piece.restart != built.restart
            || anchor_scale(world, shape).is_some_and(|now| scale_changed(built.scale, now))
        {
            Change::Restart
        } else if piece.tune != built.tune {
            Change::Tune
        } else {
            continue;
        };
        changes.push((index, change));
    }
    changes
}

fn apply(world: &mut World, model: Entity, index: usize, change: Change) {
    let tuned = match change {
        Change::Tune => {
            let (Some(cloth), Some(rest)) = (
                world.get_component::<RigCloth>(model),
                world.get_component::<ClothRest>(model),
            ) else {
                return;
            };
            let rig = world
                .get_component::<PhysicsRig>(model)
                .map(|rig| &rig.file);
            let piece = &cloth.pieces[index];
            // A piece with a despawned bone keeps its build.
            let Some(tuned) = entry(world, rig, piece, &rest.shapes[index]) else {
                return;
            };
            Some((tuned, piece.tune))
        }
        Change::Stop | Change::Restart => None,
    };
    let Some(mut rest) = world.remove_component::<ClothRest>(model) else {
        return;
    };
    let at = rest.entry_index(index);
    if let Some((mut tuned, tune)) = tuned {
        tuned.keeps_particles = true;
        tuned.build = rest.next_build();
        if let Some(built) = &mut rest.builds[index] {
            built.build = tuned.build;
            built.tune = tune;
        }
        if let Some(body) = world.get_component_mut::<ClothBody>(model) {
            body.pieces[at] = tuned;
        }
    } else {
        rest.builds[index] = None;
        if let Some(body) = world.get_component_mut::<ClothBody>(model) {
            body.pieces.remove(at);
        }
    }
    world.insert_component(model, rest);
    if matches!(change, Change::Stop) {
        let piece = world
            .get_component::<RigCloth>(model)
            .map(|cloth| cloth.pieces[index].clone());
        if let Some(piece) = piece {
            piece.give_free_bones_to_clip(world);
        }
    }
}
