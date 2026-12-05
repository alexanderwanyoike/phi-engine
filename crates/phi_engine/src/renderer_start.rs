use std::future::Future;
use std::sync::Arc;

use phi_render::RenderLevel;
use phi_render_wgpu::{RenderError, WindowedRenderer};
use winit::event_loop::EventLoopProxy;
use winit::window::Window;

use crate::host_event::HostEvent;

/// Starts the renderer of the window, and sends it to the host as an event when it is ready.
pub(crate) fn start_renderer(
    window: Arc<Window>,
    proxy: EventLoopProxy<HostEvent>,
    forced: Option<RenderLevel>,
) {
    run_to_end(send_renderer(
        WindowedRenderer::new_with_level(window, forced),
        proxy,
    ));
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn start_opengl_renderer(window: Arc<Window>, proxy: EventLoopProxy<HostEvent>) {
    run_to_end(send_renderer(WindowedRenderer::new_opengl(window), proxy));
}

async fn send_renderer(
    renderer: impl Future<Output = Result<WindowedRenderer, RenderError>>,
    proxy: EventLoopProxy<HostEvent>,
) {
    let renderer = renderer.await.map(Box::new);
    if proxy
        .send_event(HostEvent::RendererReady(renderer))
        .is_err()
    {
        tracing::debug!("The game stopped before its renderer was ready");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn run_to_end(future: impl Future<Output = ()>) {
    pollster::block_on(future);
}

/// A browser page cannot block, so the future runs on the event loop of the page.
#[cfg(target_arch = "wasm32")]
fn run_to_end(future: impl Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(future);
}
