use phi_asset::Handle;

use crate::{BusName, FadeSeconds, Sound, SoundId, Volume};

/// A change of the mixer. It is the one path that changes the mixer, so all callers get the same
/// checks.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioCommand {
    Play(PlaySoundArgs),
    Stop {
        id: SoundId,
        fade: FadeSeconds,
    },
    SetSoundVolume {
        id: SoundId,
        volume: Volume,
        seconds: FadeSeconds,
    },
    SetVolume {
        volume: Volume,
    },
    SetBus(SetBusArgs),
    StopBus {
        bus: BusName,
        fade: FadeSeconds,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaySoundArgs {
    /// From `SoundIds`.
    pub id: SoundId,
    pub sound: Handle<Sound>,
    pub bus: Option<BusName>,
    pub volume: Volume,
    pub looped: bool,
    pub fade_in: FadeSeconds,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetBusArgs {
    pub bus: BusName,
    pub volume: Option<Volume>,
    pub muted: Option<bool>,
    /// The fade time of `volume`. 0 sets it at once.
    pub seconds: FadeSeconds,
}
