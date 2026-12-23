use super::dimension::DimensionParts;
use crate::{EntityNode, PrefabInstanceNode};

/// The physics parts that an entity of a file has after the load.
pub(crate) struct NodeParts<'a> {
    pub entity: &'a EntityNode,
    transform_2d: bool,
    transform_3d: bool,
}

impl<'a> NodeParts<'a> {
    pub(crate) fn new(entity: &'a EntityNode) -> Self {
        Self {
            entity,
            transform_2d: entity.transform2d.is_some(),
            transform_3d: entity.transform3d.is_some() || entity.bone_attachment.is_some(),
        }
    }

    /// The root of a prefab. The placement can add a transform.
    pub(crate) fn placed(root: &'a EntityNode, instance: &PrefabInstanceNode) -> Self {
        let parts = Self::new(root);
        Self {
            transform_2d: parts.transform_2d
                || instance.transform2d.is_some_and(|patch| !patch.is_empty()),
            transform_3d: parts.transform_3d
                || instance.transform3d.is_some_and(|patch| !patch.is_empty()),
            ..parts
        }
    }
}

impl DimensionParts for NodeParts<'_> {
    fn has_collider_2d(&self) -> bool {
        self.entity.collider2d.is_some()
    }

    fn has_collider_3d(&self) -> bool {
        self.entity.collider3d.is_some()
    }

    fn has_transform_2d(&self) -> bool {
        self.transform_2d
    }

    fn has_transform_3d(&self) -> bool {
        self.transform_3d
    }

    fn has_body(&self) -> bool {
        self.entity.body.is_some() || self.entity.character_body.is_some()
    }
}
