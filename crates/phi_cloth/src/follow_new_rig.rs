use phi_core::{Entity, World};
use phi_scene::{ClothBody, RigCloth};

use crate::cloth_rest::ClothRest;
use crate::shape_source::ShapeSource;

/// Gives the rest shapes and the entries of each model the order of the pieces of a new rig. A
/// piece with the same name and grid keeps its rest shape, its build and its entry, and
/// `change_cloth` then restarts it if the new rig changed its values (HLDD 8.2). It runs before
/// the other systems of the plugin in `FixedUpdate` and in `FixedPostUpdate`, which find the rest
/// shape of a piece by its index, because a command can come between the two stages.
pub(crate) fn follow_new_rig(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<ClothRest>()
        .into_iter()
        .map(|(model, _)| model)
        .collect();
    for model in models {
        let (Some(cloth), Some(rest), Some(body)) = (
            world.get_component::<RigCloth>(model),
            world.get_component::<ClothRest>(model),
            world.get_component::<ClothBody>(model),
        ) else {
            continue;
        };
        let sources: Vec<ShapeSource> = cloth.pieces.iter().map(ShapeSource::of).collect();
        if rest.sources == sources {
            continue;
        }
        let Some(followed) = rest.follow(world, cloth) else {
            // A script despawned a bone of a new piece. `start_new_cloth` tries all pieces again.
            world.remove_component::<ClothBody>(model);
            continue;
        };
        let mut entries = body.pieces.clone();
        let pieces = followed
            .sources
            .iter()
            .zip(&followed.builds)
            .filter(|(_, build)| build.is_some())
            .filter_map(|(source, _)| {
                let at = entries.iter().position(|entry| entry.name == source.name)?;
                Some(entries.swap_remove(at))
            })
            .collect();
        world.insert_component(model, ClothBody { pieces });
        world.insert_component(model, followed);
    }
}
