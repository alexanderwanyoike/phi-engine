use phi_core::{App, Plugin};
use phi_scene::RagdollsEnabled;

/// The project loader adds it after `AnimationPlugin`, because ADR 0025 moves the clip pose to
/// the end of `FixedUpdate`, and the systems of this plugin there must see the clip pose of the
/// same step.
pub struct RagdollPlugin;

impl Plugin for RagdollPlugin {
    fn name(&self) -> &'static str {
        "phi_ragdoll"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(RagdollsEnabled);
    }
}
