use phi_core::App;
use phi_render::DisplayControl;
use phi_rpc::RpcTcpServer;
use web_time::Instant;

use crate::display_clock::DisplayClock;

/// Answers the requests that wait. A request such as `playtest.step` can take many seconds, so
/// the clock advances before each one. `now` gives the time, so that a test needs no real time.
pub(crate) fn answer_requests(
    rpc: &mut RpcTcpServer,
    app: &mut App,
    clock: &mut DisplayClock,
    mut now: impl FnMut() -> Instant,
) {
    loop {
        clock.advance(now(), app.world.resource_or_default::<DisplayControl>());
        if !rpc.answer_one(app) {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::thread;
    use std::time::Duration;

    use phi_core::App;
    use phi_render::{DisplayChange, DisplayControl};
    use phi_rpc::{ProjectFolder, RpcClient, RpcDispatcher, RpcTcpServer};
    use serde_json::json;
    use web_time::Instant;

    use super::answer_requests;
    use crate::display_clock::DisplayClock;

    #[test]
    fn a_wait_does_not_lose_the_time_of_an_earlier_request() {
        let mut app = App::new();
        // These tests save no capture.
        let project = ProjectFolder::new(std::env::temp_dir());
        let mut rpc = RpcTcpServer::start(RpcDispatcher::new(64, 64, project)).unwrap();
        let (woken, wakes) = channel();
        rpc.wake_on_request(move || woken.send(()).unwrap());
        let clients = [
            ("render.display", json!({})),
            ("render.set_display", json!({ "window_mode": "borderless" })),
        ]
        .map(|(method, params)| {
            let session = rpc.session().clone();
            let client = thread::spawn(move || {
                let mut client = RpcClient::connect(&session).unwrap();
                client.call(method, params).unwrap()
            });
            // The second request must be behind the first one.
            wakes.recv_timeout(Duration::from_secs(5)).unwrap();
            client
        });
        let start = Instant::now();
        let end = start + Duration::from_secs(20);
        let mut clock = DisplayClock::new(start);

        // The first request takes 20 seconds.
        let mut times = [start].into_iter();
        let now = || times.next().unwrap_or(end);
        answer_requests(&mut rpc, &mut app, &mut clock, now);
        for client in clients {
            client.join().unwrap();
        }
        let display = app.world.resource_or_default::<DisplayControl>();
        clock.advance(end, display);

        assert_eq!(
            display.change(),
            DisplayChange::Waiting { seconds_left: 15.0 }
        );
    }
}
