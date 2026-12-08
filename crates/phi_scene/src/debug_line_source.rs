use phi_core::World;

use crate::DebugLines;

/// Collects debug geometry from the current world.
pub struct DebugLineSource(pub fn(&World) -> Option<DebugLines>);

impl DebugLineSource {
    /// Keeps the debug lines current for a frame or capture.
    pub fn refresh(world: &mut World) {
        let Some(source) = world.get_resource::<Self>() else {
            return;
        };
        if let Some(lines) = (source.0)(world) {
            world.insert_resource(lines);
        } else {
            world.remove_resource::<DebugLines>();
        }
    }
}
