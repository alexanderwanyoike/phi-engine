use phi_render::{Msaa, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/msaa_scene.rs"]
mod msaa_scene;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

#[test]
fn fxaa_smooths_meshes_and_sprites_without_changing_the_interface() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = msaa_scene::frame(Msaa::Off);
        frame.graphics.fxaa = false;
        let plain = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.graphics.fxaa = true;
        let smooth = renderer.render_to_rgba8(&frame, None).unwrap();
        if renderer.caps().msaa4_available {
            let blended = |start_x, end_x| {
                (40..HEIGHT)
                    .flat_map(|y| (start_x..end_x).map(move |x| (x, y)))
                    .filter(|(x, y)| {
                        let pos = ((y * WIDTH + x) * 4) as usize;
                        !(20..230).contains(&plain[pos]) && (20..230).contains(&smooth[pos])
                    })
                    .count()
            };
            assert!(blended(0, 128) > 25, "{level:?} mesh edge");
            assert!(blended(128, 256) > 25, "{level:?} sprite edge");
        } else {
            assert_eq!(plain, smooth, "{level:?} FXAA fallback");
        }
        for y in 8..28 {
            let start = (y * WIDTH + 8) as usize * 4;
            let end = start + 72 * 4;
            assert_eq!(&plain[start..end], &smooth[start..end], "{level:?} UI");
        }
        assert_eq!(renderer.frame_stats().pipelines_made_during_play, 0);
    }
}

#[test]
fn basic_does_not_apply_fxaa() {
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    let mut frame = msaa_scene::frame(Msaa::Off);
    frame.graphics.fxaa = false;
    renderer.render(&frame, None).unwrap();
    let plain = renderer.rgba().to_vec();
    frame.graphics.fxaa = true;
    renderer.render(&frame, None).unwrap();
    assert_eq!(renderer.rgba(), plain);
}
