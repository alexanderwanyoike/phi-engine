use std::collections::HashMap;

use phi_scene::RenderTextureId;

struct TextureCopy {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    used: bool,
}

impl TextureCopy {
    fn new(device: &wgpu::Device, source: &wgpu::Texture) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_vertex_render_texture_copy"),
            size: source.size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: source.format(),
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            used: false,
        }
    }
}

/// Keep vertex inputs stable when cameras write their targets after the shadow pass.
#[derive(Default)]
pub(super) struct VertexTextureCopies {
    copies: HashMap<RenderTextureId, TextureCopy>,
}

impl VertexTextureCopies {
    pub(super) fn begin_frame(&mut self) {
        for copy in self.copies.values_mut() {
            copy.used = false;
        }
    }

    pub(super) fn sample(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        id: RenderTextureId,
        source: &wgpu::Texture,
    ) -> wgpu::TextureView {
        let copy = self
            .copies
            .entry(id)
            .or_insert_with(|| TextureCopy::new(device, source));
        if copy.texture.size() != source.size() || copy.texture.format() != source.format() {
            *copy = TextureCopy::new(device, source);
        }
        if !copy.used {
            encoder.copy_texture_to_texture(
                source.as_image_copy(),
                copy.texture.as_image_copy(),
                source.size(),
            );
            copy.used = true;
        }
        copy.view.clone()
    }

    pub(super) fn retain_used(&mut self) {
        self.copies.retain(|_, copy| copy.used);
    }

    pub(super) fn clear(&mut self) {
        self.copies.clear();
    }
}
