use phi_render::{Msaa, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/msaa_scene.rs"]
mod msaa_scene;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 144;

#[test]
fn multisampling_changes_the_geometry_but_not_the_interface() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = msaa_scene::frame(Msaa::X4);
        let smooth = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.graphics.msaa = Msaa::Off;
        let plain = renderer.render_to_rgba8(&frame, None).unwrap();
        if !renderer.caps().msaa4_available {
            assert_eq!(plain, smooth, "{level:?} unsupported multisampling");
            continue;
        }
        let changed = smooth
            .as_chunks::<4>()
            .0
            .iter()
            .zip(plain.as_chunks::<4>().0)
            .filter(|(a, b)| a[0].abs_diff(b[0]) > 20)
            .count();
        assert!(changed > 25, "{level:?} only {changed} edge pixels changed");
        for y in 8..28 {
            let start = (y * WIDTH + 8) as usize * 4;
            let end = start + 72 * 4;
            assert_eq!(&smooth[start..end], &plain[start..end], "{level:?} UI");
        }
        frame.graphics.msaa = Msaa::X4;
        let restored = renderer.render_to_rgba8(&frame, None).unwrap();
        assert_eq!(restored, smooth, "{level:?} live settings");
        assert_eq!(renderer.frame_stats().pipelines_made_during_play, 0);
    }
}

#[test]
fn basic_keeps_the_same_image_with_either_sample_count() {
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer
        .render(&msaa_scene::frame(Msaa::Off), None)
        .unwrap();
    let plain = renderer.rgba().to_vec();
    renderer.render(&msaa_scene::frame(Msaa::X4), None).unwrap();
    assert_eq!(renderer.rgba(), plain);
}

#[test]
fn sprites_draw_with_msaa_in_a_scene_without_meshes() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut frame = msaa_scene::frame(Msaa::X4);
        frame.meshes.clear();
        frame.ui = Default::default();
        let picture = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.graphics.msaa = Msaa::Off;
        let plain = renderer.render_to_rgba8(&frame, None).unwrap();
        if renderer.caps().msaa4_available {
            let changed_edges = picture
                .as_chunks::<4>()
                .0
                .iter()
                .zip(plain.as_chunks::<4>().0)
                .filter(|(a, b)| a[0].abs_diff(b[0]) > 20)
                .count();
            assert!(
                changed_edges > 10,
                "{level:?} only {changed_edges} sprite edge pixels changed"
            );
        } else {
            assert_eq!(picture, plain);
        }
        let grey_edges = picture
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| (20..200).contains(&p[0]))
            .count();
        assert!(grey_edges > 25, "{level:?} smooth sprite edges");
    }
}
