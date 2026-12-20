//! Fixed-step skeletal animation.

mod key_span;
mod sampling;
mod sampling_error;

pub use sampling::{sample_rotation, sample_vec3};
pub use sampling_error::SamplingError;

mod clock;
mod marker_pass;
mod plugin;
mod pose_blend;
mod pose_error;
mod poses;

pub use plugin::AnimationPlugin;
pub use pose_error::PoseError;
pub use poses::{write_pose_for, write_poses};
