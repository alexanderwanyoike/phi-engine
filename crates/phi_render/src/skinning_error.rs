use thiserror::Error;

/// A mesh or frame does not supply the data necessary to skin its vertices.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SkinningError {
    #[error("skin attributes are missing or do not match the vertex count")]
    InvalidAttributes,
    #[error("skin has {count} joint matrices, expected 1 to {limit}")]
    InvalidJointCount { count: u32, limit: usize },
    #[error("skin joint index {index} is outside the {count} joint matrices")]
    InvalidJointIndex { index: u16, count: usize },
    #[error("skin range at {first_joint} with {joint_count} joints is outside the frame")]
    InvalidRange { first_joint: u32, joint_count: u32 },
}
