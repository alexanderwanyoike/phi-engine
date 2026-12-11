//! The scenes of the frame time bench. The test `frame_time_scenes` also uses this module, so
//! it does not depend on the other test modules.

use phi_core::{App, World};

/// A scene of the bench, with a name for the report.
pub struct BenchScene {
    pub name: &'static str,
    pub app: fn() -> App,
}

/// The scenes in the order of the report.
pub fn scenes() -> Vec<BenchScene> {
    Vec::new()
}

/// A checksum of all 2D and 3D transforms, in the order of the entity index.
pub fn transform_checksum(_world: &World) -> u64 {
    0
}
