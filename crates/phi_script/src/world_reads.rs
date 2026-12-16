use std::collections::HashMap;

use crate::wire_transforms::WorldPose;

pub(crate) const WORLD_GLOBAL: &str = "__phiWorldTransform";

#[derive(Default)]
pub(crate) struct WorldReads {
    pub children: HashMap<i64, WorldPose>,
    // A parent can still read a detached child in onDestroy before the SDK clears its links.
    pub retiring: HashMap<i64, WorldPose>,
}

impl WorldReads {
    pub fn read(&self, id: i64) -> Option<&WorldPose> {
        self.children.get(&id).or_else(|| self.retiring.get(&id))
    }
}
