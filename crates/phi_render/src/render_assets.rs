use std::{collections::BTreeMap, sync::Arc};

use phi_asset::{AssetError, AssetKind, AssetPath, AssetServer, Assets, LoadState};
use phi_core::World;
use phi_scene::{GameMaterial, Image, Mesh, Skin};

use crate::FrameDesc;

/// The shared typed asset view from the last extract.
#[derive(Debug, Default)]
pub struct RenderAssets {
    pub images: Assets<Image>,
    pub meshes: Assets<Mesh>,
    pub skins: Assets<Skin>,
    pub materials: Assets<GameMaterial>,
    pub material_load_errors: BTreeMap<AssetPath, AssetError>,
}

impl RenderAssets {
    pub(crate) fn extract(world: &World) -> Arc<Self> {
        let previous = world.get_resource::<FrameDesc>().map(|frame| &frame.assets);
        let server = world.get_resource::<AssetServer>();
        let material_load_errors = server
            .into_iter()
            .flat_map(AssetServer::states)
            .filter_map(|(path, state)| match state {
                LoadState::Failed(error) if path.kind() == Ok(AssetKind::Material) => {
                    Some((path.clone(), error.clone()))
                }
                _ => None,
            })
            .collect();
        match (previous, server) {
            (Some(previous), Some(server)) => {
                let images = server.assets_if_changed(&previous.images);
                let meshes = server.assets_if_changed(&previous.meshes);
                let skins = server.assets_if_changed(&previous.skins);
                let materials = server.assets_if_changed(&previous.materials);
                if images.is_none()
                    && meshes.is_none()
                    && skins.is_none()
                    && materials.is_none()
                    && material_load_errors == previous.material_load_errors
                {
                    previous.clone()
                } else {
                    Arc::new(Self {
                        images: images.unwrap_or_else(|| previous.images.clone()),
                        meshes: meshes.unwrap_or_else(|| previous.meshes.clone()),
                        skins: skins.unwrap_or_else(|| previous.skins.clone()),
                        materials: materials.unwrap_or_else(|| previous.materials.clone()),
                        material_load_errors,
                    })
                }
            }
            (_, Some(server)) => Arc::new(Self {
                images: server.assets(),
                meshes: server.assets(),
                skins: server.assets(),
                materials: server.assets(),
                material_load_errors,
            }),
            (Some(previous), None)
                if previous.images.iter().next().is_none()
                    && previous.meshes.iter().next().is_none()
                    && previous.skins.iter().next().is_none()
                    && previous.materials.iter().next().is_none()
                    && previous.material_load_errors.is_empty() =>
            {
                previous.clone()
            }
            _ => Arc::new(Self::default()),
        }
    }
}
