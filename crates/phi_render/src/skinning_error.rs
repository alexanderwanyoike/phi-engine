use std::collections::HashSet;

use phi_scene::MeshSource3D;
use thiserror::Error;

/// A mesh or frame does not supply the data necessary to skin its vertices.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq, Hash)]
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

/// Records skin draw failures so they do not give a warning each frame.
#[derive(Debug, Default)]
pub struct SkinningWarnings(HashSet<(MeshSource3D, SkinningError)>);

impl SkinningWarnings {
    /// Gives one warning for each mesh and error.
    pub fn warn_once(&mut self, mesh: MeshSource3D, error: SkinningError) {
        if self.0.insert((mesh, error)) {
            tracing::warn!(?mesh, %error, "Skip skin");
        }
    }
}
