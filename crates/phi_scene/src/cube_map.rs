use phi_asset::AssetPath;

/// A prefiltered sky light cube from a KTX2 file, with `Rgba16Float` texels.
#[derive(Debug, Clone, PartialEq)]
pub struct CubeMap {
    path: AssetPath,
    size: u32,
    levels: Vec<Vec<u8>>,
}

impl CubeMap {
    pub(crate) fn new(path: AssetPath, size: u32, levels: Vec<Vec<u8>>) -> Self {
        Self { path, size, levels }
    }

    /// The KTX2 file of the cube.
    pub fn path(&self) -> &AssetPath {
        &self.path
    }

    /// The width and height of each face of the largest level.
    pub fn size(&self) -> u32 {
        self.size
    }

    /// The bytes of each mip level, from the largest. A level holds the six faces from +X to -Z.
    pub fn levels(&self) -> &[Vec<u8>] {
        &self.levels
    }
}
