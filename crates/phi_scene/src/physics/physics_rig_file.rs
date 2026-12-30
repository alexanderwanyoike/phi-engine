use phi_core::Vec3;
use serde::{Deserialize, Serialize};

use super::validation::{check_layers, validate_shape_3d};
use super::{
    Body, BodyKind, ClothPieceFile, Collider3D, ColliderShape3D, CollisionLayerNames, JointFile,
    PhysicsDimension, ScenePhysicsError,
};

/// The `physics_rig` field of a model placement: bodies with joints on the bones of the model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhysicsRigFile {
    pub layers: Vec<String>,
    pub mask: Vec<String>,
    #[serde(default = "default_linear_damping")]
    pub linear_damping: f32,
    #[serde(default = "default_angular_damping")]
    pub angular_damping: f32,
    #[serde(default)]
    pub parts: Vec<RigPartFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cloth: Vec<ClothPieceFile>,
}

/// One body of a rig, on the bone with the name `bone`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RigPartFile {
    pub bone: String,
    pub shape: ColliderShape3D,
    /// The centre of the shape in the space of the bone.
    #[serde(default, skip_serializing_if = "is_origin")]
    pub offset: Vec3,
    /// In kilograms.
    pub mass: f32,
    /// Joins the part to the nearest bone above it that has a part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<JointFile>,
}

pub(crate) const RIG_FIELD: &str = "physics_rig";

fn default_linear_damping() -> f32 {
    0.4
}

fn default_angular_damping() -> f32 {
    1.7
}

fn is_origin(offset: &Vec3) -> bool {
    *offset == Vec3::ZERO
}

/// The JSON path of a field of the rig, from the model placement.
pub(crate) fn rig_field(rest: impl std::fmt::Display) -> String {
    format!("{RIG_FIELD}.{rest}")
}

fn error(
    path: &str,
    field: impl std::fmt::Display,
    message: impl Into<String>,
) -> ScenePhysicsError {
    ScenePhysicsError::new(path, rig_field(field), message)
}

impl PhysicsRigFile {
    /// A rig with the default damping.
    pub fn new(layers: Vec<String>, mask: Vec<String>, parts: Vec<RigPartFile>) -> Self {
        Self {
            layers,
            mask,
            linear_damping: default_linear_damping(),
            angular_damping: default_angular_damping(),
            parts,
            cloth: Vec::new(),
        }
    }

    /// Checks the fields that need no model. `path` is the JSON path of the model placement.
    pub fn check_fields(
        &self,
        path: &str,
        layers: &CollisionLayerNames,
    ) -> Result<(), ScenePhysicsError> {
        if self.layers.is_empty() {
            return Err(error(
                path,
                "layers",
                "needs one or more collision layers, such as [\"enemy_parts\"]",
            ));
        }
        check_layers(path, &rig_field("layers"), &self.layers, layers)?;
        check_layers(path, &rig_field("mask"), &self.mask, layers)?;
        for (field, damping) in [
            ("linear_damping", self.linear_damping),
            ("angular_damping", self.angular_damping),
        ] {
            if !(damping.is_finite() && damping >= 0.0) {
                return Err(error(
                    path,
                    field,
                    format!("needs a damping of 0 or more. It got {damping}"),
                ));
            }
        }
        for (index, part) in self.parts.iter().enumerate() {
            part.check_fields(path, &format!("parts[{index}]"))?;
        }
        for (index, piece) in self.cloth.iter().enumerate() {
            let field = format!("cloth[{index}]");
            if let Some(other) = self.cloth[..index]
                .iter()
                .position(|other| other.name == piece.name)
            {
                return Err(error(
                    path,
                    format_args!("{field}.name"),
                    format!("{} already names cloth[{other}]", piece.name),
                ));
            }
            piece.check_fields(path, &field, layers)?;
            self.check_cloth_meets_parts(path, &field, piece)?;
        }
        Ok(())
    }

    /// The contact test needs the mask of each side to have a layer of the other side. A piece
    /// whose mask names a layer of the parts meets them only if the mask of the rig has a layer of
    /// the piece.
    fn check_cloth_meets_parts(
        &self,
        path: &str,
        field: &str,
        piece: &ClothPieceFile,
    ) -> Result<(), ScenePhysicsError> {
        let mask = piece.mask.as_ref().unwrap_or(&self.mask);
        let Some(part_layer) = mask.iter().find(|layer| self.layers.contains(layer)) else {
            return Ok(());
        };
        let cloth_layers = piece.layers.as_ref().unwrap_or(&self.layers);
        if self.parts.is_empty() || cloth_layers.iter().any(|layer| self.mask.contains(layer)) {
            return Ok(());
        }
        // The fix of the other case, a layer of the parts in the mask of the rig, would make the
        // parts touch each other.
        if piece.layers.is_none() {
            return Err(error(
                path,
                format_args!("{field}.mask"),
                format!(
                    "has {part_layer}, a layer of the parts, but the cloth has the layers of the \
                     parts. Give {field} its own layers, such as [\"cloth\"], and add that layer \
                     to {}.",
                    rig_field("mask")
                ),
            ));
        }
        Err(error(
            path,
            format_args!("{field}.mask"),
            format!(
                "has {part_layer}, a layer of the parts, but the mask of the rig has no layer of \
                 this cloth ({}). Add {} to {}.",
                cloth_layers.join(", "),
                cloth_layers[0],
                rig_field("mask")
            ),
        ))
    }
}

impl RigPartFile {
    fn check_fields(&self, path: &str, part: &str) -> Result<(), ScenePhysicsError> {
        if !(self.mass.is_finite() && self.mass > 0.0) {
            return Err(error(
                path,
                format_args!("{part}.mass"),
                format!("needs a mass above 0 in kilograms. It got {}", self.mass),
            ));
        }
        validate_shape_3d(path, &rig_field(format_args!("{part}.shape")), &self.shape)?;
        if !self.offset.is_finite() {
            return Err(error(
                path,
                format_args!("{part}.offset"),
                "needs 3 finite numbers",
            ));
        }
        let Some(joint) = &self.joint else {
            return Ok(());
        };
        if joint.rest.is_some() {
            return Err(error(
                path,
                format_args!("{part}.joint.rest"),
                "the joint of a part has no rest. The rest pose of the model is its rest.",
            ));
        }
        if !joint.enabled {
            return Err(error(
                path,
                format_args!("{part}.joint.enabled"),
                "the joint of a part is always enabled",
            ));
        }
        joint.check(PhysicsDimension::Three).map_err(|joint| {
            error(
                path,
                format_args!("{part}.joint.{}", joint.field),
                joint.message,
            )
        })
    }
}

impl PhysicsRigFile {
    pub(crate) fn part_body(&self) -> Body {
        Body {
            kind: BodyKind::Kinematic,
            linear_damping: self.linear_damping,
            angular_damping: self.angular_damping,
            ..Body::default()
        }
    }

    pub(crate) fn part_collider(&self, part: &RigPartFile) -> Collider3D {
        Collider3D {
            shape: part.shape.clone(),
            offset: part.offset,
            layers: self.layers.clone(),
            mask: Some(self.mask.clone()),
            ..Collider3D::default()
        }
    }
}
