use winit::event_loop::EventLoopProxy;

use crate::host_event::HostEvent;
#[cfg(feature = "test_hooks")]
use crate::test_hook::{GameStopped, TestHook};

/// Controls a game that runs in a page canvas.
#[derive(Clone)]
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

#[cfg(feature = "test_hooks")]
impl GameControl {
    /// Runs the hook on the game, in the event loop of the page.
    pub fn run_test_hook(&self, hook: TestHook) -> Result<(), GameStopped> {
        self.proxy
            .send_event(HostEvent::RunTestHook(hook))
            .map_err(|_| GameStopped)
    }
}
