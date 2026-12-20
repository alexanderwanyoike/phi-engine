use phi_asset::{AssetServer, Handle};
use phi_core::World;
use serde::{Deserialize, Serialize};

use crate::{
    DefaultMaterial, Environment, GameMaterial, MaterialPath, SceneError, SkyFile, SkyLightFile,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScreenStage {
    #[default]
    BeforeTonemap,
    AfterTonemap,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentFile {
    #[serde(flatten)]
    pub lighting: Environment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen_effects: Option<Vec<MaterialPath>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky: Option<SkyFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky_light_file: Option<SkyLightFile>,
}

impl EnvironmentFile {
    // Serde flatten loses the path of a bad lighting field.
    pub(crate) fn take_from(
        scene: &mut serde_json::Value,
    ) -> Result<Self, crate::scene_node::NodeJsonError> {
        use crate::scene_node::read_at;
        let Some(mut environment) = scene
            .as_object_mut()
            .and_then(|object| object.remove("environment"))
        else {
            return Ok(Self::default());
        };
        let mut take = |field: &str| {
            environment
                .as_object_mut()
                .and_then(|object| object.remove(field))
        };
        let screen_effects = take("screen_effects")
            .map(|list| read_at::<Option<_>>(list, "environment.screen_effects"))
            .transpose()?
            .flatten();
        let sky = take("sky")
            .map(|sky| read_at(sky, "environment.sky"))
            .transpose()?;
        let sky_light_file = take("sky_light_file")
            .map(|file| read_at(file, "environment.sky_light_file"))
            .transpose()?;
        Ok(Self {
            screen_effects,
            sky,
            sky_light_file,
            lighting: read_at(environment, "environment")?,
        })
    }
}

impl std::ops::Deref for EnvironmentFile {
    type Target = Environment;
    fn deref(&self) -> &Environment {
        &self.lighting
    }
}

impl std::ops::DerefMut for EnvironmentFile {
    fn deref_mut(&mut self) -> &mut Environment {
        &mut self.lighting
    }
}

impl PartialEq<Environment> for EnvironmentFile {
    fn eq(&self, other: &Environment) -> bool {
        self.screen_effects.is_none()
            && self.sky.is_none()
            && self.sky_light_file.is_none()
            && self.lighting == *other
    }
}

#[derive(Default)]
pub struct ProjectScreenEffects(pub Vec<MaterialPath>);

#[derive(Default)]
pub struct ScreenEffects {
    pub(crate) scene: Option<Vec<MaterialPath>>,
    pub files: Vec<Handle<GameMaterial>>,
}

impl ScreenEffects {
    pub(crate) fn resolve(
        world: &mut World,
        scene: &Option<Vec<MaterialPath>>,
    ) -> Result<Self, SceneError> {
        let project = world
            .get_resource::<ProjectScreenEffects>()
            .map(|list| list.0.clone())
            .unwrap_or_default();
        let paths = scene.as_ref().unwrap_or(&project);
        let files = paths
            .iter()
            .map(|path| path.resolve(world))
            .collect::<Result<Vec<_>, _>>()?;
        let default = world.get_resource::<DefaultMaterial>();
        if let Some(server) = world.get_resource::<AssetServer>() {
            let assets = server.assets::<GameMaterial>();
            if let Some(default) = default {
                crate::prepared_meshes::check_mesh_material(
                    server,
                    &assets,
                    default.0,
                    false,
                    crate::prepared_meshes::DEFAULT_MATERIAL_FIELD,
                )?;
            }
            for &handle in &files {
                if let Some(material) = GameMaterial::ready(server, &assets, handle)? {
                    material.require_kind(
                        |kind| matches!(kind, crate::MaterialKind::Screen(_)),
                        |path, kind| SceneError::ExpectedScreen { path, kind },
                    )?;
                }
            }
        }
        Ok(Self {
            scene: scene.clone(),
            files,
        })
    }
}
