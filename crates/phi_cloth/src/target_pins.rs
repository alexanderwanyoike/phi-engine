use phi_core::{Entity, Vec3, World};
use phi_scene::{world_transform_3d, ClothBody, ClothPin, RigCloth, RigClothPiece};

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
        let pins: Vec<Option<Vec<ClothPin>>> = cloth
            .pieces
            .iter()
            .map(|piece| target_pins(world, piece))
            .collect();
        let body = world
            .get_component_mut::<ClothBody>(model)
            .expect("the query found the entries");
        // A piece with a despawned bone keeps the pins of its last step.
        for (entry, pins) in body.pieces.iter_mut().zip(pins) {
            if let Some(pins) = pins {
                entry.pins = pins;
            }
        }
    }
}
