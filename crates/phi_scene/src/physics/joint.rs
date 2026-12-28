use phi_core::Vec3;

use super::joint_file::{JointFile, JointKindName};
use super::{JointPose, PhysicsDimension};

/// Joins the body of an entity to the nearest body above it, in 2D or 3D. A 2D joint has a z of
/// 0 in its anchor and in the axis of a slider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Joint {
    /// A joint that is not enabled is broken.
    pub enabled: bool,
    /// The joint point in the space of the entity.
    pub anchor: Vec3,
    pub kind: JointKind,
}

/// The motion that a joint lets free. An axis is a direction in the space of the entity. Its
/// length has no effect. No limit means that the motion has no end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JointKind {
    Fixed,
    Hinge {
        /// The z axis in 2D.
        axis: Vec3,
        limits_degrees: Option<[f32; 2]>,
    },
    /// Only in 3D.
    Ball {
        /// The axis of the twist.
        axis: Vec3,
        swing_degrees: Option<f32>,
        twist_degrees: Option<[f32; 2]>,
    },
    Slider {
        axis: Vec3,
        limits: Option<[f32; 2]>,
    },
}

pub(super) const HINGE_AXIS_2D: Vec3 = Vec3::Z;
pub(super) const DEFAULT_BALL_AXIS: Vec3 = Vec3::Y;

impl Joint {
    /// The form of the scene file, without the default values.
    pub(crate) fn to_file(self, dimension: PhysicsDimension, rest: Option<JointPose>) -> JointFile {
        let numbers = |vector: Vec3| match dimension {
            PhysicsDimension::Two => vec![vector.x, vector.y],
            PhysicsDimension::Three => vector.to_array().to_vec(),
        };
        let file = JointFile {
            enabled: self.enabled,
            anchor: (self.anchor != Vec3::ZERO).then(|| numbers(self.anchor)),
            rest,
            ..JointFile::new(JointKindName::Fixed)
        };
        match self.kind {
            JointKind::Fixed => file,
            JointKind::Hinge {
                axis,
                limits_degrees,
            } => JointFile {
                kind: JointKindName::Hinge,
                axis: (dimension == PhysicsDimension::Three).then(|| numbers(axis)),
                limits_degrees: limits_degrees.map(Vec::from),
                ..file
            },
            JointKind::Ball {
                axis,
                swing_degrees,
                twist_degrees,
            } => JointFile {
                kind: JointKindName::Ball,
                axis: (axis != DEFAULT_BALL_AXIS).then(|| numbers(axis)),
                swing_degrees,
                twist_degrees: twist_degrees.map(Vec::from),
                ..file
            },
            JointKind::Slider { axis, limits } => JointFile {
                kind: JointKindName::Slider,
                axis: Some(numbers(axis)),
                limits: limits.map(Vec::from),
                ..file
            },
        }
    }
}
