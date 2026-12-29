use phi_core::{Color, World};
use phi_scene::DebugLines;

/// The 2D physics makes no joints yet (docs/ARCHITECTURE.md, "Joints").
pub(crate) fn add_joint_lines(_world: &World, _lines: &mut DebugLines, _color: Color) {}
