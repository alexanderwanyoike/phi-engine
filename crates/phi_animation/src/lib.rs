//! Fixed-step skeletal animation.

mod key_span;
mod sampling;
mod sampling_error;

pub use sampling::{sample_rotation, sample_vec3};
pub use sampling_error::SamplingError;
