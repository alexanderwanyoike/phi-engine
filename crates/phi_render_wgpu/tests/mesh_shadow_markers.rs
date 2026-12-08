use std::path::Path;

use image::RgbaImage;
use phi_render::{FrameDesc, RenderLevel, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;
#[path = "support/marker_scene.rs"]
mod marker_scene;
use marker_scene::frame;

const WIDTH: u32 = 480;
const HEIGHT: u32 = 288;

fn changed_area(before: &[u8], after: &[u8]) -> usize {
    before
        .as_chunks::<4>()
        .0
        .iter()
        .zip(after.as_chunks::<4>().0)
        .filter(|(before, after)| before[0].abs_diff(after[0]) > 18)
        .count()
}

#[test]
fn each_marker_only_removes_its_side_of_the_shadow() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |frame: FrameDesc| renderer.render_to_rgba8(&frame, None).unwrap();
        let both = draw(frame(true, true));
        let normal = draw(frame(false, false));
        let skip_casting = draw(frame(true, false));
        let skip_receiving = draw(frame(false, true));
        let mut lit = frame(false, false);
        lit.graphics.shadow_quality = ShadowQuality::Off;
        let lit = draw(lit);

        assert!(
            changed_area(&normal, &skip_casting) > 100,
            "{level:?} caster"
        );
        assert!(
            changed_area(&normal, &skip_receiving) > 100,
            "{level:?} receiver"
        );
        assert!(
            changed_area(&both, &lit) > 50,
            "{level:?} the receiver casts a shadow"
        );
        assert!(
            changed_area(&both, &skip_casting) < 10,
            "{level:?} no caster remains above the receiver"
        );

        if let Some(dir) = std::env::var_os("PHI_SHADOW_MARKER_SCREENSHOT_DIR") {
            for (name, pixels) in [("normal", normal), ("markers", both)] {
                RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
                    .unwrap()
                    .save(Path::new(&dir).join(format!("{level:?}-{name}.png")))
                    .unwrap();
            }
        }
    }
}
