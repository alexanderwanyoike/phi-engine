use std::{fmt, sync::Arc};

use phi_asset::{AssetPath, AssetServer, Handle};
use phi_core::World;
use serde::de::{self, value::MapAccessDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    CubeMap, GameMaterial, MaterialKind, MaterialParams, MaterialPath, SceneError, SkyLightFile,
    TextureFileLink, TextureLink,
};

/// The sky in a scene file: `"gradient"` or `{ material, params }`.
#[derive(Debug, Clone, PartialEq)]
pub enum SkyFile {
    Gradient,
    Material {
        material: MaterialPath,
        params: MaterialParams<TextureFileLink>,
    },
}

#[derive(Serialize)]
struct MaterialForm<'a> {
    material: &'a MaterialPath,
    #[serde(skip_serializing_if = "no_params")]
    params: &'a MaterialParams<TextureFileLink>,
}

fn no_params(params: &&MaterialParams<TextureFileLink>) -> bool {
    params.is_empty()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialFields {
    material: MaterialPath,
    #[serde(default)]
    params: MaterialParams<TextureFileLink>,
}

const GRADIENT: &str = "gradient";

impl SkyFile {
    /// The material file and the images of its params.
    pub fn asset_paths(&self) -> Vec<AssetPath> {
        let Self::Material { material, params } = self else {
            return Vec::new();
        };
        std::iter::once(material.asset_path().clone())
            .chain(
                params
                    .values()
                    .filter_map(|value| value.texture()?.image_path().cloned()),
            )
            .collect()
    }
}

impl Serialize for SkyFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Gradient => serializer.serialize_str(GRADIENT),
            Self::Material { material, params } => {
                MaterialForm { material, params }.serialize(serializer)
            }
        }
    }
}

impl<'de> Deserialize<'de> for SkyFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(SkyFileVisitor)
    }
}

struct SkyFileVisitor;

impl<'de> Visitor<'de> for SkyFileVisitor {
    type Value = SkyFile;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(r#""gradient" or { material, params }, such as "gradient""#)
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<SkyFile, E> {
        if value == GRADIENT {
            Ok(SkyFile::Gradient)
        } else {
            Err(E::invalid_value(de::Unexpected::Str(value), &self))
        }
    }

    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<SkyFile, M::Error> {
        let fields = MaterialFields::deserialize(MapAccessDeserializer::new(map))?;
        Ok(SkyFile::Material {
            material: fields.material,
            params: fields.params,
        })
    }
}

/// The live sky of the scene.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sky {
    pub material: Option<Handle<GameMaterial>>,
    pub params: Arc<MaterialParams<TextureLink>>,
    pub light_file: Option<SkyLightFile<Handle<CubeMap>>>,
}

impl Sky {
    pub(crate) fn resolve(
        file: Option<&SkyFile>,
        light_file: Option<&SkyLightFile>,
        world: &mut World,
    ) -> Result<Self, SceneError> {
        let mut sky = Self::load(file, world)?;
        sky.check(world)?;
        sky.light_file = light_file.map(|file| file.load(world)).transpose()?;
        Ok(sky)
    }

    /// Starts the loads of the material and its images, with no check of the material kind.
    pub(crate) fn load(file: Option<&SkyFile>, world: &mut World) -> Result<Self, SceneError> {
        let Some(SkyFile::Material { material, params }) = file else {
            return Ok(Self::default());
        };
        let material = material.resolve(world)?;
        let params = params
            .iter()
            .map(|(name, value)| {
                let value = value.clone().try_map_texture(|link| link.load(world))?;
                Ok((name.clone(), value))
            })
            .collect::<Result<_, SceneError>>()?;
        Ok(Self {
            material: Some(material),
            params: Arc::new(params),
            light_file: None,
        })
    }

    /// A material that failed to load passes, so the renderers draw the gradient.
    pub(crate) fn check(&self, world: &World) -> Result<(), SceneError> {
        let (Some(handle), Some(server)) = (self.material, world.get_resource::<AssetServer>())
        else {
            return Ok(());
        };
        if let Some(material) = GameMaterial::ready(server, &server.assets(), handle)? {
            material.require_kind(
                |kind| kind == MaterialKind::Sky,
                |path, kind| SceneError::ExpectedSky { path, kind },
            )?;
        }
        Ok(())
    }

    /// Checks the kind as `check` does, but a material that still loads passes. A command does
    /// not wait for files, so a script can set a sky that still loads.
    pub(crate) fn check_when_ready(&self, world: &World) -> Result<(), SceneError> {
        let loading = match (self.material, world.get_resource::<AssetServer>()) {
            (Some(handle), Some(server)) => {
                server.handle_state(handle) == Some(phi_asset::LoadState::Loading)
            }
            _ => false,
        };
        if loading {
            Ok(())
        } else {
            self.check(world)
        }
    }

    /// The file form of the `Sky` resource. A world with no `Sky` has the gradient.
    pub fn file_of(world: &World) -> Result<SkyFile, SceneError> {
        Ok(match world.get_resource::<Self>() {
            Some(sky) => sky.to_file(world)?.unwrap_or(SkyFile::Gradient),
            None => SkyFile::Gradient,
        })
    }

    /// The file form of the sky light file of the `Sky` resource.
    pub fn light_file_of(world: &World) -> Result<Option<SkyLightFile>, SceneError> {
        world
            .get_resource::<Self>()
            .and_then(|sky| sky.light_file)
            .map(|file| file.to_file(world))
            .transpose()
    }

    /// The file form of the sky. `None` for the gradient.
    fn to_file(&self, world: &World) -> Result<Option<SkyFile>, SceneError> {
        let Some(handle) = self.material else {
            return Ok(None);
        };
        let server = world.get_resource::<AssetServer>();
        Ok(Some(SkyFile::Material {
            material: MaterialPath::from_runtime(handle, server)?,
            params: crate::material_params::params_to_file(world, &self.params)?,
        }))
    }
}
