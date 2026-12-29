use phi_core::{App, Plugin, Stage};
use phi_scene::RagdollsEnabled;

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
            .add_system(Stage::FixedUpdate, except_rest_pairs);
    }
}
