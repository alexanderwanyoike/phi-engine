use phi_core::{Entity, Name, Transform3D, Vec3};
use phi_scene::{
    set_parent, AnimationTarget, KeepTransform, PlayAnimationArgs, SetAnimationLayerArgs,
};

use super::rig::{Rig, RIG};
use crate::support::{assert_position, spawn};

fn message(rig: &mut Rig, args: SetAnimationLayerArgs) -> String {
    rig.set_layer(args).unwrap_err().to_string()
}

#[test]
fn an_unknown_bone_names_the_layer_the_bone_and_the_model() {
    let mut rig = Rig::new();
    let args = rig.layer("upperBody", &["Spine9"], None);
    assert_eq!(
        message(&mut rig, args),
        format!("The layer upperBody found no bone Spine9 in {RIG}.")
    );
}

#[test]
fn a_new_layer_needs_one_bone_or_more() {
    let mut rig = Rig::new();
    let expected = "The layer upperBody needs one bone or more, such as ['Spine01'].";
    let empty = rig.layer("upperBody", &[], None);
    assert_eq!(message(&mut rig, empty), expected);
    let missing = SetAnimationLayerArgs {
        bones: None,
        ..rig.layer("upperBody", &[], None)
    };
    assert_eq!(message(&mut rig, missing), expected);
}

#[test]
fn a_layer_needs_a_name() {
    let mut rig = Rig::new();
    let args = rig.layer("", &["Spine"], None);
    assert_eq!(
        message(&mut rig, args),
        "A layer needs a name, such as upperBody."
    );
}

#[test]
fn a_layer_weight_runs_from_zero_to_one() {
    let mut rig = Rig::new();
    for weight in [2.0, -0.1, f32::NAN] {
        let args = rig.layer("upperBody", &["Spine"], Some(weight));
        assert_eq!(
            message(&mut rig, args),
            format!(
                "The layer upperBody needs a weight from 0 to 1, such as 0.5. It got {weight}."
            )
        );
    }
    assert!(rig.state().layers.is_empty());
}

#[test]
fn a_play_on_an_unknown_layer_names_the_layers() {
    let mut rig = Rig::new();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    let error = rig.play(rig.on_layer("Aim", "uperBody")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "The Animator has no layer uperBody. It has upperBody."
    );
}

#[test]
fn an_unknown_layer_comes_before_an_unknown_clip() {
    let mut rig = Rig::new();
    let error = rig.play(rig.on_layer("Fire", "upperBody")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "The Animator has no layer upperBody. It has no layers."
    );
}

#[test]
fn a_clip_with_no_track_for_the_bones_of_the_layer_is_refused() {
    let mut rig = Rig::new();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    let error = rig.play(rig.on_layer("Kick", "upperBody")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Animator.play found no track of Kick that moves a bone of the layer upperBody."
    );
    assert!(rig.state().layers[0].clip.is_none());
}

/// A second rig on the arm stands in for a rifle with its own model and Animator. It has the
/// same node names and paths as the rig.
fn rig_with_rifle() -> (Rig, Entity) {
    let mut rig = Rig::new();
    let rifle = spawn(&mut rig.app.world, RIG);
    let arm = rig.node("Arm");
    set_parent(&mut rig.app.world, rifle, Some(arm), KeepTransform::Local).unwrap();
    (rig, rifle)
}

fn pose_of(rig: &Rig, root: Entity, name: &str) -> Transform3D {
    let node = rig
        .app
        .world
        .query::<Name>()
        .into_iter()
        .map(|(entity, _)| entity)
        .find(|&entity| {
            rig.app.world.get_component::<Name>(entity).unwrap().0 == name
                && rig
                    .app
                    .world
                    .get_component::<AnimationTarget>(entity)
                    .is_some_and(|target| target.animator == root)
        })
        .unwrap();
    *rig.app.world.get_component::<Transform3D>(node).unwrap()
}

#[test]
fn the_nodes_of_a_model_on_a_bone_do_not_put_their_paths_in_the_mask() {
    let (mut rig, _) = rig_with_rifle();
    let mut kick = Rig::new();
    for rig in [&mut rig, &mut kick] {
        rig.play(rig.args("Kick")).unwrap();
    }
    rig.set_layer(rig.layer("arm", &["Arm"], None)).unwrap();
    rig.play(rig.on_layer("Walk", "arm")).unwrap();
    rig.write();
    kick.write();

    assert_eq!(rig.pose("Tip"), kick.pose("Tip"));
    assert_eq!(rig.pose("Spine"), kick.pose("Spine"));
    assert_position(rig.pose("Arm").position, Vec3::new(2.0, 0.0, 0.0));
}

#[test]
fn a_bone_name_selects_a_node_of_the_model_of_the_animator() {
    let (mut rig, rifle) = rig_with_rifle();
    let id = rifle.to_u64();
    let state = rig
        .set_layer(SetAnimationLayerArgs {
            id,
            ..rig.layer("upperBody", &["Spine"], None)
        })
        .unwrap();
    assert_eq!(state.layers[0].bones, ["Spine"]);
    rig.play(PlayAnimationArgs {
        id,
        ..rig.on_layer("Walk", "upperBody")
    })
    .unwrap();
    rig.write();

    assert_eq!(
        pose_of(&rig, rifle, "Tip"),
        Transform3D::from_xyz(0.0, 1.0, 0.0)
    );
    assert_position(
        pose_of(&rig, rifle, "Spine").position,
        Vec3::new(0.0, 2.0, 0.0),
    );
}
