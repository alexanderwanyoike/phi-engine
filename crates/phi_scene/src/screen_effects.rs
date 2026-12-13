use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::World;
use serde::{Deserialize, Serialize};

use crate::{DefaultMaterial, Environment, GameMaterial, MaterialPath, SceneError};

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
        let screen_effects = match environment
            .as_object_mut()
            .and_then(|object| object.remove("screen_effects"))
        {
            Some(list) => read_at(list, "environment.screen_effects")?,
            None => None,
        };
        Ok(Self {
            screen_effects,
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
        self.screen_effects.is_none() && self.lighting == *other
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
                crate::prepared_meshes::check_mesh_material(server, &assets, default.0, false)?;
            }
            for (&handle, path) in files.iter().zip(paths) {
                match server.handle_state(handle) {
                    Some(LoadState::Failed(_)) => continue,
                    Some(LoadState::Ready) => {}
                    _ => return Err(SceneError::AssetNotReady(path.asset_path().to_string())),
                }
                if assets
                    .get(handle)
                    .and_then(|material| material.stage())
                    .is_none()
                {
                    return Err(SceneError::ExpectedScreen(path.asset_path().to_string()));
                }
            }
        }
        Ok(Self {
            scene: scene.clone(),
            files,
        })
    }
}

impl GameMaterial {
    pub(crate) fn require_mesh(&self) -> Result<(), SceneError> {
        if self.stage().is_some() {
            return Err(SceneError::ExpectedMesh(self.path().to_string()));
        }
        Ok(())
    }
}
