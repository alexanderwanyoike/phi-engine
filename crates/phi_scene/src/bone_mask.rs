use std::collections::BTreeSet;

use crate::BonePathId;

/// The bones that an animation layer moves: each named node and all the nodes below it that
/// the same animator moves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BoneMask(BTreeSet<BonePathId>);

impl BoneMask {
    pub(crate) fn new(paths: BTreeSet<BonePathId>) -> Self {
        Self(paths)
    }

    pub fn contains(&self, path: BonePathId) -> bool {
        self.0.contains(&path)
    }
}
