use phi_audio::{AudioOutput, AudioStats};
use phi_core::World;

pub(crate) fn resume_audio(world: &mut World) {
    let available = world.resource_or_default::<AudioOutput>().resume();
    world.resource_or_default::<AudioStats>().hardware_available = available;
}
