use phi_core::Color;

use crate::RenderError;

/// Linear RGBA pixels of a render texture, from the top row down.
#[derive(Debug)]
pub struct RenderTextureReadback {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[f32; 4]>,
}

impl RenderTextureReadback {
    pub(crate) fn from_bytes(texture: &wgpu::Texture, bytes: &[u8]) -> Result<Self, RenderError> {
        let pixels = match texture.format() {
            wgpu::TextureFormat::Rgba16Float => bytes
                .as_chunks::<8>()
                .0
                .iter()
                .map(|pixel| {
                    std::array::from_fn(|index| {
                        half::f16::from_le_bytes([pixel[index * 2], pixel[index * 2 + 1]]).to_f32()
                    })
                })
                .collect(),
            wgpu::TextureFormat::Rgba8UnormSrgb => bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|pixel| {
                    let [r, g, b, a] = pixel.map(|value| f32::from(value) / 255.0);
                    Color::from_srgba(r, g, b, a).to_array()
                })
                .collect(),
            other => return Err(RenderError::ReadbackFormat(other)),
        };
        Ok(Self {
            width: texture.width(),
            height: texture.height(),
            pixels,
        })
    }
}
