/// Which transform of the child stays the same when its parent changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepTransform {
    /// The local transform stays, so the world transform follows the new parent.
    Local,
    /// The world transform stays, so the local transform changes. This is Bevy's
    /// `set_parent_in_place` (see the credit in `world_transform.rs`). A local transform cannot
    /// hold a shear. Thus a rotated child under a parent with a non-uniform scale can change its
    /// shape and its area, not only lose the shear. The mirrors stay on their axes.
    World,
}
