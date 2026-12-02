use winit::event_loop::EventLoopProxy;

use crate::host_event::HostEvent;

/// Controls a game that runs in a page canvas.
pub struct GameControl {
    proxy: EventLoopProxy<HostEvent>,
}

impl GameControl {
    pub(crate) fn new(proxy: EventLoopProxy<HostEvent>) -> Self {
        Self { proxy }
    }

    /// Stops the game. A game that already stopped stays stopped.
    pub fn stop(&self) {
        if self.proxy.send_event(HostEvent::Stop).is_err() {
            tracing::debug!("The game had already stopped");
        }
    }
}
