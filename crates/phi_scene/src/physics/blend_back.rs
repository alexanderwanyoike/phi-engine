use phi_core::Transform3D;

/// A started part that goes back to its clip. Its body is kinematic, and `phi_ragdoll` writes its
/// pose in each fixed step until the blend ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendBack {
    /// In seconds.
    pub duration: f32,
    pub elapsed: f32,
    pub from: BlendFrom,
}

impl BlendBack {
    pub fn remaining(&self) -> f32 {
        self.duration - self.elapsed
    }
}

/// The pose that a blend starts at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlendFrom {
    /// The pose of the last physics step, because the part was limp.
    Physics,
    /// The pose at the first step of the blend, because a stop made a running blend shorter.
    Now,
    /// The pose that the first step of the blend kept. It is in the space of the part above, or of
    /// the parent bone for a part with no part above.
    Kept(Transform3D),
}
