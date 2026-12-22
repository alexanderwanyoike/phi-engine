use phi_core::World;
use phi_storage::Storage;

/// The store with the results of its writes, also when the game does not step.
pub(crate) fn current_storage(world: &mut World) -> &mut Storage {
    let storage = world.resource_or_default::<Storage>();
    storage.poll();
    storage
}
