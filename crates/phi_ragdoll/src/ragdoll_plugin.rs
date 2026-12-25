use phi_core::{App, Plugin};

/// The project loader adds it after `AnimationPlugin`, so that its systems in `FixedUpdate` see
/// the clip pose of the same step.
pub struct RagdollPlugin;

impl Plugin for RagdollPlugin {
    fn name(&self) -> &'static str {
        "phi_ragdoll"
    }

    fn build(&self, _app: &mut App) {}
}
