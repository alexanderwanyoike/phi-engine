use phi_core::App;
use web_sys::HtmlCanvasElement;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys};
use winit::window::Window;

use crate::game_control::GameControl;
use crate::host_error::HostError;
use crate::host_listener::HostListener;
use crate::window::WindowConfig;
use crate::windowed_host::WindowedHost;

/// Starts the game in the canvas of a page, and returns at once. The listener gets the start
/// when the GPU device is ready. A page can start one game, because winit makes one event loop.
pub fn start_in_canvas(
    app: App,
    config: WindowConfig,
    canvas: HtmlCanvasElement,
    listener: impl HostListener + 'static,
) -> Result<GameControl, HostError> {
    let event_loop = EventLoop::with_user_event().build()?;
    // The page gives each frame through requestAnimationFrame, so a poll only uses the CPU.
    event_loop.set_control_flow(ControlFlow::Wait);
    // The page sets the size of the canvas. winit prevents the default action of all keys,
    // Tab too, so the page prevents it only for the keys of the game.
    let attributes = Window::default_attributes()
        .with_title(&config.title)
        .with_canvas(Some(canvas))
        .with_prevent_default(false);
    let control = GameControl::new(event_loop.create_proxy());
    let host = WindowedHost::new(
        app,
        &config,
        attributes,
        event_loop.create_proxy(),
        listener,
    );
    event_loop.spawn_app(host);
    Ok(control)
}
