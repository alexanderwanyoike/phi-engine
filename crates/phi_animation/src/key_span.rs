use phi_scene::{Interpolation, Keyframes};

use crate::SamplingError;

pub(crate) enum KeySpan {
    Key(usize),
    Between {
        first: usize,
        second: usize,
        fraction: f32,
        seconds: f32,
    },
}

impl KeySpan {
    pub(crate) fn at<T>(keys: &Keyframes<T>, time: f32) -> Result<Self, SamplingError> {
        let count = keys.times.len();
        let cubic = keys.interpolation == Interpolation::CubicSpline;
        let stride = if cubic { 3 } else { 1 };
        if count == 0
            || (cubic && count < 2)
            || count.checked_mul(stride) != Some(keys.values.len())
        {
            return Err(SamplingError::InvalidKeys);
        }
        if !time.is_finite() {
            return Err(SamplingError::InvalidTime);
        }
        let upper = keys.times.partition_point(|&key| key <= time);
        if upper == 0 {
            return Ok(Self::Key(0));
        }
        let lower = upper - 1;
        if upper == count || keys.times[lower] == time || keys.interpolation == Interpolation::Step
        {
            return Ok(Self::Key(lower));
        }
        let seconds = keys.times[upper] - keys.times[lower];
        if !seconds.is_finite() || seconds <= 0.0 {
            return Err(SamplingError::InvalidKeys);
        }
        let fraction = (time - keys.times[lower]) / seconds;
        if !(0.0..=1.0).contains(&fraction) {
            return Err(SamplingError::InvalidKeys);
        }
        Ok(Self::Between {
            first: lower,
            second: upper,
            fraction,
            seconds,
        })
    }
}

pub(crate) fn key_value<T: Copy>(keys: &Keyframes<T>, index: usize) -> T {
    let index = if keys.interpolation == Interpolation::CubicSpline {
        index * 3 + 1
    } else {
        index
    };
    keys.values[index]
}
