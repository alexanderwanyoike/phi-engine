use std::time::{Duration, Instant};

use phi_core::App;
use phi_script::ScriptRuntime;

/// Wait for the file notification without advancing the simulation.
pub fn wait(app: &mut App) {
    let mut runtime = app.world.remove_resource::<ScriptRuntime>().unwrap();
    let before = runtime.reload_count;
    let deadline = Instant::now() + Duration::from_secs(5);
    while runtime.reload_count == before && runtime.last_error().is_none() {
        assert!(Instant::now() < deadline, "no script reload arrived");
        runtime.check_hot_reload(&mut app.world);
        std::thread::yield_now();
    }
    app.world.insert_resource(runtime);
}
