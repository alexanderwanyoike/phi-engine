use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer, Handle};
use phi_core::{Entity, World};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    Material3D, MaterialFile, MaterialPath, Mesh, MeshMaterialParams, MeshShape3D, RenderTextures,
    SceneError, TextureFileLink,
};

/// Geometry of a live mesh component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MeshSource3D {
    Shape(MeshShape3D),
    Asset(Handle<Mesh>),
}

/// Path to one mesh primitive in a model file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshPath(AssetPath);

impl MeshPath {
    /// Accepts a model path with a primitive label.
    ///
    /// # Errors
    /// Returns an error for a wrong path, format or label.
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        let valid_label = path.label().is_some_and(|label| {
            let Some((mesh, primitive)) = label
                .strip_prefix("Mesh")
                .and_then(|tail| tail.split_once("/Primitive"))
            else {
                return false;
            };
            match (mesh.parse::<u32>(), primitive.parse::<u32>()) {
                (Ok(mesh), Ok(primitive)) => label == format!("Mesh{mesh}/Primitive{primitive}"),
                _ => false,
            }
        });
        if path.kind()? != AssetKind::Model || !valid_label {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self(path))
    }

    /// The project path and primitive label.
    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }
}

impl Serialize for MeshPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for MeshPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// Geometry of a mesh in a scene file.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshFileSource {
    Shape(MeshShape3D),
    #[serde(rename = "mesh")]
    Asset(MeshPath),
}

impl<'de> Deserialize<'de> for MeshFileSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            #[serde(default, deserialize_with = "present")]
            shape: Option<MeshShape3D>,
            #[serde(default, deserialize_with = "present")]
            mesh: Option<MeshPath>,
        }

        let Fields { shape, mesh } = Fields::deserialize(deserializer)?;
        Self::from_fields(shape, mesh).map_err(serde::de::Error::custom)
    }
}

fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

impl MeshFileSource {
    fn from_fields(
        shape: Option<MeshShape3D>,
        mesh: Option<MeshPath>,
    ) -> Result<Self, &'static str> {
        match (shape, mesh) {
            (Some(shape), None) => Ok(Self::Shape(shape)),
            (None, Some(mesh)) => Ok(Self::Asset(mesh)),
            _ => Err("mesh3d needs exactly one of shape or mesh"),
        }
    }

    /// Converts live geometry to its file form.
    ///
    /// # Errors
    /// Returns an error if the world cannot resolve a mesh primitive path.
    pub fn from_runtime(source: MeshSource3D, world: &World) -> Result<Self, SceneError> {
        match source {
            MeshSource3D::Shape(shape) => Ok(Self::Shape(shape)),
            MeshSource3D::Asset(handle) => {
                let path = world
                    .get_resource::<AssetServer>()
                    .and_then(|server| server.path(handle))
                    .ok_or(SceneError::UnknownMeshHandle(handle.id()))?;
                Ok(Self::Asset(MeshPath::new(&path.to_string())?))
            }
        }
    }

    /// Requests the file if necessary and gives its typed handle.
    ///
    /// # Errors
    /// Returns an error if the world cannot resolve the path.
    pub fn resolve(&self, world: &mut World) -> Result<MeshSource3D, SceneError> {
        match self {
            Self::Shape(shape) => Ok(MeshSource3D::Shape(*shape)),
            Self::Asset(path) => {
                let path = path.asset_path().to_string();
                let server = world
                    .get_resource_mut::<AssetServer>()
                    .ok_or_else(|| SceneError::MeshAssetStore(path.clone()))?;
                Ok(MeshSource3D::Asset(server.load::<Mesh>(&path)?))
            }
        }
    }
}

/// A mesh component has the same material and visibility in a file and at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MeshComponent<S, M> {
    #[serde(flatten)]
    pub source: S,
    pub material: M,
    pub visible: bool,
}

/// Live geometry must use a handle from the asset server of the same world.
pub type Mesh3D = MeshComponent<MeshSource3D, Material3D>;

/// Scene geometry names a path rather than a handle.
pub type MeshFile = MeshComponent<MeshFileSource, MaterialFile>;

// A derive cannot refuse unknown fields, because the source is flattened into the component.
impl<'de> Deserialize<'de> for MeshFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            #[serde(default, deserialize_with = "present")]
            shape: Option<MeshShape3D>,
            #[serde(default, deserialize_with = "present")]
            mesh: Option<MeshPath>,
            material: MaterialFile,
            visible: bool,
        }

        let Fields {
            shape,
            mesh,
            material,
            visible,
        } = Fields::deserialize(deserializer)?;
        Ok(Self {
            source: MeshFileSource::from_fields(shape, mesh).map_err(serde::de::Error::custom)?,
            material,
            visible,
        })
    }
}

impl Mesh3D {
    /// Makes a visible built-in mesh.
    pub fn new(shape: MeshShape3D, material: Material3D) -> Self {
        Self {
            source: MeshSource3D::Shape(shape),
            material,
            visible: true,
        }
    }

    /// Gives the source and material links of a live mesh.
    /// # Errors
    /// Returns an error if an asset or target has no valid path or name.
    pub fn to_file(self, world: &World) -> Result<MeshFile, SceneError> {
        let source = MeshFileSource::from_runtime(self.source, world)?;
        let server = world.get_resource::<AssetServer>();
        let material = self
            .material
            .try_map_textures(|link| {
                TextureFileLink::from_runtime(
                    link,
                    server,
                    world
                        .get_resource::<RenderTextures>()
                        .unwrap_or(&RenderTextures::default()),
                )
            })?
            .try_map_file(|handle| {
                MaterialPath::from_runtime(handle, server).map(crate::MeshMaterialChoice::File)
            })?;
        Ok(MeshFile {
            source,
            material: material.with_params(None),
            visible: self.visible,
        })
    }

    pub(crate) fn to_entity_file(
        self,
        world: &World,
        entity: Entity,
    ) -> Result<MeshFile, SceneError> {
        let mut file = self.to_file(world)?;
        if file.material.file.is_none()
            && world
                .get_component::<crate::StandardMaterial>(entity)
                .is_some()
        {
            file.material.file = Some(crate::MeshMaterialChoice::Standard);
        }
        if let Some(params) = world.get_component::<MeshMaterialParams>(entity) {
            let values = params.to_file(world, self.material.file)?;
            file.material.params = (!values.is_empty()).then_some(values);
        }
        Ok(file)
    }
}
