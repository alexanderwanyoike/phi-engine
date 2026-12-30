//! The state of a whole rig and its parts, as the scripts and the agents read them.

mod ragdoll_fixture;

use phi_scene::{ragdoll_state, rig_part_bones, RagdollState};
use ragdoll_fixture::{command, full_rig, load, named, start, world, PARTS};
use serde_json::json;

#[test]
fn a_rig_is_off_limp_powered_and_blending_in_the_order_of_its_commands() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    assert_eq!(ragdoll_state(&world, model), RagdollState::Off);
    start(&mut world, model).unwrap();
    assert_eq!(ragdoll_state(&world, model), RagdollState::Limp);
    let powered = json!({ "type": "start_ragdoll", "strength": 0.5 });
    command(&mut world, model, powered).unwrap();
    assert_eq!(ragdoll_state(&world, model), RagdollState::Powered);
    let stop = json!({ "type": "stop_ragdoll", "blend": 0.2 });
    command(&mut world, model, stop).unwrap();
    assert_eq!(ragdoll_state(&world, model), RagdollState::Blending);
}

#[test]
fn the_parts_of_a_rig_have_their_bones_in_tree_order() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    let parts: Vec<_> = PARTS.map(|bone| (named(&world, bone), bone)).into();
    assert_eq!(rig_part_bones(&world, model), parts);
}
