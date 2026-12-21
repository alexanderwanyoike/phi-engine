use phi_core::nearest_name;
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
    if known.is_empty() {
        return "It has no buses.".to_owned();
    }
    let names: Vec<&str> = known.iter().map(BusName::as_str).collect();
    let list = format!("It has {}.", names.join(", "));
    match nearest_name(bus.as_str(), &names) {
        Some(name) => format!("{list} Did you mean {name}?"),
        None => list,
    }
}
