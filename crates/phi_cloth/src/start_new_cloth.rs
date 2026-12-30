use phi_core::{Entity, World};
use phi_scene::{
    world_transform_3d, ClothBody, ClothBodyPiece, PhysicsRig, PhysicsRigFile, RigCloth,
    RigClothPiece,
};

use crate::cloth_rest::ClothRest;
use crate::followed_body::followed_body;
use crate::piece_build::PieceBuild;
use crate::rest_shape::RestShape;
use crate::target_pins::target_pins;

/// Gives each model with cloth its rest shapes after its placement or a new rig, and an entry to
/// each piece with no entry. The entry has only the rest positions, placed with the world
/// transform of the anchor now, because Rapier takes its rest lengths from them. The physics then
/// puts the pinned particles at their pins.
pub(crate) fn start_new_cloth(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<RigCloth>()
        .into_iter()
        .map(|(model, _)| model)
        .collect();
    for model in models {
        if world.get_component::<ClothBody>(model).is_none() {
            let last_build = world
                .get_component::<ClothRest>(model)
                .map_or(0, |rest| rest.last_build);
            // A model with a despawned bone gets no cloth.
            let Some(rest) = ClothRest::of(world, model, last_build) else {
                continue;
            };
            world.insert_component(model, rest);
            world.insert_component(model, ClothBody { pieces: Vec::new() });
        }
        start_pieces(world, model);
    }
}

fn start_pieces(world: &mut World, model: Entity) {
    let new: Vec<(usize, ClothBodyPiece)> = {
        let (Some(cloth), Some(rest)) = (
            world.get_component::<RigCloth>(model),
            world.get_component::<ClothRest>(model),
        ) else {
            return;
        };
        let rig = world
            .get_component::<PhysicsRig>(model)
            .map(|rig| &rig.file);
        cloth
            .pieces
            .iter()
            .zip(&rest.shapes)
            .enumerate()
            .filter(|&(index, _)| rest.builds[index].is_none())
            .filter_map(|(index, (piece, shape))| Some((index, entry(world, rig, piece, shape)?)))
            .collect()
    };
    for (index, mut entry) in new {
        let rest = world
            .get_component_mut::<ClothRest>(model)
            .expect("the model has its rest shapes");
        entry.build = rest.next_build();
        rest.builds[index] = Some(PieceBuild { build: entry.build });
        let at = rest.entry_index(index);
        world
            .get_component_mut::<ClothBody>(model)
            .expect("the model has its entries")
            .pieces
            .insert(at, entry);
    }
}

/// The entry of a piece with no build number. `None` if a script despawned a bone.
fn entry(
    world: &World,
    rig: Option<&PhysicsRigFile>,
    piece: &RigClothPiece,
    shape: &RestShape,
) -> Option<ClothBodyPiece> {
    let anchor = world_transform_3d(world, shape.anchor)?;
    let file = &piece.file;
    Some(ClothBodyPiece {
        name: file.name.clone(),
        build: 0,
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
}
