use thiserror::Error;

use crate::nearest_name;

/// A cloth command that the entity or its rig cannot take.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ClothError {
    #[error("SetCloth needs the cloth plugin. Set cloth = true in [plugins] of phi.toml.")]
    PluginOff,
    #[error(
        "entity {0} is no model with cloth. Give its model placement a physics_rig with a cloth \
         list."
    )]
    NoCloth(u64),
    #[error("The rig of {model} has no cloth {piece}. {}", hint(piece, known))]
    UnknownPiece {
        model: String,
        piece: String,
        /// The piece names of the rig, in the order of its `cloth` list.
        known: Vec<String>,
    },
}

fn hint(piece: &str, known: &[String]) -> String {
    let known: Vec<&str> = known.iter().map(String::as_str).collect();
    match nearest_name(piece, &known) {
        Some(name) => format!("Did you mean {name}?"),
        None => format!("It has {}.", known.join(", ")),
    }
}
