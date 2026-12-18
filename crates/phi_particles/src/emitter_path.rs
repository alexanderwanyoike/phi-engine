use glam::{Affine3A, Quat, Vec3};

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

    /// The world velocity of the emitter in the step. A jump that gives an infinite velocity
    /// gives 0, because `inherit_velocity` times infinity can be NaN.
    pub(crate) fn velocity(&self) -> Vec3 {
        if self.dt == 0.0 {
            return Vec3::ZERO;
        }
        let velocity =
            Vec3::from(self.current.transform.translation - self.previous.transform.translation)
                / self.dt;
        if velocity.is_finite() {
            velocity
        } else {
            Vec3::ZERO
        }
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
        let transform = match (scale_rotation(previous), scale_rotation(current)) {
            (Some((previous_scale, previous_rotation)), Some((scale, rotation)))
                if previous_scale.signum() == scale.signum() =>
            {
                Affine3A::from_scale_rotation_translation(
                    previous_scale.lerp(scale, s),
                    previous_rotation.slerp(rotation, s),
                    translation.into(),
                )
            }
            // A blend from a transform to its mirror would take the scale through 0. A transform
            // with no scale and rotation cannot blend either.
            _ => Affine3A::from_mat3_translation(current.matrix3.into(), translation.into()),
        };
        EmitterPose {
            transform,
            ..self.current
        }
    }
}

/// The scale and the rotation of a transform, when they give the transform again. A scale of 0
/// has no rotation, and a shear has no scale and rotation.
fn scale_rotation(transform: Affine3A) -> Option<(Vec3, Quat)> {
    if transform.matrix3.determinant() == 0.0 {
        return None;
    }
    let (scale, rotation, _) = transform.to_scale_rotation_translation();
    let again = Affine3A::from_scale_rotation_translation(scale, rotation, Vec3::ZERO).matrix3;
    let largest = [
        transform.matrix3.x_axis,
        transform.matrix3.y_axis,
        transform.matrix3.z_axis,
    ]
    .map(|axis| axis.abs().max_element())
    .into_iter()
    .fold(0.0, f32::max);
    again
        .abs_diff_eq(transform.matrix3, largest * ROUND_TRIP)
        .then_some((scale, rotation))
}

/// The error of a scale and a rotation that give the transform again, for each unit of its
/// largest value.
const ROUND_TRIP: f32 = 1e-4;
