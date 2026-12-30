use phi_core::Vec3;

/// Where a pinned particle of cloth goes in this step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClothPin {
    /// The particle moves in a line to this world position over the step.
    Target(Vec3),
}
