use phi_core::App;
#[cfg(feature = "live_tools")]
use phi_rpc::RpcTcpServer;
use phi_script::QuitControl;
use winit::dpi::LogicalSize;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::{Window, WindowAttributes};

use crate::desktop_listener::DesktopListener;
use crate::host_error::HostError;
use crate::host_event::HostEvent;
use crate::window::WindowConfig;
use crate::windowed_host::WindowedHost;

pub fn run_windowed(app: App, config: WindowConfig) -> Result<(), HostError> {
    let event_loop = new_event_loop()?;
    let host = new_host(app, config, &event_loop);
    run_host(event_loop, host)
}

/// Opens the window, and answers the requests of the server before each frame.
#[cfg(feature = "live_tools")]
pub(crate) fn run_windowed_with_rpc(
    app: App,
    config: WindowConfig,
    rpc_server: RpcTcpServer,
) -> Result<(), HostError> {
    let event_loop = new_event_loop()?;
    let mut host = new_host(app, config, &event_loop);
    host.control_remotely(rpc_server);
    run_host(event_loop, host)
}

fn new_event_loop() -> Result<EventLoop<HostEvent>, HostError> {
    Ok(EventLoop::with_user_event().build()?)
}

fn new_host(
    mut app: App,
    config: WindowConfig,
    event_loop: &EventLoop<HostEvent>,
) -> WindowedHost<DesktopListener> {
    // A desktop window can close, so the scripts can quit the game.
    app.world.insert_resource(QuitControl::allowed());
    let attributes = desktop_window(&config);
    WindowedHost::new(
        app,
        &config,
        attributes,
        event_loop.create_proxy(),
        DesktopListener::default(),
    )
}

fn desktop_window(config: &WindowConfig) -> WindowAttributes {
    Window::default_attributes()
        .with_title(&config.title)
        .with_inner_size(LogicalSize::new(config.width, config.height))
}

fn run_host(
    event_loop: EventLoop<HostEvent>,
    mut host: WindowedHost<DesktopListener>,
) -> Result<(), HostError> {
    // Each frame asks for the next frame, so the loop waits only while the window is hidden.
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut host)?;
    host.into_listener().result()
}
