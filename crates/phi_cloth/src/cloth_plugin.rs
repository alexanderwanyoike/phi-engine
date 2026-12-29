use phi_core::{App, Plugin};

/// The project loader adds it after `RagdollPlugin`, so that its systems in `FixedUpdate` see the
/// clip pose and the ragdoll targets of the same step (ADR 0026).
pub struct ClothPlugin;

impl Plugin for ClothPlugin {
    fn name(&self) -> &'static str {
        "phi_cloth"
    }

    fn build(&self, _app: &mut App) {}
}
