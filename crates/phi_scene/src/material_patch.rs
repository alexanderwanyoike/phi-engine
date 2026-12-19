use phi_asset::AssetPath;
use phi_core::{Entity, World};
use serde::{Deserialize, Deserializer, Serialize};

use crate::material_3d::{check_normal_scale, check_occlusion_strength};
use crate::{
    InvalidNormalScale, InvalidOcclusionStrength, Material3D, Mesh3D, SceneError, TextureFileLink,
    TextureLink, TextureMapping,
};

#[derive(Debug, thiserror::Error)]
pub enum MaterialPatchError {
    #[error("scene.update material: entity {0} has no Mesh3D")]
    NoMesh(u64),
    #[error("scene.update material.normal_scale: {0}")]
    NormalScale(#[from] InvalidNormalScale),
    #[error("scene.update material.occlusion_strength: {0}")]
    OcclusionStrength(#[from] InvalidOcclusionStrength),
}

/// A change of some values of a live mesh material. A missing value keeps its setting, and a
/// texture link set to null removes the link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>")
)]
pub struct MaterialPatch<T = TextureFileLink> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlit: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal_scale: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occlusion_strength: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture_mapping: Option<TextureMapping>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub base_color_texture: Option<Option<T>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub emissive_texture: Option<Option<T>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub metallic_roughness_texture: Option<Option<T>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub occlusion_texture: Option<Option<T>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub normal_texture: Option<Option<T>>,
}

/// Keeps a null value apart from a missing field, which `default` gives as `None`.
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

impl<T> MaterialPatch<T> {
    fn try_map_textures<U, E>(
        self,
        mut convert: impl FnMut(T) -> Result<U, E>,
    ) -> Result<MaterialPatch<U>, E> {
        let mut link = |link: Option<Option<T>>| {
            link.map(|link| link.map(&mut convert).transpose())
                .transpose()
        };
        Ok(MaterialPatch {
            unlit: self.unlit,
            normal_scale: self.normal_scale,
            occlusion_strength: self.occlusion_strength,
            texture_mapping: self.texture_mapping,
            base_color_texture: link(self.base_color_texture)?,
            emissive_texture: link(self.emissive_texture)?,
            metallic_roughness_texture: link(self.metallic_roughness_texture)?,
            occlusion_texture: link(self.occlusion_texture)?,
            normal_texture: link(self.normal_texture)?,
        })
    }
}

impl MaterialPatch {
    /// The paths of the new image links.
    pub fn image_paths(&self) -> Vec<AssetPath> {
        [
            &self.base_color_texture,
            &self.emissive_texture,
            &self.metallic_roughness_texture,
            &self.occlusion_texture,
            &self.normal_texture,
        ]
        .into_iter()
        .filter_map(|link| link.as_ref()?.as_ref()?.image_path().cloned())
        .collect()
    }

    /// Checks that the entity is alive and has a mesh, and that the values are in range. A caller
    /// that waits for the images checks first, so a refused patch loads no file.
    ///
    /// # Errors
    /// Gives the first entity or value error.
    pub fn check(&self, world: &World, id: u64) -> Result<(), SceneError> {
        let entity = Entity::from_u64(id);
        if !world.is_alive(entity) {
            return Err(SceneError::EntityNotFound(id));
        }
        if world.get_component::<Mesh3D>(entity).is_none() {
            return Err(MaterialPatchError::NoMesh(id).into());
        }
        self.normal_scale
            .map(check_normal_scale)
            .transpose()
            .map_err(MaterialPatchError::from)?;
        self.occlusion_strength
            .map(check_occlusion_strength)
            .transpose()
            .map_err(MaterialPatchError::from)?;
        Ok(())
    }

    /// Checks the patch, then starts the image loads and finds the render textures of the new
    /// links.
    pub(crate) fn load(
        &self,
        world: &mut World,
        id: u64,
    ) -> Result<MaterialPatch<TextureLink>, SceneError> {
        self.check(world, id)?;
        self.clone()
            .try_map_textures(|link| link.load(world).map_err(SceneError::from))
    }
}

impl MaterialPatch<TextureLink> {
    pub(crate) fn apply(self, material: &mut Material3D) {
        fn set<V>(value: Option<V>, setting: &mut V) {
            if let Some(value) = value {
                *setting = value;
            }
        }
        set(self.unlit, &mut material.unlit);
        set(self.normal_scale, &mut material.normal_scale);
        set(self.occlusion_strength, &mut material.occlusion_strength);
        set(self.texture_mapping, &mut material.texture_mapping);
        set(self.base_color_texture, &mut material.base_color_texture);
        set(self.emissive_texture, &mut material.emissive_texture);
        set(
            self.metallic_roughness_texture,
            &mut material.metallic_roughness_texture,
        );
        set(self.occlusion_texture, &mut material.occlusion_texture);
        set(self.normal_texture, &mut material.normal_texture);
    }
}
