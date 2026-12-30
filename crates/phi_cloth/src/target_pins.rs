use phi_core::{Entity, Vec3, World};
use phi_scene::{world_transform_3d, ClothBody, ClothPin, RigCloth, RigClothPiece};

use crate::followed_body::followed_body;

/// The pin of each particle of the pinned rows, from the clip pose of this step. The animation
/// writes the pose of the pinned bones before this system. `None` if a script despawned a bone.
pub(crate) fn target_pins(world: &World, piece: &RigClothPiece) -> Option<Vec<ClothPin>> {
    piece.bones[..piece.pinned_bones()]
        .iter()
        .map(|&bone| world_place(world, bone).map(ClothPin::Target))
        .collect()
}

fn world_place(world: &World, entity: Entity) -> Option<Vec3> {
    let transform = world_transform_3d(world, entity)?;
    Some(Vec3::from(transform.0.translation))
}

/// Gives each entry of each model its pins of this step.
pub(crate) fn pin_cloth(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<ClothBody>()
        .into_iter()
        .map(|(model, _)| model)
        .collect();
    for model in models {
        let Some(cloth) = world.get_component::<RigCloth>(model) else {
            continue;
        };
        let entries = &world
            .get_component::<ClothBody>(model)
            .expect("the query found the entries")
            .pieces;
        // The entries are only those of the pieces that run, so they find their piece by name.
        let pins: Vec<Option<Vec<ClothPin>>> = entries
            .iter()
            .map(|entry| {
                let piece = cloth
                    .pieces
                    .iter()
                    .find(|piece| piece.file.name == entry.name)?;
                target_pins(world, piece)
            })
            .collect();
        // A script can move the model below another body, so the walk runs in each step.
        let followed: Vec<Option<Entity>> = entries
            .iter()
            .map(|entry| followed_body(world, entry.anchor))
            .collect();
        let body = world
            .get_component_mut::<ClothBody>(model)
            .expect("the query found the entries");
        for ((entry, pins), followed) in body.pieces.iter_mut().zip(pins).zip(followed) {
            entry.followed = followed;
            // A piece with a despawned bone keeps the pins of its last step.
            if let Some(pins) = pins {
                entry.pins = pins;
            }
        }
    }
}
