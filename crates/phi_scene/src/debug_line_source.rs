use phi_core::{App, Stage, World};

use crate::DebugLines;

type CollectLines = fn(&World) -> Option<DebugLines>;

/// Collects debug geometry from the current world, with one function of each plugin.
#[derive(Default)]
pub struct DebugLineSource(Vec<CollectLines>);

impl DebugLineSource {
    /// Calls `collect` in each frame. It gives no value when its debug view is off.
    pub fn add(app: &mut App, collect: CollectLines) {
        if app.world.get_resource::<Self>().is_none() {
            app.add_system(Stage::PostUpdate, Self::refresh);
        }
        app.world.resource_or_default::<Self>().0.push(collect);
    }

    /// Keeps the debug lines current for a frame or capture.
    pub fn refresh(world: &mut World) {
        let Some(source) = world.get_resource::<Self>() else {
            return;
        };
        let lines = source
            .0
            .iter()
            .filter_map(|collect| collect(world))
            .reduce(DebugLines::join);
        if let Some(lines) = lines {
            world.insert_resource(lines);
        } else {
            world.remove_resource::<DebugLines>();
        }
    }
}
