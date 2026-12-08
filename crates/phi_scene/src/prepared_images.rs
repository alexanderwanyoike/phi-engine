use std::{collections::BTreeMap, sync::Arc};

use phi_asset::{AssetPath, AssetServer, Assets, Handle, LoadState};
use phi_core::World;

use crate::{Image, Sprite2D, SpriteAssetError, SpriteFile};

/// Validates every image before a scene or prefab can change the world.
#[derive(Default)]
pub(crate) struct PreparedImages {
    handles: BTreeMap<AssetPath, Handle<Image>>,
    assets: Assets<Image>,
}

impl PreparedImages {
    pub(crate) fn new<'a>(
        world: &mut World,
        sprites: impl IntoIterator<Item = (String, &'a SpriteFile)>,
    ) -> Result<Self, SpriteAssetError> {
        let sprites: Vec<_> = sprites.into_iter().collect();
        let mut handles = BTreeMap::new();
        for (field, sprite) in &sprites {
            let at = |source| SpriteAssetError::Field {
                field: field.clone(),
                source: Box::new(source),
            };
            sprite.validate().map_err(at)?;
            let Some(path) = &sprite.image else { continue };
            let path = path.asset_path();
            if handles.contains_key(path) {
                continue;
            }
            let server = world
                .get_resource_mut::<AssetServer>()
                .ok_or_else(|| at(SpriteAssetError::NotReady(path.to_string())))?;
            let handle = server
                .load::<Image>(&path.to_string())
                .map_err(|error| at(error.into()))?;
            if !matches!(
                server.handle_state(handle),
                Some(LoadState::Ready | LoadState::Failed(_))
            ) {
                return Err(at(SpriteAssetError::NotReady(path.to_string())));
            }
            handles.insert(path.clone(), handle);
        }
        let assets = world
            .get_resource::<AssetServer>()
            .map(AssetServer::assets::<Image>)
            .unwrap_or_default();
        for (field, sprite) in sprites {
            if let (Some(path), Some(region)) = (&sprite.image, sprite.region) {
                let path = path.asset_path();
                let Some(image) = assets.get(handles[path]) else {
                    continue;
                };
                if !region.fits(image.width(), image.height()) {
                    return Err(SpriteAssetError::Field {
                        field,
                        source: Box::new(SpriteAssetError::RegionOutsideImage {
                            path: path.to_string(),
                            width: image.width(),
                            height: image.height(),
                        }),
                    });
                }
            }
        }
        Ok(Self { handles, assets })
    }

    pub(crate) fn check_target(&self, world: &World) -> Result<(), SpriteAssetError> {
        let server = world.get_resource::<AssetServer>();
        let assets = server.map(AssetServer::assets::<Image>).unwrap_or_default();
        for (path, &handle) in &self.handles {
            let matches = server.is_some_and(|server| {
                server.path(handle) == Some(path)
                    && match (self.assets.get(handle), assets.get(handle)) {
                        (Some(before), Some(after)) => Arc::ptr_eq(before, after),
                        (None, None) => {
                            matches!(server.handle_state(handle), Some(LoadState::Failed(_)))
                        }
                        _ => false,
                    }
            });
            if !matches {
                return Err(SpriteAssetError::PreparedImageMismatch(path.to_string()));
            }
        }
        Ok(())
    }

    pub(crate) fn resolve(&self, file: &SpriteFile) -> Sprite2D {
        file.clone()
            .map_image(|path| self.handles[path.asset_path()])
    }
}
