use std::{collections::BTreeMap, sync::Arc};

use phi_asset::{AssetError, AssetKind, AssetPath, AssetServer, Assets};
use phi_core::World;
use phi_scene::{CubeMap, GameMaterial, Image, Mesh, Skin};

use crate::FrameDesc;

/// The shared typed asset view from the last extract.
#[derive(Debug, Default)]
pub struct RenderAssets {
    pub images: Assets<Image>,
    pub meshes: Assets<Mesh>,
    pub skins: Assets<Skin>,
    pub materials: Assets<GameMaterial>,
    pub cube_maps: Assets<CubeMap>,
    pub material_load_errors: BTreeMap<AssetPath, AssetError>,
}

impl RenderAssets {
    pub(crate) fn extract(world: &World) -> Arc<Self> {
        let previous = world.get_resource::<FrameDesc>().map(|frame| &frame.assets);
        let server = world.get_resource::<AssetServer>();
        let material_load_errors = server
            .into_iter()
            .flat_map(AssetServer::load_errors)
            .filter(|(path, _)| path.kind() == Ok(AssetKind::Material) && path.label().is_none())
            .map(|(path, error)| (path.clone(), error.clone()))
            .collect();
        match (previous, server) {
            (Some(previous), Some(server)) => {
                let images = server.assets_if_changed(&previous.images);
                let meshes = server.assets_if_changed(&previous.meshes);
                let skins = server.assets_if_changed(&previous.skins);
                let materials = server.assets_if_changed(&previous.materials);
                let cube_maps = server.assets_if_changed(&previous.cube_maps);
                if images.is_none()
                    && meshes.is_none()
                    && skins.is_none()
                    && materials.is_none()
                    && cube_maps.is_none()
                    && material_load_errors == previous.material_load_errors
                {
                    previous.clone()
                } else {
                    Arc::new(Self {
                        images: images.unwrap_or_else(|| previous.images.clone()),
                        meshes: meshes.unwrap_or_else(|| previous.meshes.clone()),
                        skins: skins.unwrap_or_else(|| previous.skins.clone()),
                        materials: materials.unwrap_or_else(|| previous.materials.clone()),
                        cube_maps: cube_maps.unwrap_or_else(|| previous.cube_maps.clone()),
                        material_load_errors,
                    })
                }
            }
            (_, Some(server)) => Arc::new(Self {
                images: server.assets(),
                meshes: server.assets(),
                skins: server.assets(),
                materials: server.assets(),
                cube_maps: server.assets(),
                material_load_errors,
            }),
            (Some(previous), None)
                if previous.images.iter().next().is_none()
                    && previous.meshes.iter().next().is_none()
                    && previous.skins.iter().next().is_none()
                    && previous.materials.iter().next().is_none()
                    && previous.cube_maps.iter().next().is_none()
                    && previous.material_load_errors.is_empty() =>
            {
                previous.clone()
            }
            _ => Arc::new(Self::default()),
        }
    }
}
