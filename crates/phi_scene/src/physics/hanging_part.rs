/// A rig part whose chain hangs below its joint in the rest pose of the model, such as a leg. Its
/// drive does not hold the weight of the chain. `phi_ragdoll` writes it once for each new rig.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HangingPart;
