use std::path::{Path, PathBuf};

use phi_audio::AudioPlugin;
use phi_core::App;
use phi_input::{InputMap, InputPlugin};
use phi_scene::{load_scene_from_file, PostProcessSettings, SceneLoadError, ScenePlugin};
use phi_script::ScriptPlugin;
use phi_ui::{UiFontError, UiFonts, UiPlugin};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
// The live_tools feature adds variants.
#[non_exhaustive]
pub enum ProjectError {
    #[error("failed to read project manifest {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse phi.toml at {path}: {source}")]
    Toml {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("failed to load entry scene: {0}")]
    Scene(#[from] SceneLoadError),
    #[cfg(feature = "live_tools")]
    #[error("failed to start the RPC server: {0}")]
    Rpc(#[source] std::io::Error),
    #[error("a script failed: {0}")]
    Script(String),
    #[error(transparent)]
    Font(#[from] UiFontError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMeta {
    pub name: String,
    #[serde(default = "default_entry_scene")]
    pub entry_scene: String,
    #[serde(default = "default_scripts_entry")]
    pub scripts_entry: String,
}

fn default_entry_scene() -> String {
    "scenes/main.scene.json".to_string()
}

fn default_scripts_entry() -> String {
    "scripts/index.ts".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowMeta {
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
}

impl Default for WindowMeta {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
        }
    }
}

fn default_width() -> u32 {
    1280
}

fn default_height() -> u32 {
    720
}

/// The `[ui]` table of `phi.toml`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UiMeta {
    /// Font files, relative to the project folder, that the interface adds to its bundled fonts.
    #[serde(default)]
    pub fonts: Vec<PathBuf>,
}

/// Declarative game project manifest loaded from `<game_dir>/phi.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub project: ProjectMeta,
    #[serde(default)]
    pub window: WindowMeta,
    #[serde(default)]
    pub post_process: Option<PostProcessSettings>,
    #[serde(default)]
    pub input: InputMap,
    #[serde(default)]
    pub ui: UiMeta,
}

/// Loaded project root + parsed manifest.
#[derive(Debug, Clone)]
pub struct LoadedProject {
    pub root_dir: PathBuf,
    pub manifest: ProjectManifest,
}

impl LoadedProject {
    pub fn load(project_dir: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let root_dir = project_dir.as_ref().to_path_buf();
        let manifest_path = root_dir.join("phi.toml");
        let raw = std::fs::read_to_string(&manifest_path).map_err(|source| ProjectError::Io {
            path: manifest_path.clone(),
            source,
        })?;
        let manifest: ProjectManifest =
            toml::from_str(&raw).map_err(|source| ProjectError::Toml {
                path: manifest_path,
                source,
            })?;
        Ok(Self { root_dir, manifest })
    }

    pub fn entry_scene_path(&self) -> PathBuf {
        self.root_dir.join(&self.manifest.project.entry_scene)
    }

    pub fn scripts_entry_path(&self) -> PathBuf {
        self.root_dir.join(&self.manifest.project.scripts_entry)
    }

    /// Instantiates a configured `phi_core::App` from this project manifest and loads its entry scene.
    pub fn build_app(&self, headless_audio: bool) -> Result<App, ProjectError> {
        let font_files: Vec<PathBuf> = self
            .manifest
            .ui
            .fonts
            .iter()
            .map(|font| self.root_dir.join(font))
            .collect();
        let mut app = App::new();
        app.insert_resource(UiFonts::with_files(&font_files)?)
            .add_plugin(UiPlugin)
            .add_plugin(ScenePlugin)
            .add_plugin(InputPlugin::with_map(self.manifest.input.clone()))
            .add_plugin(AudioPlugin {
                headless: headless_audio,
            })
            .add_plugin(ScriptPlugin::new(self.scripts_entry_path()));

        let scene_path = self.entry_scene_path();
        if scene_path.exists() {
            load_scene_from_file(&mut app.world, &scene_path)?;
        }

        if let Some(pp) = self.manifest.post_process {
            app.world.insert_resource(pp);
        }

        Ok(app)
    }
}
