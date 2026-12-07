use phi_core::Vec3;
use phi_render::pbr_neutral_tonemap;

#[test]
fn pbr_neutral_matches_the_khronos_reference() {
    // Values from KhronosGroup/ToneMapping PBR_Neutral/pbrNeutral.glsl.
    for (input, expected) in [
        ([0.0; 3], [0.0; 3]),
        ([0.04; 3], [0.01; 3]),
        ([0.18; 3], [0.14; 3]),
        ([1.0; 3], [0.869_090_9; 3]),
        ([4.0, 0.5, 0.1], [0.983_255_8, 0.382_473_1, 0.313_812_2]),
        ([0.2, 0.5, 1.5], [0.163_490_4, 0.342_390_3, 0.938_723_4]),
    ] {
        let actual = pbr_neutral_tonemap(Vec3::from_array(input));
        let expected = Vec3::from_array(expected);
        assert!(
            (actual - expected).abs().max_element() < 1e-5,
            "input {input:?}: got {actual}, expected {expected}"
        );
    }
}
