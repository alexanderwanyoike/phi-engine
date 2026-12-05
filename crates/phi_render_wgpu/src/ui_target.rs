/// The picture that the interface pass draws over, and its size in physical pixels.
pub(crate) struct UiTarget<'a> {
    pub(crate) view: &'a wgpu::TextureView,
    pub(crate) size: (u32, u32),
}
