use phi_core::{normalized_rotation, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use super::PhysicsDimension;

/// The pose of a joint in which each free angle and distance is 0. It is the transform of the
/// entity below the other body of the joint, without the scale.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "needs a position and a rotation in the form of transform2d or transform3d"
)]
pub enum JointRest {
    In2D { position: Vec2, rotation: f32 },
    In3D { position: Vec3, rotation: Quat },
}

impl JointRest {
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
