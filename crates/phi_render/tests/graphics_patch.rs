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
