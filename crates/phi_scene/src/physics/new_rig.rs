/// Marks the root of a model whose rig has new parts. `phi_ragdoll` removes it when it has found
/// the parts that overlap in the rest pose, so a step with no new rig does no work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewRig;
