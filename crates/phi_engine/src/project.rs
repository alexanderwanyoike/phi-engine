use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;

use phi_asset::AssetPlugin;
#[cfg(not(target_arch = "wasm32"))]
use phi_asset::AssetServer;
use phi_audio::AudioPlugin;
use phi_core::App;
#[cfg(not(target_arch = "wasm32"))]
use phi_core::Stage;
use phi_input::{InputMap, InputPlugin};
use phi_render::{DisplaySettings, GraphicsSettings, RenderPlugin, RenderSettings};
use phi_scene::{
    check_scene_file, load_scene_into_world, PostProcessSettings, SceneDocument, SceneFileError,
    SceneLibrary, SceneLoadError, ScenePlugin,
};
use phi_script::{ScriptPlugin, ScriptSource};
use phi_ui::{UiFontError, UiFonts, UiPlugin};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[cfg(not(target_arch = "wasm32"))]
use crate::names_file::report_names_file_update;
#[cfg(not(target_arch = "wasm32"))]
use crate::names_watch::NamesWatch;
#[cfg(not(target_arch = "wasm32"))]
use crate::project_sources::ProjectSources;
use crate::window::WindowConfig;

/// The name of the manifest file of a project.
pub const MANIFEST_FILE: &str = "phi.toml";

#[derive(Debug, Error)]
// The live_tools feature adds variants.
#[non_exhaustive]
pub enum ProjectError {
    #[error("failed to read the project file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse {path}: {source}")]
    Toml {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("failed to load entry scene: {0}")]
    Scene(#[from] SceneLoadError),
    #[error("the project has no scene file {0}")]
    MissingScene(String),
    #[error(transparent)]
    SceneFile(#[from] SceneFileError),
    #[error("the entry scene in phi.toml is not valid: {0}")]
    EntryScene(#[source] SceneFileError),
    #[error("the project has no font file {0}, which phi.toml lists")]
    MissingFont(String),
    #[cfg(feature = "live_tools")]
    #[error("failed to start the RPC server: {0}")]
    Rpc(#[source] std::io::Error),
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    #[error(transparent)]
    Render(#[from] phi_render_wgpu::RenderError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    CpuRender(#[from] phi_render_cpu::CpuRenderError),
    #[error(transparent)]
    Host(#[from] crate::host_error::HostError),
    #[error("a script failed: {0}")]
    Script(String),
    #[error(transparent)]
    Font(#[from] UiFontError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    ScriptTools(phi_script::ScriptError),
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
    "scenes/main.scn".to_string()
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
    /// Font files that the interface adds to its bundled fonts, as paths in the project with `/`
    /// between the parts.
    #[serde(default)]
    pub fonts: Vec<String>,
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
    #[serde(default)]
    pub display: DisplaySettings,
    #[serde(default)]
    pub render: RenderSettings,
    #[serde(default)]
    pub graphics: GraphicsSettings,
}

/// A project in memory: its manifest, its scenes and font files by path, and the place of its scripts.
#[derive(Debug, Clone)]
pub struct LoadedProject {
    pub manifest: ProjectManifest,
    scenes: BTreeMap<String, SceneDocument>,
    /// The font files by path, in the order of `phi.toml`.
    fonts: Vec<(String, Vec<u8>)>,
    scripts: ScriptSource,
    #[cfg(not(target_arch = "wasm32"))]
    project_dir: Option<PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    last_names_error: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    sound_paths: Option<phi_script::SoundPaths>,
}

impl LoadedProject {
    /// Reads the project files of a folder, writes its `phi-names.d.ts`, and watches its
    /// scripts for changes. It fails when a program that the scripts need, such as Bun, is
    /// missing or too old.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(project_dir: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let project_dir = project_dir.as_ref();
        let sources = ProjectSources::read(project_dir)?;
        let mut last_names_error = None;
        report_names_file_update(
            project_dir,
            sources.write_names_file(project_dir),
            &mut last_names_error,
        );
        let scripts =
            ScriptSource::Watched(project_dir.join(&sources.manifest.project.scripts_entry));
        scripts.require_tools().map_err(ProjectError::ScriptTools)?;
        let mut project = Self::from_sources(
            &sources.manifest_text,
            sources.scenes,
            sources.fonts,
            scripts,
        )?;
        project.project_dir = Some(project_dir.to_path_buf());
        project.last_names_error = last_names_error;
        project.sound_paths = Some(phi_script::SoundPaths::new(sources.assets));
        Ok(project)
    }

    /// Makes a project from the text of `phi.toml`, the text of its scenes and the bytes of its
    /// font files, by project path. The scenes must include the entry scene, and the fonts must
    /// include each font that `phi.toml` lists.
    pub fn from_sources(
        manifest: &str,
        scenes: BTreeMap<String, String>,
        mut fonts: BTreeMap<String, Vec<u8>>,
        scripts: ScriptSource,
    ) -> Result<Self, ProjectError> {
        let manifest = parse_manifest(manifest)?;
        let mut scenes: BTreeMap<String, SceneDocument> = scenes
            .into_iter()
            .map(|(path, text)| match serde_json::from_str(&text) {
                Ok(scene) => Ok((path, scene)),
                Err(source) => Err(SceneLoadError::Json {
                    path: PathBuf::from(path),
                    source,
                }),
            })
            .collect::<Result<_, _>>()?;
        if let Some(post_process) = manifest.post_process {
            for scene in scenes.values_mut() {
                scene.post_process = post_process;
            }
        }
        let fonts = manifest
            .ui
            .fonts
            .iter()
            .map(|path| match fonts.remove(path) {
                Some(data) => Ok((path.clone(), data)),
                None => Err(ProjectError::MissingFont(path.clone())),
            })
            .collect::<Result<_, _>>()?;
        let project = Self {
            manifest,
            scenes,
            fonts,
            scripts,
            #[cfg(not(target_arch = "wasm32"))]
            project_dir: None,
            #[cfg(not(target_arch = "wasm32"))]
            last_names_error: None,
            #[cfg(not(target_arch = "wasm32"))]
            sound_paths: None,
        };
        project.entry_scene()?;
        Ok(project)
    }

    fn entry_scene(&self) -> Result<&SceneDocument, ProjectError> {
        let path = &self.manifest.project.entry_scene;
        self.scenes
            .get(path)
            .ok_or_else(|| ProjectError::MissingScene(path.clone()))
    }

    /// The window of the game, with the project name as its title.
    pub fn window_config(&self) -> WindowConfig {
        WindowConfig {
            title: self.manifest.project.name.clone(),
            width: self.manifest.window.width,
            height: self.manifest.window.height,
        }
    }

    /// Instantiates a configured `phi_core::App` from this project manifest and loads its entry scene.
    pub fn build_app(&self, headless_audio: bool) -> Result<App, ProjectError> {
        let fonts = self
            .fonts
            .iter()
            .map(|(path, data)| (path.as_str(), data.as_slice()));
        let mut app = App::new();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(paths) = &self.sound_paths {
            app.insert_resource(paths.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &self.project_dir {
            let reader = phi_asset::DirReader::new(path).map_err(|source| ProjectError::Io {
                path: path.clone(),
                source,
            })?;
            app.insert_resource(AssetServer::new(reader));
        }
        app.insert_resource(UiFonts::with_fonts(fonts)?)
            .add_plugin(InputPlugin::with_map(self.manifest.input.clone()))
            .add_plugin(UiPlugin)
            .add_plugin(AssetPlugin)
            .add_plugin(ScenePlugin)
            .add_plugin(AudioPlugin {
                headless: headless_audio,
            })
            .add_plugin(ScriptPlugin::new(self.scripts.clone()))
            .add_plugin(RenderPlugin)
            .insert_resource(SceneLibrary::new(self.scenes.clone()))
            .insert_resource(self.manifest.display)
            .insert_resource(self.manifest.render)
            .insert_resource(self.manifest.graphics);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(folder) = self
            .project_dir
            .as_ref()
            .filter(|_| phi_script::is_typescript(Path::new(&self.manifest.project.scripts_entry)))
        {
            match NamesWatch::new(
                folder,
                &self.manifest.project.entry_scene,
                self.last_names_error.clone(),
                &mut app.world,
            ) {
                Ok(mut names) => {
                    app.add_system(Stage::PreUpdate, move |world| names.check(world));
                }
                Err(error) => {
                    tracing::warn!(%error, folder = %folder.display(), "Could not watch project files");
                }
            }
        }
        load_scene_into_world(&mut app.world, self.entry_scene()?);
        Ok(app)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl LoadedProject {
    /// Builds the app of a game window, with the settings file of the player.
    pub(crate) fn build_desktop_app(
        &self,
        headless_audio: bool,
        level: Option<phi_render::RenderPreference>,
    ) -> Result<App, ProjectError> {
        let mut app = self.build_app(headless_audio)?;
        crate::player_settings::apply_player_settings(&mut app.world, &self.manifest.project.name)?;
        let settings = app.world.resource_or_default::<RenderSettings>();
        if let Some(level) = level {
            settings.level = level;
        }
        Ok(app)
    }
}

pub(crate) fn parse_manifest(text: &str) -> Result<ProjectManifest, ProjectError> {
    let manifest: ProjectManifest = toml::from_str(text).map_err(|source| ProjectError::Toml {
        path: PathBuf::from(MANIFEST_FILE),
        source,
    })?;
    check_scene_file(&manifest.project.entry_scene).map_err(ProjectError::EntryScene)?;
    Ok(manifest)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use phi_render::RenderPreference;

    #[test]
    fn the_old_web_size_limit_does_not_stop_desktop_loading() {
        let manifest = parse_manifest("[project]\nname = 'Test'\n[web]\nmax_gzip_kb = 2000\n")
            .expect("the removed web setting does not affect game loading");
        assert_eq!(manifest.project.name, "Test");
    }

    #[test]
    fn the_input_plugin_is_first_so_each_fixed_step_starts_with_the_input_step() {
        let project = LoadedProject::load(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden"),
        )
        .unwrap();
        let app = project.build_app(true).unwrap();
        // The systems of a stage run in the order that the plugins add them.
        assert_eq!(app.registered_plugins().first(), Some(&"phi_input"));
    }

    #[test]
    fn a_desktop_app_accepts_the_basic_rendering_level() {
        let project = LoadedProject::load(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden"),
        )
        .unwrap();
        let app = project
            .build_desktop_app(true, Some(RenderPreference::Basic))
            .expect("Basic is a desktop rendering level");
        assert_eq!(
            app.world
                .get_resource::<RenderSettings>()
                .expect("render settings")
                .level,
            RenderPreference::Basic
        );
    }
}
