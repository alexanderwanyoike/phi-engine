//! The bones pass on a piece whose bones are a chain below the anchor, with hand-made particles.

use glam::Affine3A;
use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    set_parent, world_transform_3d, ClothBody, ClothPieceFile, KeepTransform, RigCloth,
    RigClothPiece,
};
use serde_json::json;

use crate::follow_cloth::follow_cloth;
use crate::start_new_cloth::start_new_cloth;

const ROWS: usize = 5;
const COLUMNS: usize = 2;

fn spawn(world: &mut World, parent: Option<Entity>, transform: Transform3D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    set_parent(world, entity, parent, KeepTransform::Local).unwrap();
    entity
}

/// A model whose two columns are chains: each row is a child of the row above, with its own turn
/// and a scale. Row 0 is pinned.
fn chain() -> (World, Entity, Vec<Entity>) {
    let mut world = World::new();
    let model = spawn(&mut world, None, Transform3D::default());
    let anchor = spawn(
        &mut world,
        Some(model),
        Transform3D::from_xyz(0.0, 1.0, 0.0),
    );
    let mut bones = Vec::new();
    let mut parents = [anchor; COLUMNS];
    for index in 0..ROWS * COLUMNS {
        let column = index % COLUMNS;
        let transform = Transform3D {
            position: Vec3::new(0.05 * column as f32, -0.1, 0.02),
            rotation: Quat::from_rotation_x(0.3) * Quat::from_rotation_y(0.4 * index as f32),
            scale: Vec3::new(1.0, 1.5, 0.8),
        };
        let bone = spawn(&mut world, Some(parents[column]), transform);
        parents[column] = bone;
        bones.push(bone);
    }
    let names: Vec<String> = (0..bones.len())
        .map(|index| format!("Chain_{index}"))
        .collect();
    let file = json!({ "name": "chain", "bones": names, "columns": COLUMNS, "pinned_rows": 1 });
    let file: ClothPieceFile = serde_json::from_value(file).unwrap();
    let piece = RigClothPiece {
        file,
        bones: bones.clone(),
    };
    world.insert_component(
        model,
        RigCloth {
            pieces: vec![piece],
        },
    );
    start_new_cloth(&mut world);
    (world, anchor, bones)
}

/// Gives the entry the particles that the physics gives after a step: `turn` times the rest
/// positions, and the anchor at `turn` times its rest place.
fn step_end(world: &mut World, model_anchor: Entity, turn: Affine3A) {
    let anchor = world_transform_3d(world, model_anchor).unwrap();
    let model = world.query::<ClothBody>()[0].0;
    let entry = &mut world.get_component_mut::<ClothBody>(model).unwrap().pieces[0];
    entry.positions = entry
        .rest_positions
        .iter()
        .map(|&place| turn.transform_point3(place))
        .collect();
    entry.anchor_at_step_end = Some(phi_scene::GlobalTransform3D(turn * anchor.0));
}

fn locals(world: &World, bones: &[Entity]) -> Vec<Transform3D> {
    bones
        .iter()
        .map(|&bone| *world.get_component::<Transform3D>(bone).unwrap())
        .collect()
}

#[test]
fn a_chain_that_turns_as_one_stiff_piece_keeps_the_rest_pose_of_each_child() {
    let (mut world, anchor, bones) = chain();
    let rest = locals(&world, &bones);
    let turn = Affine3A::from_rotation_translation(
        Quat::from_rotation_z(0.7) * Quat::from_rotation_x(-0.4),
        Vec3::new(0.3, -0.2, 0.5),
    );
    step_end(&mut world, anchor, turn);
    for &bone in &bones[COLUMNS..] {
        let local = world.get_component_mut::<Transform3D>(bone).unwrap();
        local.position = Vec3::new(1.0, 2.0, 3.0);
        local.rotation = Quat::from_rotation_y(2.0);
    }
    follow_cloth(&mut world);

    for (index, (now, rest)) in locals(&world, &bones).iter().zip(&rest).enumerate() {
        assert!(
            now.position.distance(rest.position) < 1.0e-5,
            "{index}: {now:?} {rest:?}"
        );
        assert!(
            now.rotation.angle_between(rest.rotation) < 1.0e-3,
            "{index}: {now:?} {rest:?}"
        );
    }
}

#[test]
fn a_frame_with_a_direction_of_length_zero_keeps_the_last_rotation() {
    let (mut world, anchor, bones) = chain();
    let turn = Affine3A::from_rotation_z(0.5);
    step_end(&mut world, anchor, turn);
    follow_cloth(&mut world);
    let last = locals(&world, &bones);
    let model = world.query::<ClothBody>()[0].0;
    let entry = &mut world.get_component_mut::<ClothBody>(model).unwrap().pieces[0];
    let point = entry.positions[COLUMNS];
    entry.positions.fill(point);
    follow_cloth(&mut world);

    for (now, last) in locals(&world, &bones)[COLUMNS..]
        .iter()
        .zip(&last[COLUMNS..])
    {
        assert_eq!(now.rotation, last.rotation);
        assert!(now.position.is_finite());
    }
    // The anchor of the world did not turn, and the anchor at the end of the step did.
    let place = world_transform_3d(&world, bones[ROWS * COLUMNS - 1]).unwrap();
    let place = turn.transform_point3(Vec3::from(place.0.translation));
    assert!(place.distance(point) < 1.0e-5, "{place} {point}");
}

#[test]
fn a_piece_before_its_first_step_and_an_old_build_move_no_bone() {
    let (mut world, anchor, bones) = chain();
    let rest = locals(&world, &bones);
    follow_cloth(&mut world);
    assert_eq!(locals(&world, &bones), rest, "before the first step");

    step_end(&mut world, anchor, Affine3A::from_rotation_z(0.5));
    let model = world.query::<ClothBody>()[0].0;
    world.get_component_mut::<ClothBody>(model).unwrap().pieces[0].build += 1;
    follow_cloth(&mut world);
    assert_eq!(locals(&world, &bones), rest, "an old build");
}

fn history(world: &World, bone: Entity) -> phi_scene::InterpolatedPose3D {
    *world
        .get_component::<phi_scene::InterpolatedPose3D>(bone)
        .unwrap()
}

#[test]
fn a_skipped_bone_stops_its_blend_at_its_last_pose() {
    let (mut world, anchor, bones) = chain();
    step_end(&mut world, anchor, Affine3A::from_rotation_z(0.5));
    follow_cloth(&mut world);
    let model = world.query::<ClothBody>()[0].0;
    world.get_component_mut::<ClothBody>(model).unwrap().pieces[0].positions[ROWS * COLUMNS - 1] +=
        Vec3::X * 0.01;
    follow_cloth(&mut world);
    let tip = bones[ROWS * COLUMNS - 1];
    assert_ne!(
        history(&world, tip).previous_position,
        history(&world, tip).current_position
    );

    let model = world.query::<ClothBody>()[0].0;
    world.get_component_mut::<ClothBody>(model).unwrap().pieces[0].positions[ROWS * COLUMNS - 1] =
        Vec3::NAN;
    follow_cloth(&mut world);
    let last = *world.get_component::<Transform3D>(tip).unwrap();
    assert_eq!(
        history(&world, tip),
        phi_scene::InterpolatedPose3D::new(last)
    );
}

#[test]
fn a_free_bone_with_a_new_parent_is_skipped() {
    let (mut world, anchor, bones) = chain();
    let tip = bones[ROWS * COLUMNS - 1];
    set_parent(&mut world, tip, Some(anchor), KeepTransform::Local).unwrap();
    let before = *world.get_component::<Transform3D>(tip).unwrap();
    step_end(&mut world, anchor, Affine3A::from_rotation_z(0.5));
    follow_cloth(&mut world);
    assert_eq!(*world.get_component::<Transform3D>(tip).unwrap(), before);
}
