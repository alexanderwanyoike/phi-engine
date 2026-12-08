use std::collections::BTreeMap;
use std::sync::Arc;

use phi_asset::{Assets, Handle};
use phi_scene::Image;

use crate::{ImageColorSpace, ImageTexture, RenderError};

type TextureKey = (Handle<Image>, ImageColorSpace);

/// Each renderer owns one store. A GPU copy belongs to the current image data and its version.
#[derive(Default)]
pub struct TextureStore {
    textures: BTreeMap<TextureKey, ImageTexture>,
}

impl TextureStore {
    /// Prepare the default color use of all loaded images. Other uses can request a linear copy.
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        images: &Assets<Image>,
    ) -> Result<(), RenderError> {
        self.textures.retain(|(handle, _), texture| {
            images.version(*handle) == Some(texture.version)
                && images
                    .get(*handle)
                    .is_some_and(|image| Arc::ptr_eq(image, &texture.image))
        });
        for (handle, _, _) in images.iter() {
            self.upload(device, queue, images, handle, ImageColorSpace::Srgb)?;
        }
        Ok(())
    }

    pub fn get(&self, handle: Handle<Image>, color: ImageColorSpace) -> Option<&ImageTexture> {
        self.textures.get(&(handle, color))
    }

    pub fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        images: &Assets<Image>,
        handle: Handle<Image>,
        color: ImageColorSpace,
    ) -> Result<Option<&ImageTexture>, RenderError> {
        let (Some(version), Some(image)) = (images.version(handle), images.get(handle)) else {
            return Ok(None);
        };
        if !self
            .get(handle, color)
            .is_some_and(|texture| texture.version == version && Arc::ptr_eq(&texture.image, image))
        {
            let limit = device.limits().max_texture_dimension_2d;
            let first_mip = first_fitting_mip(image.width(), image.height(), limit);
            if first_mip > 0
                && !self.textures.iter().any(|((old_handle, _), texture)| {
                    *old_handle == handle
                        && texture.version == version
                        && Arc::ptr_eq(&texture.image, image)
                })
            {
                tracing::warn!(
                    ?handle,
                    width = image.width(),
                    height = image.height(),
                    limit,
                    first_mip,
                    "image exceeds the GPU texture size limit"
                );
            }
            let texture =
                ImageTexture::upload(device, queue, image.clone(), version, color, first_mip)
                    .map_err(|source| RenderError::AssetImage {
                        handle: handle.id(),
                        source,
                    })?;
            self.textures.insert((handle, color), texture);
        }
        Ok(self.get(handle, color))
    }
}

fn first_fitting_mip(mut width: u32, mut height: u32, limit: u32) -> u32 {
    let mut mip = 0;
    while width > limit || height > limit {
        width = (width / 2).max(1);
        height = (height / 2).max(1);
        mip += 1;
    }
    mip
}

#[cfg(test)]
mod tests {
    use super::first_fitting_mip;

    #[test]
    fn picks_the_first_mip_that_fits_both_dimensions() {
        assert_eq!(first_fitting_mip(4097, 2048, 2048), 1);
        assert_eq!(first_fitting_mip(2048, 2048, 2048), 0);
        assert_eq!(first_fitting_mip(1, 8192, 2048), 2);
    }
}
