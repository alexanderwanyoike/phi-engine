use std::{collections::BTreeMap, sync::Arc};

use phi_asset::{Assets, Handle};
use phi_render::SpriteDesc;
use phi_scene::{Image, ImageRegion};
use tiny_skia::{Pixmap, PremultipliedColorU8};

use crate::CpuRenderError;

#[derive(Default)]
pub(crate) struct CpuImages {
    images: BTreeMap<Handle<Image>, CpuImage>,
}

struct CpuImage {
    image: Arc<Image>,
    version: u32,
    mips: Arc<[Vec<u8>]>,
    regions: BTreeMap<(u32, u32, u32, u32), Pixmap>,
}

impl CpuImages {
    pub fn prepare(&mut self, assets: &Assets<Image>) {
        self.images.retain(|handle, cached| {
            assets.version(*handle) == Some(cached.version)
                && assets
                    .get(*handle)
                    .is_some_and(|image| Arc::ptr_eq(image, &cached.image))
        });
    }

    pub fn region(
        &mut self,
        assets: &Assets<Image>,
        sprite: &SpriteDesc,
    ) -> Result<Option<&Pixmap>, CpuRenderError> {
        let Some(handle) = sprite.image else {
            return Ok(None);
        };
        let (Some(image), Some(version)) = (assets.get(handle), assets.version(handle)) else {
            return Ok(None);
        };
        let Some(region) = sprite.pixel_region(image) else {
            return Ok(None);
        };
        let cache = match self.images.entry(handle) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let mips = image.mips().map_err(|error| CpuRenderError::AssetImage {
                    handle,
                    cause: error.to_string(),
                })?;
                entry.insert(CpuImage {
                    image: image.clone(),
                    version,
                    mips,
                    regions: BTreeMap::new(),
                })
            }
        };
        let key = (region.x, region.y, region.width, region.height);
        let pixmap = match cache.regions.entry(key) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(linear_region(&cache.mips[0], image.width(), region)?)
            }
        };
        Ok(Some(pixmap))
    }
}

fn linear_region(
    rgba: &[u8],
    image_width: u32,
    region: ImageRegion,
) -> Result<Pixmap, CpuRenderError> {
    let ImageRegion {
        x,
        y,
        width,
        height,
    } = region;
    let mut pixmap =
        Pixmap::new(width, height).ok_or(CpuRenderError::TargetSize { width, height })?;
    let linear: [f32; 256] = std::array::from_fn(|i| {
        let s = i as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    });
    for (index, pixel) in pixmap.pixels_mut().iter_mut().enumerate() {
        let row = index / width as usize + y as usize;
        let col = index % width as usize + x as usize;
        let offset = (row * image_width as usize + col) * 4;
        let alpha = rgba[offset + 3];
        let channel = |offset| (linear[rgba[offset] as usize] * f32::from(alpha)).round() as u8;
        *pixel = PremultipliedColorU8::from_rgba(
            channel(offset),
            channel(offset + 1),
            channel(offset + 2),
            alpha,
        )
        .expect("linear channels are premultiplied");
    }
    Ok(pixmap)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::{App, Color, Transform2D};
    use phi_scene::{ImageFilter, ScenePlugin, Shape2D};

    #[test]
    fn only_regions_used_in_the_current_or_previous_frame_are_cached() {
        let path = "assets/images/sheet.png";
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(&[255; 32], 8, 1, ExtendedColorType::Rgba8)
            .unwrap();
        let reader = MemoryReader::default();
        reader.insert(path, png).unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(ScenePlugin);
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let handle = server.load::<Image>(path).unwrap();
        server.hold([AssetPath::new(path).unwrap()]);
        server.complete_held().unwrap();
        let assets = server.assets::<Image>();
        let mut images = CpuImages::default();
        for x in 0..8 {
            images.prepare(&assets);
            let sprite = SpriteDesc {
                transform: Transform2D::default(),
                shape: Shape2D::Quad,
                color: Color::WHITE,
                emissive: 1.0,
                image: Some(handle),
                region: Some(ImageRegion {
                    x,
                    y: 0,
                    width: 1,
                    height: 1,
                }),
                filter: ImageFilter::Smooth,
            };
            assert!(images.region(&assets, &sprite).unwrap().is_some());
            assert!(images.images[&handle].regions.len() <= 2);
        }
    }
}
