/// Where the main view reads the depth of its opaque scene for soft particles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SoftEdges {
    /// No depth, so all particles have hard edges.
    Off,
    /// Full reads the AO prepass depth in the 3D pass.
    InScenePass,
    /// Standard reads the frame depth in a soft pass after the 3D pass, because a pass cannot
    /// read its own depth target.
    SoftPass,
}
