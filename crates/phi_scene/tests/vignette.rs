use phi_core::World;
use phi_scene::{
    apply_scene_command, PostProcessPatch, PostProcessSettings, SceneCommand, SceneDocument,
};

#[test]
fn an_invalid_vignette_rejects_the_entire_patch() {
    let mut world = World::new();
    let before = PostProcessSettings::default();
    world.insert_resource(before);

    for vignette in [-0.1, f32::INFINITY, f32::NAN] {
        let patch = PostProcessPatch {
            vignette: Some(vignette),
            exposure: Some(0.5),
            ..Default::default()
        };
        let result = apply_scene_command(&mut world, SceneCommand::SetPostProcess(patch));

        assert!(result.is_err(), "accepted vignette {vignette}");
        assert_eq!(world.get_resource::<PostProcessSettings>(), Some(&before));
    }
}

#[test]
fn scene_loading_refuses_a_negative_or_non_finite_vignette() {
    for vignette in ["-0.1", "-1e-50", "1e39"] {
        let scene = format!(r#"{{"version":7,"post_process":{{"vignette":{vignette}}}}}"#);
        let error = serde_json::from_str::<SceneDocument>(&scene)
            .expect_err("vignette must be finite and non-negative");

        assert!(
            error.to_string().contains("post_process.vignette"),
            "{error}"
        );
    }
}

#[test]
fn a_patch_refuses_a_negative_vignette_that_rounds_to_zero() {
    let patch = serde_json::from_str::<PostProcessPatch>(r#"{"vignette":-1e-50}"#);

    assert!(patch.is_err(), "accepted a negative vignette patch");
}
