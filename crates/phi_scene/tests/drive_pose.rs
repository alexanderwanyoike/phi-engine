//! `drive_pose` gives the pose of a part in the space of its drive.

mod ragdoll_fixture;

use phi_core::Transform3D;
use phi_scene::{drive_pose, world_transform_3d, Joint};
use ragdoll_fixture::{full_rig, load, named, world};

#[test]
fn a_part_with_a_broken_joint_drives_in_the_world() {
    let mut world = world(true);
    load(&mut world, Some(full_rig()));
    let arm = named(&world, "LeftArm");
    world.get_component_mut::<Joint>(arm).unwrap().enabled = false;
    let local = *world.get_component::<Transform3D>(arm).unwrap();
    let (position, _) = drive_pose(&world, arm, &local).unwrap();
    let global = world_transform_3d(&world, arm).unwrap();
    assert!(
        position.distance(global.0.translation.into()) < 1e-5,
        "{position} is not in the world"
    );
}
