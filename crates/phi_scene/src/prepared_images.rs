use std::collections::BTreeMap;

use phi_asset::{AssetPath, AssetServer, Handle, LoadState};
use phi_core::World;

use crate::{Image, Sprite2D, SpriteAssetError, SpriteFile};

/// Validates every image before a scene or prefab can change the world.
#[derive(Default)]
pub(crate) struct PreparedImages {
    handles: BTreeMap<AssetPath, Handle<Image>>,
}

impl PreparedImages {
    pub(crate) fn new<'a>(
        world: &mut World,
        sprites: impl IntoIterator<Item = &'a SpriteFile>,
    ) -> Result<Self, SpriteAssetError> {
        let sprites: Vec<_> = sprites.into_iter().collect();
        let mut handles = BTreeMap::new();
        for sprite in &sprites {
            sprite.validate()?;
            let Some(path) = &sprite.image else { continue };
            let path = path.asset_path();
            if handles.contains_key(path) {
                continue;
            }
            let server = world
                .get_resource_mut::<AssetServer>()
                .ok_or_else(|| SpriteAssetError::NotReady(path.to_string()))?;
            let handle = server.load::<Image>(&path.to_string())?;
            if server.handle_state(handle) != Some(LoadState::Ready) {
                return Err(SpriteAssetError::NotReady(path.to_string()));
            }
            handles.insert(path.clone(), handle);
        }

        if !handles.is_empty() {
            let assets = world
                .get_resource::<AssetServer>()
                .expect("images have a server")
                .assets::<Image>();
            for sprite in sprites {
                if let (Some(path), Some(region)) = (&sprite.image, sprite.region) {
                    let path = path.asset_path();
                    let image = assets
                        .get(handles[path])
                        .ok_or_else(|| SpriteAssetError::NotReady(path.to_string()))?;
                    if !region.fits(image.width(), image.height()) {
                        return Err(SpriteAssetError::RegionOutsideImage {
                            path: path.to_string(),
                            width: image.width(),
                            height: image.height(),
                        });
                    }
                }
            }
        }
        Ok(Self { handles })
    }

    pub(crate) fn resolve(&self, file: &SpriteFile) -> Sprite2D {
        file.clone()
            .map_image(|path| self.handles[path.asset_path()])
    }
}
