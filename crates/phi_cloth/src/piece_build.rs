use phi_core::Vec3;

/// What the entry of a piece was built from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PieceBuild {
    pub build: u64,
    /// The numbers of the piece in `RigCloth` at the build.
    pub tune: u64,
    pub restart: u64,
    /// The world scale of the anchor at the build, which gives the rest lengths.
    pub scale: Vec3,
}
