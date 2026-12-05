use phi_render::GraphicsPatch;
use serde_json::json;

#[test]
fn a_serialized_graphics_patch_has_only_its_values() {
    let patch = GraphicsPatch {
        fxaa: Some(true),
        ..GraphicsPatch::default()
    };

    assert_eq!(serde_json::to_value(patch).unwrap(), json!({"fxaa": true}));
}

#[test]
fn shadow_settings_reject_values_outside_the_supported_range() {
    for patch in [
        json!({"shadow_atlas_size": 3}),
        json!({"shadow_atlas_size": 128}),
        json!({"shadow_atlas_size": 8192}),
        json!({"max_shadowed_point_lights": 9}),
        json!({"max_shadowed_spot_lights": 9}),
    ] {
        assert!(
            serde_json::from_value::<GraphicsPatch>(patch.clone()).is_err(),
            "{patch}"
        );
        assert!(
            serde_json::from_value::<phi_render::GraphicsSettings>(patch.clone()).is_err(),
            "{patch}"
        );
    }
}

#[test]
fn a_patch_changes_each_of_the_seven_graphics_settings() {
    let expected = json!({
        "msaa": 1, "fxaa": true, "shadow_quality": "low",
        "shadow_atlas_size": 2048, "max_shadowed_point_lights": 3,
        "max_shadowed_spot_lights": 2, "ambient_occlusion": "off"
    });
    let patch: GraphicsPatch = serde_json::from_value(expected.clone()).unwrap();
    let mut settings = phi_render::GraphicsSettings::default();
    patch.apply(&mut settings);
    assert_eq!(serde_json::to_value(settings).unwrap(), expected);
}
