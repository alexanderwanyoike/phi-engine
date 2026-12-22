use phi_names::known_names_hint;
use thiserror::Error;

use crate::BusName;

/// A command that the mixer cannot take.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AudioError {
    #[error(
        "phi.toml has no audio bus {}. {} Phi reads phi.toml at start, so restart the game after \
         you add a bus.",
        bus.as_str(),
        hint(bus, known)
    )]
    UnknownBus {
        bus: BusName,
        /// The buses of `phi.toml`, in name order.
        known: Vec<BusName>,
    },
}

fn hint(bus: &BusName, known: &[BusName]) -> String {
    let names: Vec<&str> = known.iter().map(BusName::as_str).collect();
    known_names_hint(bus.as_str(), &names, "It has no buses.")
}
