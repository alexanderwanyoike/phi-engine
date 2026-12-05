//! Tests headless renderers that start and stop on several threads at once.

use std::sync::{Arc, Barrier};

use phi_core::World;
use phi_render::FrameDesc;
use phi_render_wgpu::HeadlessRenderer;

#[test]
fn headless_renderers_can_start_and_stop_on_many_threads_at_once() {
    let threads: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..5 {
                    drop(HeadlessRenderer::new(64, 64).expect("headless renderer"));
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().expect("a renderer thread panicked");
    }
}

#[test]
fn headless_renderers_capture_frames_on_several_threads() {
    let renderers: Vec<_> = (0..4)
        .map(|_| HeadlessRenderer::new(320, 180).expect("headless renderer"))
        .collect();
    let start = Arc::new(Barrier::new(renderers.len()));
    let threads: Vec<_> = renderers
        .into_iter()
        .map(|mut renderer| {
            let start = Arc::clone(&start);
            std::thread::spawn(move || {
                let frame = FrameDesc::extract(&World::new());
                (0..8)
                    .map(|_| {
                        start.wait();
                        renderer
                            .render_to_rgba8(&frame, None)
                            .map(|bytes| bytes.len())
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    for thread in threads {
        for result in thread.join().expect("a renderer thread panicked") {
            assert_eq!(result.expect("the capture completed"), 320 * 180 * 4);
        }
    }
}
