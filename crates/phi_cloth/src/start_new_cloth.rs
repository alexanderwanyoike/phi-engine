use phi_core::{Entity, World};
use phi_scene::{world_transform_3d, ClothBody, ClothBodyPiece, PhysicsRig, RigCloth};

use crate::cloth_rest::ClothRest;
use crate::followed_body::followed_body;
use crate::target_pins::target_pins;

/// Gives each model with cloth and no entries, after its placement or a new rig, its rest shapes
/// and one entry for each piece. The entry has only the rest positions, placed with the world
/// transform of the anchor now, because Rapier takes its rest lengths from them. The physics then
/// puts the pinned particles at their pins.
pub(crate) fn start_new_cloth(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<RigCloth>()
        .into_iter()
        .map(|(model, _)| model)
        .filter(|&model| world.get_component::<ClothBody>(model).is_none())
        .collect();
    for model in models {
        let build = world
            .get_component::<ClothRest>(model)
            .map_or(1, |rest| rest.build + 1);
        // A model with a despawned bone gets no cloth.
        let Some(rest) = ClothRest::of(world, model, build) else {
            continue;
        };
        let Some(pieces) = entries(world, model, &rest) else {
            continue;
        };
        world.insert_component(model, ClothBody { pieces });
        world.insert_component(model, rest);
    }
}

fn entries(world: &World, model: Entity, rest: &ClothRest) -> Option<Vec<ClothBodyPiece>> {
    let cloth = world.get_component::<RigCloth>(model)?;
    let rig = world
        .get_component::<PhysicsRig>(model)
        .map(|rig| &rig.file);
    cloth
        .pieces
        .iter()
        .zip(&rest.shapes)
        .map(|(piece, shape)| {
            let anchor = world_transform_3d(world, shape.anchor)?;
            let file = &piece.file;
            Some(ClothBodyPiece {
                name: file.name.clone(),
                build: rest.build,
                keeps_particles: false,
                rest_positions: shape
                    .positions
                    .iter()
                    .map(|&place| anchor.0.transform_point3(place))
                    .collect(),
                columns: file.columns,
                stretch_stiffness: file.stretch_stiffness,
                bend_stiffness: file.bend_stiffness,
                damping: file.damping,
                mass: file.mass,
                layers: file
                    .layers
                    .clone()
                    .or_else(|| rig.map(|rig| rig.layers.clone()))
                    .unwrap_or_default(),
                mask: file
                    .mask
                    .clone()
                    .or_else(|| rig.map(|rig| rig.mask.clone())),
                anchor: shape.anchor,
                followed: followed_body(world, shape.anchor),
                pins: target_pins(world, piece)?,
                positions: Vec::new(),
                anchor_at_step_end: None,
            })
        })
        .collect()
}
