use phi_core::{normalized_rotation, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use super::PhysicsDimension;

/// The place and the turn of an entity in the space of the other body of its joint.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "needs a position and a rotation in the form of transform2d or transform3d"
)]
pub enum JointPose {
    In2D { position: Vec2, rotation: f32 },
    In3D { position: Vec3, rotation: Quat },
}

impl JointPose {
    /// The rest pose of a file that passed `check`, with a unit rotation as in a `transform3d`.
    pub(crate) fn normalized(self) -> Self {
        match self {
            Self::In3D { position, rotation } if !rotation.is_normalized() => Self::In3D {
                position,
                rotation: normalized_rotation(rotation)
                    .expect("the checked rotation is finite and not zero"),
            },
            rest => rest,
        }
    }

    pub(super) fn dimension(self) -> PhysicsDimension {
        match self {
            Self::In2D { .. } => PhysicsDimension::Two,
            Self::In3D { .. } => PhysicsDimension::Three,
        }
    }

    pub(super) fn check(self, dimension: PhysicsDimension) -> Result<(), String> {
        let is_valid = match (self, dimension) {
            (Self::In2D { position, rotation }, PhysicsDimension::Two) => {
                position.is_finite() && rotation.is_finite()
            }
            (Self::In3D { position, rotation }, PhysicsDimension::Three) => {
                position.is_finite() && normalized_rotation(rotation).is_some()
            }
            (_, dimension) => {
                let (transform, physics) = match dimension {
                    PhysicsDimension::Two => ("transform2d", "2D"),
                    PhysicsDimension::Three => ("transform3d", "3D"),
                };
                return Err(format!(
                    "needs a position and a rotation in the form of {transform}, because the \
                     body is in {physics} physics"
                ));
            }
        };
        if is_valid {
            Ok(())
        } else {
            Err("the numbers must be finite, and a 3D rotation must not be zero".to_owned())
        }
    }
}
