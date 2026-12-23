use phi_core::App;
use web_sys::HtmlCanvasElement;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys};
use winit::window::Window;

use crate::game_control::GameControl;
use crate::host_error::HostError;
use crate::host_listener::HostListener;
use crate::web_fullscreen::WebFullscreen;
use crate::web_pointer_lock::WebPointerLock;
use crate::window::WindowConfig;
use crate::windowed_host::WindowedHost;

/// Starts the game in the canvas of a page, and returns at once. The listener gets the start
/// when the renderer submits its first frame. Each engine instance can create one winit loop.
pub fn start_in_canvas<L: HostListener + 'static>(
    app: App,
    config: WindowConfig,
    canvas: HtmlCanvasElement,
    listener: L,
) -> Result<GameControl, HostError> {
    spawn_host(app, config, canvas, listener, |_| {})
}

/// Starts the game as `start_in_canvas` does, but the game takes no steps of its own. Only the
/// test hooks step it, so that a replay gives each fixed update its input.
#[cfg(feature = "test_hooks")]
pub fn start_stepped_in_canvas<L: HostListener + 'static>(
    app: App,
    config: WindowConfig,
    canvas: HtmlCanvasElement,
    listener: L,
) -> Result<GameControl, HostError> {
    spawn_host(
        app,
        config,
        canvas,
        listener,
        WindowedHost::step_only_by_test_hooks,
    )
}

fn spawn_host<L: HostListener + 'static>(
    app: App,
    config: WindowConfig,
    canvas: HtmlCanvasElement,
    listener: L,
    prepare: impl FnOnce(&mut WindowedHost<L>),
) -> Result<GameControl, HostError> {
    let event_loop = EventLoop::with_user_event().build()?;
    // The page gives each frame through requestAnimationFrame, so a poll only uses the CPU.
    event_loop.set_control_flow(ControlFlow::Wait);
    // The page sets the size of the canvas. winit prevents the default action of all keys,
    // Tab too, so the page prevents it only for the keys of the game.
    let attributes = Window::default_attributes()
        .with_title(&config.title)
        .with_canvas(Some(canvas.clone()))
        .with_prevent_default(false);
    let control = GameControl::new(event_loop.create_proxy());
    let mut host = WindowedHost::new(
        app,
        &config,
        attributes,
        #[cfg(not(feature = "basic"))]
        event_loop.create_proxy(),
        listener,
    );
    let pointer_lock = WebPointerLock::new(canvas.clone(), event_loop.create_proxy())?;
    host.use_web_pointer_lock(pointer_lock);
    let fullscreen = WebFullscreen::new(canvas, event_loop.create_proxy())?;
    host.use_web_fullscreen(fullscreen);
    prepare(&mut host);
    event_loop.spawn_app(host);
    Ok(control)
}
