use phi_render::FrameDesc;
use phi_scene::{ImageFilter, TextureLink};
use phi_ui::UiGraphic;

use crate::frame_textures::FrameTextures;
use crate::texture_2d_bindings::Texture2DBindings;
use crate::tonemap_bindings::TonemapBindings;
use crate::RenderError;

/// The bind groups of the interface images and of the tone map. The pipelines of all target
/// formats use them, so each image of a frame gets one bind group.
pub(crate) struct UiImages {
    bindings: Texture2DBindings,
    tone: wgpu::BindGroup,
    tone_layout: wgpu::BindGroupLayout,
}

impl UiImages {
    pub(crate) fn new(device: &wgpu::Device, tonemap: &TonemapBindings) -> Self {
        Self {
            bindings: Texture2DBindings::new(device),
            tone: tonemap.group.clone(),
            tone_layout: tonemap.layout.clone(),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
    ) -> Result<(), RenderError> {
        let keys = || {
            frame
                .ui
                .layers()
                .flat_map(|(layer, _)| &layer.graphics)
                .filter_map(|graphic| match graphic {
                    UiGraphic::Image(image) => Some((image.source, ImageFilter::Smooth)),
                    UiGraphic::Shape(_) => None,
                })
        };
        self.bindings.prepare(device, queue, frame, textures, keys)
    }

    pub(crate) fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.bindings.layout
    }

    pub(crate) fn tone_layout(&self) -> &wgpu::BindGroupLayout {
        &self.tone_layout
    }

    pub(crate) fn tone(&self) -> &wgpu::BindGroup {
        &self.tone
    }

    pub(crate) fn group(&self, link: TextureLink) -> Option<&wgpu::BindGroup> {
        self.bindings.get(link, ImageFilter::Smooth)
    }
}
