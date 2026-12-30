use serde::{Deserialize, Serialize};

use super::physics_rig_file::rig_field;
use super::validation::check_layers;
use super::{CollisionLayerNames, PhysicsRigFile, ScenePhysicsError};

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
    /// When absent, the piece takes the `layers` of the rig.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<String>>,
    /// When absent, the piece takes the `mask` of the rig.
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

impl ClothPieceFile {
    /// The piece with the layers and the mask of `rig` where the piece has none of its own.
    pub fn in_rig(&self, rig: &PhysicsRigFile) -> Self {
        Self {
            layers: Some(self.layers.clone().unwrap_or_else(|| rig.layers.clone())),
            mask: Some(self.mask.clone().unwrap_or_else(|| rig.mask.clone())),
            ..self.clone()
        }
    }

    /// Checks the fields that need no model. `piece` is the field of the piece, such as
    /// `cloth[0]`. The sizes come before `pinned_rows`, because its range needs them.
    pub(crate) fn check_fields(
        &self,
        path: &str,
        piece: &str,
        layers: &CollisionLayerNames,
    ) -> Result<(), ScenePhysicsError> {
        let error = |field: &str, message: String| {
            ScenePhysicsError::new(path, rig_field(format_args!("{piece}.{field}")), message)
        };
        if self.name.is_empty() {
            return Err(error("name", "needs a name, such as \"tail_a\"".to_owned()));
        }
        let columns = self.columns as usize;
        if columns < 2 {
            return Err(error(
                "columns",
                format!("needs 2 or more columns. It got {}", self.columns),
            ));
        }
        let bones = self.bones.len();
        if !bones.is_multiple_of(columns) {
            return Err(error(
                "bones",
                format!(
                    "has {bones} bones, which is not a whole number of rows of {columns} columns"
                ),
            ));
        }
        let rows = bones / columns;
        if rows < 2 {
            return Err(error(
                "bones",
                format!("needs 2 or more rows of {columns} columns. It has {bones} bones"),
            ));
        }
        if !(1..rows).contains(&(self.pinned_rows as usize)) {
            return Err(error(
                "pinned_rows",
                format!(
                    "needs from 1 to {} pinned rows for {rows} rows. It got {}",
                    rows - 1,
                    self.pinned_rows
                ),
            ));
        }
        for (field, stiffness) in [
            ("stretch_stiffness", self.stretch_stiffness),
            ("bend_stiffness", self.bend_stiffness),
        ] {
            if !(stiffness > 0.0 && stiffness <= 1.0) {
                return Err(error(
                    field,
                    format!("needs a value above 0 up to 1. It got {stiffness}"),
                ));
            }
        }
        if !(self.damping.is_finite() && self.damping >= 0.0) {
            return Err(error(
                "damping",
                format!("needs a damping of 0 or more. It got {}", self.damping),
            ));
        }
        if !(self.mass.is_finite() && self.mass > 0.0) {
            return Err(error(
                "mass",
                format!("needs a mass above 0 in kilograms. It got {}", self.mass),
            ));
        }
        if self.layers.as_ref().is_some_and(Vec::is_empty) {
            return Err(error(
                "layers",
                "needs one or more collision layers, such as [\"cloth\"]".to_owned(),
            ));
        }
        for (field, names) in [("layers", &self.layers), ("mask", &self.mask)] {
            if let Some(names) = names {
                check_layers(
                    path,
                    &rig_field(format_args!("{piece}.{field}")),
                    names,
                    layers,
                )?;
            }
        }
        Ok(())
    }
}
