use phi_core::Entity;
use phi_scene::{AnimationTarget, SetAnimationLayerArgs};

use super::rig::{Rig, RIG};
use crate::support::spawn;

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

#[test]
fn a_model_on_a_bone_is_not_in_the_mask_and_its_bone_names_do_not_match() {
    let mut rig = Rig::new();
    // A second rig on the arm stands in for a rifle with its own model and Animator.
    let rifle = spawn(&mut rig.app.world, RIG);
    let arm = rig.node("Arm");
    phi_scene::set_parent(
        &mut rig.app.world,
        rifle,
        Some(arm),
        phi_scene::KeepTransform::Local,
    )
    .unwrap();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    rig.play(rig.on_layer("Aim", "upperBody")).unwrap();
    let rifle_targets: Vec<Entity> = rig
        .app
        .world
        .query::<AnimationTarget>()
        .into_iter()
        .filter(|(_, target)| target.animator == rifle)
        .map(|(entity, _)| entity)
        .collect();
    assert!(!rifle_targets.is_empty());
    let before: Vec<_> = rifle_targets
        .iter()
        .map(|&entity| {
            *rig.app
                .world
                .get_component::<phi_core::Transform3D>(entity)
                .unwrap()
        })
        .collect();
    rig.write();
    let after: Vec<_> = rifle_targets
        .iter()
        .map(|&entity| {
            *rig.app
                .world
                .get_component::<phi_core::Transform3D>(entity)
                .unwrap()
        })
        .collect();
    assert_eq!(before, after);
}
