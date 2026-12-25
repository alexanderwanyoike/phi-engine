use std::{collections::BTreeMap, sync::Arc};

use phi_asset::{Assets, Handle};
use phi_render::SpriteDesc;
use phi_scene::{Image, ImageRegion};

use crate::{linear_region::LinearRegion, CpuRenderError};

#[derive(Default)]
pub(crate) struct CpuImages {
    images: BTreeMap<Handle<Image>, CpuImage>,
}

struct CpuImage {
    image: Arc<Image>,
    version: u32,
    mips: Arc<[Vec<u8>]>,
    regions: BTreeMap<(u32, u32, u32, u32), CachedRegion>,
}

struct CachedRegion {
    pixels: LinearRegion,
    used: bool,
}

impl CpuImages {
    pub fn prepare(&mut self, assets: &Assets<Image>) {
        self.images.retain(|handle, cached| {
            assets.version(*handle) == Some(cached.version)
                && assets
                    .get(*handle)
                    .is_some_and(|image| Arc::ptr_eq(image, &cached.image))
        });
        for image in self.images.values_mut() {
            image.regions.retain(|_, region| region.used);
            for region in image.regions.values_mut() {
                region.used = false;
            }
        }
    }

    pub fn region(
        &mut self,
        assets: &Assets<Image>,
        sprite: &SpriteDesc,
    ) -> Result<Option<&LinearRegion>, CpuRenderError> {
        let Some(handle) = sprite.image.and_then(phi_scene::TextureLink::image_handle) else {
            return Ok(None);
        };
        let (Some(image), Some(version)) = (assets.get(handle), assets.version(handle)) else {
            return Ok(None);
        };
        let Some(region) = sprite.pixel_region(image) else {
            return Ok(None);
        };
        self.cached_region(handle, image, version, region).map(Some)
    }

    pub fn full_region(
        &mut self,
        assets: &Assets<Image>,
        handle: Handle<Image>,
    ) -> Result<Option<&LinearRegion>, CpuRenderError> {
        let (Some(image), Some(version)) = (assets.get(handle), assets.version(handle)) else {
            return Ok(None);
        };
        let region = ImageRegion {
            x: 0,
            y: 0,
            width: image.width(),
            height: image.height(),
        };
        self.cached_region(handle, image, version, region).map(Some)
    }

    fn cached_region(
        &mut self,
        handle: Handle<Image>,
        image: &Arc<Image>,
        version: u32,
        region: ImageRegion,
    ) -> Result<&LinearRegion, CpuRenderError> {
        let cache = match self.images.entry(handle) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let mips = image
                    .mips()
                    .map_err(|source| CpuRenderError::AssetImage { handle, source })?;
                entry.insert(CpuImage {
                    image: image.clone(),
                    version,
                    mips,
                    regions: BTreeMap::new(),
                })
            }
        };
        let key = (region.x, region.y, region.width, region.height);
        let entry = match cache.regions.entry(key) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => entry.insert(CachedRegion {
                pixels: LinearRegion::new(cache.mips.clone(), image.width(), region)?,
                used: true,
            }),
        };
        entry.used = true;
        Ok(&entry.pixels)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::{App, Color, Transform2D};
    use phi_scene::{ImageFilter, ImageRegion, ScenePlugin, Shape2D};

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
        app.insert_resource(AssetServer::new(reader.clone()))
            .add_plugin(ScenePlugin);
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let handle = server.load::<Image>(path).unwrap();
        server.hold([AssetPath::new(path).unwrap()]);
        server.complete_held().unwrap();
        let assets = server.assets::<Image>();
        let mut images = CpuImages::default();
        let mut sprite = SpriteDesc {
            entity: None,
            layer_bit: 1,
            transform: Transform2D::default(),
            shape: Shape2D::Quad,
            color: Color::WHITE,
            emissive: 1.0,
            image: Some(phi_scene::TextureLink::Image(handle)),
            region: None,
            filter: ImageFilter::Smooth,
            shape_half_size: 1.0,
        };
        for x in 0..8 {
            images.prepare(&assets);
            sprite.region = Some(ImageRegion {
                x,
                y: 0,
                width: 1,
                height: 1,
            });
            assert!(images.region(&assets, &sprite).unwrap().is_some());
            assert!(images.images[&handle].regions.len() <= 2);
        }
        images.prepare(&assets);
        let last = images.region(&assets, &sprite).unwrap().unwrap();
        assert_eq!(
            last.rgb(tiny_skia::Point::from_xy(0.5, 0.5), ImageFilter::Pixelated),
            phi_core::Vec3::ONE
        );
        assert_eq!(images.images[&handle].regions.len(), 1);

        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(&[0; 32], 8, 1, ExtendedColorType::Rgba8)
            .unwrap();
        reader.insert(path, png).unwrap();
        let path = AssetPath::new(path).unwrap();
        server.reload(path.file());
        server.hold([path]);
        server.complete_held().unwrap();
        let reloaded = server.assets::<Image>();
        images.prepare(&reloaded);
        let last = images.region(&reloaded, &sprite).unwrap().unwrap();
        assert_eq!(
            last.rgb(tiny_skia::Point::from_xy(0.5, 0.5), ImageFilter::Pixelated),
            phi_core::Vec3::ZERO
        );
    }
}
