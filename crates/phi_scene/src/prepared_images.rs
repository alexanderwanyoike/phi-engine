use std::{collections::BTreeMap, sync::Arc};

use phi_asset::{AssetPath, AssetPathError, AssetServer, Assets, Handle, LoadState};
use phi_core::World;

use crate::{
    Image, RenderTextures, SceneError, Sprite2D, SpriteAssetError, SpriteFile, TexturePath,
};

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
        paths: impl IntoIterator<Item = &'a AssetPath>,
    ) -> Result<Self, SceneError> {
        let sprites: Vec<_> = sprites.into_iter().collect();
        let mut handles = BTreeMap::new();
        for (field, sprite) in &sprites {
            let at = |source| SpriteAssetError::Field {
                field: field.clone(),
                source: Box::new(source),
            };
            sprite.validate().map_err(at)?;
            let Some(path) = sprite.image.as_ref().and_then(|link| link.image_path()) else {
                continue;
            };
            if handles.contains_key(path) {
                continue;
            }
            let handle = load_ready_image(world, path)
                .map_err(|error| at(error.into()))?
                .ok_or_else(|| at(SpriteAssetError::NotReady(path.to_string())))?;
            handles.insert(path.clone(), handle);
        }
        for path in paths {
            if handles.contains_key(path) || TexturePath::new(&path.to_string()).is_err() {
                continue;
            }
            let handle = load_ready_image(world, path)?
                .ok_or_else(|| SceneError::AssetNotReady(path.to_string()))?;
            handles.insert(path.clone(), handle);
        }
        let assets = world
            .get_resource::<AssetServer>()
            .map(AssetServer::assets::<Image>)
            .unwrap_or_default();
        for (field, sprite) in sprites {
            if let (Some(path), Some(region)) = (
                sprite.image.as_ref().and_then(|link| link.image_path()),
                sprite.region,
            ) {
                let Some(image) = assets.get(handles[path]) else {
                    continue;
                };
                region
                    .check_bounds(&path.to_string(), image)
                    .map_err(|source| SpriteAssetError::Field {
                        field,
                        source: Box::new(source),
                    })?;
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

    pub(crate) fn handle(&self, path: &AssetPath) -> Handle<Image> {
        self.handles[path]
    }

    pub(crate) fn resolve(&self, file: &SpriteFile, textures: &RenderTextures) -> Sprite2D {
        file.clone().map_image(|link| {
            link.resolve(textures, |path| Ok(self.handles[path]))
                .expect("prepared sprite link is valid")
        })
    }
}

fn load_ready_image(
    world: &mut World,
    path: &AssetPath,
) -> Result<Option<Handle<Image>>, AssetPathError> {
    let Some(server) = world.get_resource_mut::<AssetServer>() else {
        return Ok(None);
    };
    let handle = server.load::<Image>(&path.to_string())?;
    Ok(matches!(
        server.handle_state(handle),
        Some(LoadState::Ready | LoadState::Failed(_))
    )
    .then_some(handle))
}
