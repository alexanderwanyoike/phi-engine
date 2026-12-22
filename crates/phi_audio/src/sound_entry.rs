use phi_asset::Handle;

use crate::{BusName, Sound, SoundId, SoundState};

/// One sound of the mixer, for tools that read the mix.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundEntry<'a> {
    pub id: SoundId,
    pub sound: Handle<Sound>,
    pub bus: Option<&'a BusName>,
    /// The current volume of the sound, with no bus and no master volume.
    pub volume: f32,
    /// The volume after the bus, the mute and the master volume.
    pub output_volume: f32,
    pub state: SoundState,
    pub looped: bool,
    /// Seconds of play on the frame clock.
    pub seconds: f64,
}
