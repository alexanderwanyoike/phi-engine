use crate::render_texture_targets::RenderTextureTargets;
use crate::texture_feedback::TextureFeedback;
use crate::TextureStore;

pub(crate) struct FrameTextures<'a> {
    pub(crate) images: &'a mut TextureStore,
    pub(crate) targets: &'a RenderTextureTargets,
    pub(crate) feedback: &'a mut TextureFeedback,
    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(crate) encoder: &'a mut wgpu::CommandEncoder,
}
