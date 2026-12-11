/// A stable ID for a node's names from the root of its glTF scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BonePathId(u128);

impl BonePathId {
    /// Hashes the name path independently of the model file and node indices.
    pub fn from_names(names: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        // Bevy 0.20.0 AnimationTargetId uses a namespace and length-prefixed
        // names (MIT or Apache-2.0). Fixed-width lengths make this ID platform independent.
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"phi.animation-target.v1");
        for name in names {
            let bytes = name.as_ref().as_bytes();
            hasher.update(&(bytes.len() as u64).to_le_bytes());
            hasher.update(bytes);
        }
        let mut hash = [0; 16];
        hasher.finalize_xof().fill(&mut hash);
        Self(u128::from_le_bytes(hash))
    }
}

impl std::fmt::Display for BonePathId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:032x}", self.0)
    }
}
