use phi_core::{App, World};

use crate::{sync_loading_pause, AssetServer, WaitError};

/// Completes the held loads before the next game step, so that the step runs game time.
pub fn complete_held_loads(world: &mut World) -> Result<(), WaitError> {
    if let Some(server) = world.get_resource_mut::<AssetServer>() {
        if server.is_holding() {
            server.complete_held()?;
        }
    }
    sync_loading_pause(world);
    Ok(())
}

/// Runs `count` frames of `dt`, and completes the held loads before each frame.
///
/// A frame that runs during a held load runs no game time, and the load time depends on the
/// disk. So a headless step that did not wait would stop at a different game time on each run.
pub fn step_frames_after_held_loads(app: &mut App, count: u32, dt: f32) -> Result<(), WaitError> {
    for _ in 0..count {
        complete_held_loads(&mut app.world)?;
        app.tick(dt);
    }
    Ok(())
}
