use serde::{Deserialize, Serialize};

use super::ClothPieceFile;

/// The values that a game gives a piece of cloth over its file values, with `SetCloth`. A value
/// that is not given keeps the file value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClothPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stretch_stiffness: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend_stiffness: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damping: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mass: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Vec<String>>,
}

impl ClothPatch {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Takes each value that `other` gives.
    pub fn merge(&mut self, other: ClothPatch) {
        self.stretch_stiffness = other.stretch_stiffness.or(self.stretch_stiffness);
        self.bend_stiffness = other.bend_stiffness.or(self.bend_stiffness);
        self.damping = other.damping.or(self.damping);
        self.mass = other.mass.or(self.mass);
        self.mask = other.mask.or(self.mask.take());
    }

    /// `file` with the values of the patch.
    pub fn apply(&self, file: &ClothPieceFile) -> ClothPieceFile {
        ClothPieceFile {
            stretch_stiffness: self.stretch_stiffness.unwrap_or(file.stretch_stiffness),
            bend_stiffness: self.bend_stiffness.unwrap_or(file.bend_stiffness),
            damping: self.damping.unwrap_or(file.damping),
            mass: self.mass.unwrap_or(file.mass),
            mask: self.mask.clone().or_else(|| file.mask.clone()),
            ..file.clone()
        }
    }
}
