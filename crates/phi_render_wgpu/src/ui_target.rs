use crate::ui_pass::UiSite;

/// The picture that the interface pass draws over, its size in physical pixels, its format and
/// the draw site that has the pipelines of that format.
pub(crate) struct UiTarget<'a> {
    pub(crate) view: &'a wgpu::TextureView,
    pub(crate) size: (u32, u32),
    pub(crate) site: UiSite,
    pub(crate) format: wgpu::TextureFormat,
}
