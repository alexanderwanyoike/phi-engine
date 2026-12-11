use std::ops::{Add, Mul};

use phi_core::{normalized_rotation, Quat, Vec3, Vec4};
use phi_scene::{Interpolation, Keyframes};

use crate::{
    key_span::{key_value, KeySpan},
    SamplingError,
};

/// Samples a translation or scale track, with times clamped to its end keys.
///
/// # Errors
/// Returns an error for invalid key counts, an invalid interval, a nonfinite time
/// or a nonfinite result. The loader supplies finite, strictly increasing key times.
pub fn sample_vec3(keys: &Keyframes<Vec3>, time: f32) -> Result<Vec3, SamplingError> {
    let value = match KeySpan::at(keys, time)? {
        KeySpan::Key(index) => key_value(keys, index),
        KeySpan::Between {
            first,
            second,
            fraction,
            seconds,
        } => {
            if keys.interpolation == Interpolation::CubicSpline {
                hermite(
                    key_value(keys, first),
                    keys.values[first * 3 + 2],
                    key_value(keys, second),
                    keys.values[second * 3],
                    fraction,
                    seconds,
                )
            } else {
                key_value(keys, first).lerp(key_value(keys, second), fraction)
            }
        }
    };
    value
        .is_finite()
        .then_some(value)
        .ok_or(SamplingError::NonfiniteVector)
}

/// Samples a rotation track. Linear interpolation uses the shortest arc;
/// cubic interpolation uses quaternion components and normalizes the result.
///
/// # Errors
/// Returns an error for invalid key counts, an invalid interval, a nonfinite time
/// or a rotation that cannot be normalized.
pub fn sample_rotation(keys: &Keyframes<Quat>, time: f32) -> Result<Quat, SamplingError> {
    match KeySpan::at(keys, time)? {
        KeySpan::Key(index) => unit_rotation(key_value(keys, index)),
        KeySpan::Between {
            first,
            second,
            fraction,
            seconds,
        } => {
            if keys.interpolation == Interpolation::CubicSpline {
                let vector = |rotation: Quat| Vec4::from_array(rotation.to_array());
                unit_rotation(Quat::from_vec4(hermite(
                    vector(key_value(keys, first)),
                    vector(keys.values[first * 3 + 2]),
                    vector(key_value(keys, second)),
                    vector(keys.values[second * 3]),
                    fraction,
                    seconds,
                )))
            } else {
                let a = unit_rotation(key_value(keys, first))?;
                let b = unit_rotation(key_value(keys, second))?;
                unit_rotation(a.slerp(b, fraction))
            }
        }
    }
}

fn unit_rotation(value: Quat) -> Result<Quat, SamplingError> {
    normalized_rotation(value).ok_or(SamplingError::InvalidRotation)
}

// Bevy 0.20.0 cubic_spline_interpolation (MIT or Apache-2.0).
// Scale tangents by the interval because glTF stores derivatives per second.
fn hermite<T>(v0: T, out0: T, v1: T, in1: T, t: f32, seconds: f32) -> T
where
    T: Mul<f32, Output = T> + Add<Output = T>,
{
    let t2 = t * t;
    let t3 = t2 * t;
    v0 * (2.0 * t3 - 3.0 * t2 + 1.0)
        + out0 * ((t3 - 2.0 * t2 + t) * seconds)
        + v1 * (-2.0 * t3 + 3.0 * t2)
        + in1 * ((t3 - t2) * seconds)
}
