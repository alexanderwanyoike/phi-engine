use phi_render::{RenderLevel, ShadowAtlasSize};

use crate::shadow_atlas_layout::ShadowAtlasLayout;

#[test]
fn the_default_atlas_keeps_square_slots_for_the_sun_and_space_for_local_lights() {
    for (level, side, reserved) in [
        (RenderLevel::Full, 4096, 4),
        (RenderLevel::Standard, 2048, 2),
    ] {
        let layout = ShadowAtlasLayout::new(level, ShadowAtlasSize::default(), 8192);
        assert_eq!(layout.side(), side);
        let first = layout.sun_slot(0).unwrap();
        assert_eq!(first.origin, [0, 0]);
        assert_eq!(first.side, 1024);
        for index in 1..reserved {
            let slot = layout.sun_slot(index).unwrap();
            assert_eq!(slot.origin, [index * first.side, 0]);
            assert_eq!(slot.side, first.side);
        }
        assert!(layout.sun_slot(reserved).is_none());
        assert!(side - first.side >= side / 2);
    }
}

#[test]
fn an_explicit_size_applies_up_to_the_device_limit() {
    let requested = ShadowAtlasSize::try_from(4096).unwrap();
    let layout = ShadowAtlasLayout::new(RenderLevel::Standard, requested, 2048);

    assert_eq!(layout.side(), 2048);
    assert_eq!(layout.sun_slot(0).unwrap().side, 1024);
}
