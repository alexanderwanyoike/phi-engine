/// Which transform of the child stays the same when its parent changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepTransform {
    /// The local transform stays, so the world transform follows the new parent.
    Local,
}
