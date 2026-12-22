use phi_core::App;
use phi_render::DisplayControl;
use phi_rpc::RpcTcpServer;
use web_time::Instant;

use crate::display_clock::DisplayClock;

/// Answers the requests that wait. `now` gives the time, so that a test needs no real time.
pub(crate) fn answer_requests(
    rpc: &mut RpcTcpServer,
    app: &mut App,
    clock: &mut DisplayClock,
    mut now: impl FnMut() -> Instant,
) {
    clock.advance(now(), app.world.resource_or_default::<DisplayControl>());
    rpc.poll(app);
}
