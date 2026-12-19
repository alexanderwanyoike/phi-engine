use std::fmt::Display;

use phi_core::Vec3;

use super::EffectFieldError;

pub(crate) type Checked = Result<(), EffectFieldError>;

pub(crate) fn field(path: &str, name: &str) -> String {
    format!("{path}.{name}")
}

pub(crate) fn item(path: &str, index: usize) -> String {
    format!("{path}[{index}]")
}

pub(crate) fn between<T: PartialOrd + Display>(path: &str, value: T, min: T, max: T) -> Checked {
    if value < min || value > max {
        return Err(EffectFieldError::new(
            path,
            format!("needs a value from {min} to {max}. It got {value}."),
        ));
    }
    Ok(())
}

pub(crate) fn at_least<T: PartialOrd + Display>(path: &str, value: T, min: T) -> Checked {
    if value < min {
        return Err(EffectFieldError::new(
            path,
            format!("needs a value of {min} or more. It got {value}."),
        ));
    }
    Ok(())
}

pub(crate) fn at_most<T: PartialOrd + Display>(path: &str, value: T, max: T) -> Checked {
    if value > max {
        return Err(EffectFieldError::new(
            path,
            format!("needs a value of {max} or less. It got {value}."),
        ));
    }
    Ok(())
}

pub(crate) fn more_than(path: &str, value: f32, min: f32) -> Checked {
    if value <= min {
        return Err(EffectFieldError::new(
            path,
            format!("needs a value more than {min}. It got {value}."),
        ));
    }
    Ok(())
}

pub(crate) fn not_zero(path: &str, value: Vec3) -> Checked {
    if value == Vec3::ZERO {
        return Err(EffectFieldError::new(
            path,
            "needs a vector that is not zero.",
        ));
    }
    Ok(())
}

/// Checks that there is a key and that each `t` is from 0 to 1, in order.
pub(crate) fn key_times(
    path: &str,
    times: impl ExactSizeIterator<Item = f32>,
    key_path: impl Fn(usize) -> String,
) -> Checked {
    if times.len() == 0 {
        return Err(EffectFieldError::new(path, "needs 1 key or more."));
    }
    let mut before = 0.0;
    for (index, time) in times.enumerate() {
        if !(0.0..=1.0).contains(&time) {
            return Err(EffectFieldError::new(
                key_path(index),
                format!("needs a t from 0 to 1. It got {time}."),
            ));
        }
        if time < before {
            return Err(EffectFieldError::new(
                key_path(index),
                format!("needs keys in the order of t. It got {time} after {before}."),
            ));
        }
        before = time;
    }
    Ok(())
}
