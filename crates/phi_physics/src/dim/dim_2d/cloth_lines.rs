use phi_core::World;
use phi_scene::DebugLines;

/// 2D has no cloth, as `cloth_sync` of 2D says.
pub(crate) fn add_cloth_lines(_world: &World, _lines: &mut DebugLines) {}
