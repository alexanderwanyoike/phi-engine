use phi_core::Vec3;
use phi_render::{map_tone, TONY_LUT_BYTES, TONY_LUT_SIZE};
use phi_scene::Tonemap;

#[test]
fn the_tony_lookup_contains_the_complete_cube_and_samples_its_colors() {
    assert_eq!(TONY_LUT_BYTES.len(), TONY_LUT_SIZE.pow(3) as usize * 4);
    for (input, expected) in [
        ([0.0; 3], [0.000_136_852_3; 3]),
        ([1.0; 3], [0.554_443_36, 0.553_955_1, 0.554_687_5]),
        ([4.0, 0.5, 0.1], [0.968_619_8, 0.360_594_2, 0.182_623_1]),
    ] {
        let actual = map_tone(Vec3::from_array(input), Tonemap::TonyMcMapface);
        assert!(
            (actual - Vec3::from_array(expected)).abs().max_element() < 1e-5,
            "input {input:?}: got {actual}"
        );
    }
}
