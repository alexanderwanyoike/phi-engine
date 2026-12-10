use phi_core::Entity;

/// The position of a file mount in its original list of siblings.
pub(crate) struct AttachmentOrigin {
    pub parent: Option<Entity>,
    pub sibling_index: usize,
    pub implicit_offset: bool,
}
