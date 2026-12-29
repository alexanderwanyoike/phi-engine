/// Present when the project turns on the ragdoll plugin. The checks of a physics rig read it,
/// because `phi_scene` cannot depend on `phi_ragdoll` (ADR 0025).
#[derive(Debug, Clone, Copy, Default)]
pub struct RagdollsEnabled;
