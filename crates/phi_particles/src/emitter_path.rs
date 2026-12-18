use glam::{Affine3A, Vec3};

use crate::emitter_pose::EmitterPose;

/// The move of an emitter in one step, from its pose at the last step to its current pose.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EmitterPath {
    previous: EmitterPose,
    pub(crate) current: EmitterPose,
    dt: f32,
}

impl EmitterPath {
    /// A step with a `dt` of 0 has no path, so no spawn time divides by 0.
    pub(crate) fn new(previous: EmitterPose, current: EmitterPose, dt: f32) -> Self {
        if dt > 0.0 {
            Self {
                previous,
                current,
                dt,
            }
        } else {
            Self::still(current)
        }
    }

    pub(crate) fn still(pose: EmitterPose) -> Self {
        Self {
            previous: pose,
            current: pose,
            dt: 0.0,
        }
    }

    /// The distance from the previous position to the current position.
    pub(crate) fn distance(&self) -> f32 {
        self.previous
            .transform
            .translation
            .distance(self.current.transform.translation)
    }

    /// The world velocity of the emitter in the step.
    pub(crate) fn velocity(&self) -> Vec3 {
        if self.dt == 0.0 {
            return Vec3::ZERO;
        }
        Vec3::from(self.current.transform.translation - self.previous.transform.translation)
            / self.dt
    }

    /// The pose at the time of a particle with `age` at the end of the step. The position
    /// and the scale blend linearly, and the rotation by slerp.
    pub(crate) fn at_age(&self, age: f32) -> EmitterPose {
        if self.dt == 0.0 || self.previous.transform == self.current.transform {
            return self.current;
        }
        let s = 1.0 - age / self.dt;
        let (previous, current) = (self.previous.transform, self.current.transform);
        let translation = previous.translation.lerp(current.translation, s);
        // A transform with a scale of 0 has no rotation to blend. A blend from a transform to
        // its mirror would take the scale through 0.
        let (previous_sign, sign) = (
            previous.matrix3.determinant().signum(),
            current.matrix3.determinant().signum(),
        );
        let transform = if previous.matrix3.determinant() == 0.0
            || current.matrix3.determinant() == 0.0
            || previous_sign != sign
        {
            Affine3A::from_mat3_translation(current.matrix3.into(), translation.into())
        } else {
            let (previous_scale, previous_rotation, _) = previous.to_scale_rotation_translation();
            let (scale, rotation, _) = current.to_scale_rotation_translation();
            Affine3A::from_scale_rotation_translation(
                previous_scale.lerp(scale, s),
                previous_rotation.slerp(rotation, s),
                translation.into(),
            )
        };
        EmitterPose {
            transform,
            ..self.current
        }
    }
}
