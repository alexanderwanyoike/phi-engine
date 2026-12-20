use crate::{RenderError, Shared};

/// A copy of a texture in a buffer that the CPU can map.
pub(crate) struct Readback {
    buffer: wgpu::Buffer,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    padded_bytes_per_row: u32,
    bytes_per_pixel: u32,
}

impl Readback {
    const BYTES_PER_PIXEL: u32 = 4;

    /// Adds the copy of the whole texture to the encoder.
    pub(crate) fn copy(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
    ) -> Self {
        Self::copy_pixels(device, encoder, texture, Self::BYTES_PER_PIXEL)
    }

    /// Copies a render texture in its native RGBA format.
    pub(crate) fn copy_linear(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
    ) -> Result<Self, RenderError> {
        let bytes_per_pixel = match texture.format() {
            wgpu::TextureFormat::Rgba16Float => 8,
            wgpu::TextureFormat::Rgba8UnormSrgb => 4,
            format => return Err(RenderError::ReadbackFormat(format)),
        };
        Ok(Self::copy_pixels(device, encoder, texture, bytes_per_pixel))
    }

    /// Copies a texture in its own format, with the bytes of each pixel as they are.
    #[cfg(test)]
    pub(crate) fn copy_texels(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
    ) -> Self {
        let bytes_per_pixel = texture
            .format()
            .block_copy_size(None)
            .expect("a format with one copy size");
        Self::copy_pixels(device, encoder, texture, bytes_per_pixel)
    }

    fn copy_pixels(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
        bytes_per_pixel: u32,
    ) -> Self {
        let (width, height) = (texture.width(), texture.height());
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row = (width * bytes_per_pixel).div_ceil(align) * align;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_readback_staging"),
            size: u64::from(padded_bytes_per_row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        Self {
            buffer,
            format: texture.format(),
            width,
            height,
            padded_bytes_per_row,
            bytes_per_pixel,
        }
    }

    /// Maps the buffer, and gives `done` the RGBA pixels, row by row, when the GPU has done the
    /// copy. The device gives the result when a poll or a submit finds the copy done.
    pub(crate) fn read(
        self,
        done: impl FnOnce(Result<Vec<u8>, RenderError>) + wgpu::WasmNotSend + 'static,
    ) {
        let format = self.format;
        self.read_raw(move |result| done(result.and_then(|pixels| rgba_pixels(format, pixels))));
    }

    pub(crate) fn read_raw(
        self,
        done: impl FnOnce(Result<Vec<u8>, RenderError>) + wgpu::WasmNotSend + 'static,
    ) {
        let readback = Shared::new(self);
        let mapped = Shared::clone(&readback);
        readback
            .buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                done(
                    result
                        .map_err(|_| RenderError::ReadbackFailed)
                        .and_then(|()| mapped.pixels()),
                );
            });
    }

    /// The RGBA pixels, row by row, without the padding of the rows. The buffer must be mapped.
    fn pixels(&self) -> Result<Vec<u8>, RenderError> {
        let row_bytes = (self.width * self.bytes_per_pixel) as usize;
        let mapped = self.buffer.slice(..).get_mapped_range()?;
        let pixels = mapped
            .chunks(self.padded_bytes_per_row as usize)
            .take(self.height as usize)
            .flat_map(|row| &row[..row_bytes])
            .copied()
            .collect();
        drop(mapped);
        self.buffer.unmap();
        Ok(pixels)
    }
}

/// The pixels in RGBA order. A readback copies 4 bytes for each pixel, so a frame must have
/// 8-bit RGBA or BGRA pixels.
pub(crate) fn rgba_pixels(
    format: wgpu::TextureFormat,
    mut pixels: Vec<u8>,
) -> Result<Vec<u8>, RenderError> {
    use wgpu::TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba8Unorm, Rgba8UnormSrgb};
    match format {
        Rgba8Unorm | Rgba8UnormSrgb => Ok(pixels),
        Bgra8Unorm | Bgra8UnormSrgb => {
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
            Ok(pixels)
        }
        other => Err(RenderError::ReadbackFormat(other)),
    }
}

#[cfg(test)]
mod tests {
    use wgpu::TextureFormat;

    use super::rgba_pixels;
    use crate::RenderError;

    #[test]
    fn rgba_pixels_stay_as_they_are() {
        let pixels = rgba_pixels(TextureFormat::Rgba8UnormSrgb, vec![1, 2, 3, 4]).unwrap();

        assert_eq!(pixels, [1, 2, 3, 4]);
    }

    #[test]
    fn bgra_pixels_become_rgba_pixels() {
        let pixels =
            rgba_pixels(TextureFormat::Bgra8UnormSrgb, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();

        assert_eq!(pixels, [3, 2, 1, 4, 7, 6, 5, 8]);
    }

    #[test]
    fn a_format_without_8_bit_colour_channels_gives_an_error() {
        let result = rgba_pixels(TextureFormat::Rgba16Float, vec![0; 8]);

        assert!(matches!(
            result,
            Err(RenderError::ReadbackFormat(TextureFormat::Rgba16Float))
        ));
    }
}
