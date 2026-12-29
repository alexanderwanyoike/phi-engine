use serde::{Deserialize, Serialize};

/// One piece of cloth in the `cloth` list of a physics rig: a grid of bones of the model.
/// `bones[row * columns + column]` is the bone of that row and column, so the order of the file is
/// the order of the particles. Row 0 is the row at the collar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClothPieceFile {
    pub name: String,
    pub bones: Vec<String>,
    pub columns: u32,
    /// The first rows, which follow the model.
    #[serde(default = "default_pinned_rows")]
    pub pinned_rows: u32,
    /// Above 0 up to 1. It also gives the shear edges.
    #[serde(default = "default_stretch_stiffness")]
    pub stretch_stiffness: f32,
    /// Above 0 up to 1.
    #[serde(default = "default_bend_stiffness")]
    pub bend_stiffness: f32,
    /// The linear damping of the particles, per second.
    #[serde(default = "default_damping")]
    pub damping: f32,
    /// The mass of the piece in kilograms.
    #[serde(default = "default_mass")]
    pub mass: f32,
    /// The layers of the rig when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<String>>,
    /// The mask of the rig when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Vec<String>>,
}

fn default_pinned_rows() -> u32 {
    1
}

fn default_stretch_stiffness() -> f32 {
    1.0
}

fn default_bend_stiffness() -> f32 {
    0.1
}

fn default_damping() -> f32 {
    4.0
}

fn default_mass() -> f32 {
    0.2
}
