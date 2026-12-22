use phi_core::World;
use phi_storage::Storage;

/// Waits until each save of the scripts is complete. The process can end after the window
/// closes, and a write that did not end is lost.
pub(crate) fn finish_last_saves(world: &mut World) {
    world.resource_or_default::<Storage>().finish();
}
