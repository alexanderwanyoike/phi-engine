use std::collections::BTreeMap;

use phi_core::Transform3D;

use crate::wire_transforms::WireTransform3D;

pub(crate) const LOCAL_GLOBAL: &str = "__phiLocalTransform";

/// The local 3D transforms that the scripts read on demand in a phase, by script ID (ADR 0018).
#[derive(Default)]
pub(crate) struct LocalReads(BTreeMap<i64, Transform3D>);

impl LocalReads {
    pub(crate) fn insert(&mut self, id: i64, transform: Transform3D) {
        self.0.insert(id, transform);
    }

    /// The IDs for the step data, in order.
    pub(crate) fn ids(&self) -> Vec<i64> {
        self.0.keys().copied().collect()
    }

    pub(crate) fn read(&self, id: i64) -> Option<WireTransform3D> {
        self.0.get(&id).map(WireTransform3D::from)
    }
}
