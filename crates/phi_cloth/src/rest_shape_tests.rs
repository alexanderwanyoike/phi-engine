//! The rest shape of a piece whose bones are a chain below the anchor.

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{set_parent, world_transform_3d, ClothPieceFile, KeepTransform, RigClothPiece};

use serde_json::json;

use crate::rest_shape::RestShape;

fn spawn(world: &mut World, parent: Option<Entity>, transform: Transform3D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    set_parent(world, entity, parent, KeepTransform::Local).unwrap();
    entity
}

#[test]
fn each_bone_of_a_chain_has_its_place_in_the_space_of_the_anchor() {
    let mut world = World::new();
    let root = spawn(&mut world, None, Transform3D::default());
    let anchor = spawn(&mut world, Some(root), Transform3D::default());
    // Each row is a child of the row above, with its own turn and a scale, so the order of the
    // transforms in the chain matters.
    let row = Transform3D {
        position: Vec3::new(0.0, -0.1, 0.02),
        rotation: Quat::from_rotation_x(0.3) * Quat::from_rotation_z(0.2),
        scale: Vec3::new(1.0, 1.5, 0.8),
    };
    let mut bones = Vec::new();
    let mut parents = [anchor, anchor];
    for index in 0..6 {
        let column = index % 2;
        let mut transform = row;
        transform.position.x += 0.05 * column as f32;
        transform.rotation *= Quat::from_rotation_y(0.4 * index as f32);
        let bone = spawn(&mut world, Some(parents[column]), transform);
        parents[column] = bone;
        bones.push(bone);
    }
    let names: Vec<String> = (0..bones.len())
        .map(|index| format!("Chain_{index}"))
        .collect();
    let file = json!({ "name": "chain", "bones": names, "columns": 2 });
    let file: ClothPieceFile = serde_json::from_value(file).unwrap();
    let piece = RigClothPiece {
        file,
        bones: bones.clone(),
    };

    let shape = RestShape::of(&world, &piece).unwrap();
    assert_eq!(shape.anchor, anchor);
    for (place, bone) in shape.positions.iter().zip(&bones) {
        let world_place = Vec3::from(world_transform_3d(&world, *bone).unwrap().0.translation);
        assert!(
            place.distance(world_place) < 1.0e-5,
            "{place} {world_place}"
        );
    }
}
