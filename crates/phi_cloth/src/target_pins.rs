use phi_core::{Entity, Vec3, World};
use phi_scene::{pose_below_3d, world_transform_3d, ClothBody, ClothPin, RigCloth, RigClothPiece};

use crate::body_above::BodyAbove;
use crate::followed_body::followed_body;

/// The pin of each particle of the pinned rows. The animation writes the pose of the pinned bones
/// before this system. `None` if a script despawned a bone.
pub(crate) fn target_pins(world: &World, piece: &RigClothPiece) -> Option<Vec<ClothPin>> {
    piece.bones[..piece.pinned_bones()]
        .iter()
        .map(|&bone| pin(world, bone))
        .collect()
}

/// A target one step behind a body that the step moves is 10 cm off at 6 m/s, so a bone below a
/// dynamic body holds on to it (section 7.1).
fn pin(world: &World, bone: Entity) -> Option<ClothPin> {
    let Some(BodyAbove::Dynamic(body)) = BodyAbove::of(world, bone) else {
        return world_place(world, bone).map(ClothPin::Target);
    };
    let below = if bone == body {
        Vec3::ZERO
    } else {
        pose_below_3d(world, bone, body)?.0
    };
    // A Rapier pose has no scale, so `place` has the world scale of the body in it.
    let (scale, _, _) = world_transform_3d(world, body)?
        .0
        .to_scale_rotation_translation();
    Some(ClothPin::Attached {
        body,
        place: below * scale,
    })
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
