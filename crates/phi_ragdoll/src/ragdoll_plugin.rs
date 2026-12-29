use phi_core::{App, Plugin, Stage};
use phi_scene::RagdollsEnabled;

use crate::blend_back::blend_back;
use crate::blend_picture::smooth_first_blend_step;
use crate::physics_pose::keep_physics_poses;
use crate::powered_drive::drive_powered_parts;
use crate::rest_pairs::except_rest_pairs;

/// The project loader adds it after `AnimationPlugin`, because the clip pose comes at the end of
/// `FixedUpdate` (ADR 0025), and the systems of this plugin there must see the clip pose of the
/// same step.
pub struct RagdollPlugin;

impl Plugin for RagdollPlugin {
    fn name(&self) -> &'static str {
        "phi_ragdoll"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(RagdollsEnabled)
            .add_system(Stage::FixedUpdate, except_rest_pairs)
            .add_system(Stage::FixedUpdate, blend_back)
            .add_system(Stage::FixedUpdate, drive_powered_parts)
            .add_system(Stage::FixedPostUpdate, keep_physics_poses)
            .add_system(Stage::FixedPostUpdate, smooth_first_blend_step);
    }
}
