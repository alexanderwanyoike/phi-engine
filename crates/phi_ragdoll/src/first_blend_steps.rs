use phi_core::{Entity, Transform3D};

/// The parts with no part above them that took their kept pose from physics in this fixed step,
/// with that world pose. The picture of their first blend step needs it after the physics step.
#[derive(Debug, Default)]
pub(crate) struct FirstBlendSteps(pub Vec<(Entity, Transform3D)>);
