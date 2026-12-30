use phi_core::{Entity, Transform3D, World};
use phi_scene::{
    world_transform_3d, ClipPose, ClothBody, ClothBodyPiece, PhysicsRig, PhysicsRigFile, RigCloth,
    RigClothPiece,
};

use crate::cloth_rest::ClothRest;
use crate::followed_body::followed_body;
use crate::piece_build::PieceBuild;
use crate::piece_scale::{anchor_scale, has_inverse};
use crate::rest_shape::RestShape;
use crate::target_pins::target_pins;

/// Gives each model with cloth its rest shapes after its placement or a new rig, and an entry to
/// each piece with no entry that is enabled and has a scale with an inverse. The entry has only
/// the rest positions, placed with the world transform of the anchor now, because Rapier takes
/// its rest lengths from them. The physics then puts the pinned particles at their pins.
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
    give_back_bones_of_stopped_pieces(world, model);
    let new: Vec<(usize, ClothBodyPiece, PieceBuild, Vec<Entity>)> = {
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
            .filter(|&(index, (piece, shape))| {
                rest.builds[index].is_none() && piece.enabled && has_inverse(world, piece, shape)
            })
            .filter_map(|(index, (piece, shape))| {
                let built = PieceBuild {
                    build: 0,
                    tune: piece.tune,
                    restart: piece.restart,
                    scale: anchor_scale(world, shape)?,
                };
                let free = piece.bones[piece.pinned_bones()..].to_vec();
                Some((index, entry(world, rig, piece, shape)?, built, free))
            })
            .collect()
    };
    for (index, mut entry, mut built, free) in new {
        // A piece that was off gives its bones to the cloth again from their pose of now.
        for bone in free {
            if world.get_component::<ClipPose>(bone).is_none() {
                if let Some(&pose) = world.get_component::<Transform3D>(bone) {
                    world.insert_component(bone, ClipPose(pose));
                }
            }
        }
        let rest = world
            .get_component_mut::<ClothRest>(model)
            .expect("the model has its rest shapes");
        entry.build = rest.next_build();
        built.build = entry.build;
        rest.builds[index] = Some(built);
        let at = rest.entry_index(index);
        world
            .get_component_mut::<ClothBody>(model)
            .expect("the model has its entries")
            .pieces
            .insert(at, entry);
    }
}

/// The placement gives each free bone a `ClipPose`, so a piece that is off or has no inverse
/// before its first start gives its bones to the clip.
fn give_back_bones_of_stopped_pieces(world: &mut World, model: Entity) {
    let stopped: Vec<RigClothPiece> = {
        let (Some(cloth), Some(rest)) = (
            world.get_component::<RigCloth>(model),
            world.get_component::<ClothRest>(model),
        ) else {
            return;
        };
        cloth
            .pieces
            .iter()
            .zip(&rest.shapes)
            .enumerate()
            .filter(|&(index, (piece, shape))| {
                rest.builds[index].is_none()
                    && piece.bones[piece.pinned_bones()..]
                        .iter()
                        .any(|&bone| world.get_component::<ClipPose>(bone).is_some())
                    && !(piece.enabled && has_inverse(world, piece, shape))
            })
            .map(|(_, (piece, _))| piece.clone())
            .collect()
    };
    for piece in stopped {
        piece.give_free_bones_to_clip(world);
    }
}

/// The entry of a piece with no build number, with the values of `SetCloth`. `None` if a script
/// despawned a bone.
pub(crate) fn entry(
    world: &World,
    rig: Option<&PhysicsRigFile>,
    piece: &RigClothPiece,
    shape: &RestShape,
) -> Option<ClothBodyPiece> {
    let anchor = world_transform_3d(world, shape.anchor)?;
    let file = &piece.values();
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
