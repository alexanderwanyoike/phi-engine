//! Tests headless renderers that start and stop on several threads at once.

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
