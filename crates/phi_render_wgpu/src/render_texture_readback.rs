use phi_core::{Color, Vec3};
use phi_render::{map_tone, srgb_byte};
use phi_scene::PostProcessSettings;

use crate::{png_file::png_file, RenderError, RenderedPng};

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

    pub(crate) fn into_png(self, post: &PostProcessSettings) -> Result<RenderedPng, RenderError> {
        let rgba = self
            .pixels
            .into_iter()
            .flat_map(|[r, g, b, a]| {
                let rgb = map_tone(Vec3::new(r, g, b) * post.exposure, post.tonemap);
                [
                    srgb_byte(rgb.x),
                    srgb_byte(rgb.y),
                    srgb_byte(rgb.z),
                    (a.clamp(0.0, 1.0) * 255.0).round() as u8,
                ]
            })
            .collect();
        let image = image::RgbaImage::from_raw(self.width, self.height, rgba)
            .ok_or(RenderError::ReadbackFailed)?;
        Ok(RenderedPng {
            width: self.width,
            height: self.height,
            bytes: png_file(&image)?,
        })
    }
}
