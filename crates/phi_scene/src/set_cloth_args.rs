use serde::{Deserialize, Serialize};

use crate::ClothPatch;

/// The arguments of `SceneCommand::SetCloth`. The command runs `reset`, then `set`, then
/// `enabled`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetClothArgs {
    pub id: u64,
    /// The name of the piece in the `cloth` list of the rig.
    pub cloth: String,
    /// `true` after `false` starts the piece again from its rest shape at the place of now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The values over the file values. A value that is not given keeps its value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set: Option<ClothPatch>,
    /// Removes the values of `set`, so the piece has the values of the rig file.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reset: bool,
}
