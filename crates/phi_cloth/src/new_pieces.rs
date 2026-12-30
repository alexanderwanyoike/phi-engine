use phi_core::{Entity, World};
use phi_scene::{world_transform_3d, ClothBody, ClothBodyPiece, RigCloth};

use crate::cloth_rest::ClothRest;
use crate::target_pins::target_pins;

/// Gives each newly placed model with cloth its rest shapes and one entry for each piece. The
/// entry has only the rest positions, placed with the world transform of the anchor now, because
/// Rapier takes its rest lengths from them. The physics then puts the pinned particles at their
/// pins.
pub(crate) fn start_new_cloth(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<RigCloth>()
        .into_iter()
        .map(|(model, _)| model)
        .filter(|&model| world.get_component::<ClothRest>(model).is_none())
        .collect();
    for model in models {
        let rest = ClothRest::of(world, model).expect("the query found the cloth");
        let cloth = world
            .get_component::<RigCloth>(model)
            .expect("the query found the cloth");
        let pieces = cloth
            .pieces
            .iter()
            .zip(&rest.0)
            .map(|(piece, shape)| {
                let anchor = world_transform_3d(world, shape.anchor)
                    .expect("a bone of a placed model has a pose");
                let file = &piece.file;
                ClothBodyPiece {
                    name: file.name.clone(),
                    build: 1,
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
                    anchor: shape.anchor,
                    pins: target_pins(world, piece),
                    positions: Vec::new(),
                    anchor_at_step_end: None,
                }
            })
            .collect();
        world.insert_component(model, ClothBody { pieces });
        world.insert_component(model, rest);
    }
}
