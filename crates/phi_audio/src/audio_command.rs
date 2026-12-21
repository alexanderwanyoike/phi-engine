use crate::{BusName, FadeSeconds, Volume};

/// A change of the mixer. Scripts, the wire and the agent tools all use it, so they get the same
/// checks.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioCommand {
    SetBus(SetBusArgs),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetBusArgs {
    pub bus: BusName,
    pub volume: Option<Volume>,
    pub muted: Option<bool>,
    /// The fade time of `volume`. 0 sets it at once.
    pub seconds: FadeSeconds,
}
