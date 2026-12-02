use phi_core::App;
#[cfg(feature = "live_tools")]
use phi_rpc::RpcTcpServer;
use winit::event_loop::{ControlFlow, EventLoop};

use crate::windowed_host::WindowedHost;

pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

pub fn run_windowed(app: App, config: WindowConfig) {
    run_host(WindowedHost::new(app, config));
}

/// Opens the window, and answers the requests of the server before each frame.
#[cfg(feature = "live_tools")]
pub(crate) fn run_windowed_with_rpc(app: App, config: WindowConfig, rpc_server: RpcTcpServer) {
    let mut host = WindowedHost::new(app, config);
    host.rpc_server = Some(rpc_server);
    run_host(host);
}

fn run_host(mut host: WindowedHost) {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut host).expect("event loop failed");
}
