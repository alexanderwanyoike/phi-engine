use phi_core::{App, Stage, World};

use crate::DebugLines;

/// Collects debug geometry from the current world.
pub struct DebugLineSource(fn(&World) -> Option<DebugLines>);

impl DebugLineSource {
    /// Calls `collect` in each frame. It gives no value when its debug view is off.
    pub fn add(app: &mut App, collect: fn(&World) -> Option<DebugLines>) {
        app.insert_resource(Self(collect))
            .add_system(Stage::PostUpdate, Self::refresh);
    }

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
