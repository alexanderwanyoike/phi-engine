use std::collections::{BTreeMap, BTreeSet};
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;

use phi_asset::{AssetPath, AssetPlugin, AssetServer};
use phi_audio::{AudioPlugin, AudioSettings};
use phi_core::App;
#[cfg(not(target_arch = "wasm32"))]
use phi_core::Stage;
use phi_input::{InputMap, InputPlugin};
use phi_physics::{Physics2DPlugin, Physics3DPlugin, PhysicsSettings};
use phi_render::{DisplaySettings, GraphicsSettings, RenderPlugin};
use phi_scene::{
    check_scene_file, load_scene_into_world, parse_scene_json, PrefabDocument, PrefabLibrary,
    PrefabLibraryError, PrefabPlacementError, RenderTextures, SceneDocument, SceneError,
    SceneFileError, SceneLibrary, SceneLoadError, ScenePhysicsError, ScenePlugin,
    ScenePrepareError,
};
use phi_script::{ScriptPlugin, ScriptSource};
use phi_ui::{UiFontError, UiFonts, UiPlugin};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::manifest_error::ManifestError;
use crate::manifest_value::read_manifest;
#[cfg(not(target_arch = "wasm32"))]
use crate::names_file::report_names_file_update;
use crate::player_settings::{use_player_settings, StartSettings, SETTINGS_ACTIONS};
#[cfg(not(target_arch = "wasm32"))]
use crate::project_sources::ProjectSources;
#[cfg(not(target_arch = "wasm32"))]
use crate::project_watch::ProjectWatch;
use crate::window::WindowConfig;
use crate::{PluginsMeta, ProjectRenderSettings};

/// The name of the manifest file of a project.
pub const MANIFEST_FILE: &str = "phi.toml";

#[derive(Debug, Error)]
// The live_tools feature adds variants.
#[non_exhaustive]
pub enum ProjectError {
    #[error("invalid texture link in {path}: {source}")]
    TextureLink {
        path: String,
        #[source]
        source: phi_scene::TextureLinkError,
    },
    #[error("invalid texture camera in {path}: {source}")]
    TextureCamera {
        path: String,
        #[source]
        source: phi_scene::TextureCameraError,
    },
    #[error("invalid view layer in {path}: {source}")]
    ViewLayer {
        path: String,
        #[source]
        source: phi_scene::ViewLayerError,
    },
    #[error("cannot read animation clip names in {path}: {source}")]
    ClipNames {
        path: String,
        #[source]
        source: phi_scene::GltfClipNamesError,
    },
    #[error("cannot read the emitter names: {0}")]
    EmitterNames(#[source] phi_asset::AssetError),
    #[error("cannot read the material kinds: {0}")]
    MaterialKinds(#[source] phi_asset::AssetError),
    #[error("cannot read the bone names in {path}: {source}")]
    BoneNames {
        path: String,
        #[source]
        source: phi_scene::GltfClipNamesError,
    },
    #[error("failed to read the project file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error("failed to load entry scene: {0}")]
    Scene(#[from] SceneLoadError),
    #[error("the project has no scene file {0}")]
    MissingScene(String),
    #[error("invalid [post_process] settings in phi.toml: {0}")]
    PostProcess(#[source] SceneError),
    #[error(transparent)]
    SceneFile(#[from] SceneFileError),
    #[error("the entry scene in phi.toml is not valid: {0}")]
    EntryScene(#[source] SceneFileError),
    #[error("failed to parse prefab JSON {path}: {source}")]
    PrefabJson {
        path: String,
        #[source]
        source: phi_scene::JsonFileError,
    },
    #[error("invalid prefab physics in {path}: {source}")]
    PrefabPhysics {
        path: String,
        #[source]
        source: ScenePhysicsError,
    },
    #[error(transparent)]
    PrefabLibrary(#[from] PrefabLibraryError),
    #[error("scene {scene} needs the missing prefab {prefab}")]
    MissingPrefab { scene: String, prefab: String },
    #[error("document {scene} needs the missing asset {path}")]
    MissingAsset { scene: String, path: String },
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    AssetWait(#[from] phi_asset::WaitError),
    #[cfg(target_arch = "wasm32")]
    #[error("cannot wait for the entry scene assets: {0}")]
    AssetWait(String),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(
        "phi run --frames waits for the loads that Assets.preload holds before each frame: {0}"
    )]
    FrameLoadWait(#[source] phi_asset::WaitError),
    #[error("cannot place scene {scene}: {source}")]
    ScenePlacement {
        scene: String,
        #[source]
        source: SceneError,
    },
    #[error("scene {scene} has an invalid prefab placement: {source}")]
    PrefabPlacement {
        scene: String,
        #[source]
        source: PrefabPlacementError,
    },
    #[error("the project has no font file {0}, which phi.toml lists")]
    MissingFont(String),
    #[error(
        "phi.toml [ui] fonts: {0} needs a path in the project that ends in .ttf or .otf, such as \
         fonts/Bangers-Regular.ttf."
    )]
    FontPath(String),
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
pub struct UiMeta {
    /// Font files that the interface adds to its bundled fonts, as paths in the project with `/`
    /// between the parts.
    #[serde(default)]
    pub fonts: Vec<String>,
}

/// Declarative game project manifest loaded from `<game_dir>/phi.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifest {
    pub project: ProjectMeta,
    #[serde(default)]
    pub window: WindowMeta,
    #[serde(default)]
    pub post_process: Option<phi_scene::PostProcessPatch>,
    #[serde(default)]
    pub input: InputMap,
    #[serde(default)]
    pub ui: UiMeta,
    #[serde(default)]
    pub display: DisplaySettings,
    #[serde(default)]
    pub render: ProjectRenderSettings,
    #[serde(default)]
    pub render_textures: RenderTextures,
    #[serde(default)]
    pub graphics: GraphicsSettings,
    #[serde(default)]
    pub physics: PhysicsSettings,
    #[serde(default)]
    pub audio: AudioSettings,
    #[serde(default)]
    pub plugins: PluginsMeta,
}

/// The manifest, scenes, prefabs, fonts and script source of a project in memory.
#[derive(Debug, Clone)]
pub struct LoadedProject {
    pub manifest: ProjectManifest,
    scenes: BTreeMap<String, SceneDocument>,
    prefabs: PrefabLibrary,
    /// The font files by path, in the order of `phi.toml`.
    fonts: Vec<(String, Vec<u8>)>,
    scripts: ScriptSource,
    #[cfg(not(target_arch = "wasm32"))]
    last_names_error: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    project_dir: Option<PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    sound_paths: Option<phi_script::SoundPaths>,
}

/// Parses the text of the prefab file at `path`.
pub(crate) fn parse_prefab(path: &str, text: &str) -> Result<PrefabDocument, ProjectError> {
    phi_scene::parse_prefab_json(text.as_bytes()).map_err(|source| ProjectError::PrefabJson {
        path: path.to_owned(),
        source,
    })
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
            sources
                .write_names_file(project_dir)
                .map(|report| report.state),
            &mut last_names_error,
        );
        let scripts =
            ScriptSource::Watched(project_dir.join(&sources.manifest.project.scripts_entry));
        scripts.require_tools().map_err(ProjectError::ScriptTools)?;
        let mut project = Self::from_sources(
            &sources.manifest_text,
            sources.scenes,
            sources.prefabs,
            sources.fonts,
            scripts,
        )?;
        project.check_asset_files(project_dir, &sources.assets)?;
        project.project_dir = Some(project_dir.to_path_buf());
        project.last_names_error = last_names_error;
        project.sound_paths = Some(phi_script::SoundPaths::new(sources.assets));
        Ok(project)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn check_asset_files(
        &self,
        project_dir: &Path,
        available: &BTreeSet<String>,
    ) -> Result<(), ProjectError> {
        self.check_asset_paths(|document, mut paths| {
            // A game material has a built-in fallback if its file fails to load.
            paths.retain(|path| path.kind() != Ok(phi_asset::AssetKind::Material));
            crate::asset_files_check::check_paths(project_dir, document, paths.iter().cloned())?;
            crate::asset_files_check::check_list(available, document, paths)
        })
    }

    /// Checks that every asset in every scene and prefab has a file in the project list.
    pub fn check_assets(&self, available: &BTreeSet<String>) -> Result<(), ProjectError> {
        self.check_asset_paths(|document, paths| {
            crate::asset_files_check::check_list(available, document, paths)
        })
    }

    fn check_asset_paths(
        &self,
        mut check: impl FnMut(&str, BTreeSet<AssetPath>) -> Result<(), ProjectError>,
    ) -> Result<(), ProjectError> {
        let effects = &self.manifest.render.screen_effects;
        if !effects.is_empty() {
            check(
                MANIFEST_FILE,
                effects
                    .iter()
                    .map(|path| path.asset_path().clone())
                    .collect(),
            )?;
        }
        if let Some(path) = &self.manifest.render.default_material {
            check(MANIFEST_FILE, [path.asset_path().clone()].into())?;
        }
        for (scene_path, scene) in &self.scenes {
            let paths = scene
                .asset_paths(&self.prefabs, &self.manifest.physics.layers)
                .map_err(|error| prefab_error(scene_path, error))?;
            check(scene_path, paths)?;
        }
        for (path, prefab) in self.prefabs.iter() {
            check(path, prefab.asset_paths())?;
        }
        Ok(())
    }

    /// Makes a project from the manifest, scene and prefab text, and font bytes.
    ///
    /// # Errors
    ///
    /// Gives an error for invalid text or prefab paths, a missing entry scene, or a missing font.
    pub fn from_sources(
        manifest: &str,
        scenes: BTreeMap<String, String>,
        prefabs: BTreeMap<String, String>,
        mut fonts: BTreeMap<String, Vec<u8>>,
        scripts: ScriptSource,
    ) -> Result<Self, ProjectError> {
        let manifest = parse_manifest(manifest)?;
        let mut scenes: BTreeMap<String, SceneDocument> = scenes
            .into_iter()
            .map(|(path, text)| match parse_scene_json(text.as_bytes()) {
                Ok(scene) => Ok((path, scene)),
                Err(source) => Err(SceneLoadError::Json {
                    path: PathBuf::from(path),
                    source,
                }),
            })
            .collect::<Result<_, _>>()?;
        for (path, scene) in &scenes {
            scene
                .validate_texture_cameras(&manifest.render_textures)
                .map_err(|source| ProjectError::TextureCamera {
                    path: path.clone(),
                    source,
                })?;
            scene
                .validate_texture_links(&manifest.render_textures)
                .map_err(|source| ProjectError::TextureLink {
                    path: path.clone(),
                    source,
                })?;
            scene
                .validate_view_layers(&manifest.render.view_layers)
                .map_err(|source| ProjectError::ViewLayer {
                    path: path.clone(),
                    source,
                })?;
            scene
                .validate_physics(&manifest.physics.layers)
                .map_err(|source| SceneLoadError::Physics {
                    path: PathBuf::from(path),
                    source,
                })?;
        }
        if let Some(post_process) = &manifest.post_process {
            for scene in scenes.values_mut() {
                post_process
                    .apply(&mut scene.post_process)
                    .map_err(ProjectError::PostProcess)?;
            }
        }
        let prefabs: BTreeMap<String, PrefabDocument> = prefabs
            .into_iter()
            .map(|(path, text)| parse_prefab(&path, &text).map(|prefab| (path, prefab)))
            .collect::<Result<_, _>>()?;
        for (path, prefab) in &prefabs {
            prefab
                .validate_texture_cameras(&manifest.render_textures)
                .map_err(|source| ProjectError::TextureCamera {
                    path: path.clone(),
                    source,
                })?;
            prefab
                .validate_texture_links(&manifest.render_textures)
                .map_err(|source| ProjectError::TextureLink {
                    path: path.clone(),
                    source,
                })?;
            prefab
                .validate_view_layers(&manifest.render.view_layers)
                .map_err(|source| ProjectError::ViewLayer {
                    path: path.clone(),
                    source,
                })?;
            prefab
                .validate_physics(&manifest.physics.layers)
                .map_err(|source| ProjectError::PrefabPhysics {
                    path: path.clone(),
                    source,
                })?;
        }
        let prefabs = PrefabLibrary::new(prefabs)?;
        for (path, scene) in &scenes {
            scene
                .check_prefabs(
                    &prefabs,
                    &manifest.physics.layers,
                    &manifest.render_textures,
                )
                .map_err(|error| prefab_error(path, error))?;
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
            prefabs,
            fonts,
            scripts,
            #[cfg(not(target_arch = "wasm32"))]
            last_names_error: None,
            #[cfg(not(target_arch = "wasm32"))]
            project_dir: None,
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

    /// Builds the desktop game after the entry scene's assets have finished loading.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn build_app(&self, headless_audio: bool) -> Result<App, ProjectError> {
        let server = if let Some(path) = &self.project_dir {
            let reader = phi_asset::DirReader::new(path).map_err(|source| ProjectError::Io {
                path: path.clone(),
                source,
            })?;
            AssetServer::new(reader)
        } else {
            AssetServer::default()
        };
        self.build_app_with_assets(headless_audio, server)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn build_app_with_assets(
        &self,
        headless_audio: bool,
        server: AssetServer,
    ) -> Result<App, ProjectError> {
        let mut app = self.prepare_app(headless_audio, server)?;
        let server = app.world.resource_or_default::<AssetServer>();
        server.complete_held()?;
        self.load_entry_scene(&mut app)?;
        Ok(app)
    }

    /// Builds the browser game without blocking the page while its assets load.
    #[cfg(target_arch = "wasm32")]
    pub async fn build_app(&self, headless_audio: bool) -> Result<App, ProjectError> {
        self.build_app_with_assets(headless_audio, AssetServer::default())
            .await
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn build_app_with_assets(
        &self,
        headless_audio: bool,
        server: AssetServer,
    ) -> Result<App, ProjectError> {
        let mut app = self.prepare_app(headless_audio, server)?;
        crate::web_asset_wait::wait_for_assets(&mut app).await?;
        self.load_entry_scene(&mut app)?;
        Ok(app)
    }

    fn prepare_app(&self, headless_audio: bool, server: AssetServer) -> Result<App, ProjectError> {
        let fonts = self
            .fonts
            .iter()
            .map(|(path, data)| (path.as_str(), data.as_slice()));
        let start = StartSettings::from(&self.manifest);
        let mut app = App::new();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(paths) = &self.sound_paths {
            app.insert_resource(paths.clone());
        }
        app.insert_resource(server)
            .insert_resource(UiFonts::with_fonts(fonts)?)
            .add_plugin(AssetPlugin)
            .add_plugin(InputPlugin::with_map(self.manifest.input.clone()))
            .add_plugin(UiPlugin)
            .add_plugin(ScenePlugin)
            .insert_resource(self.manifest.audio.clone())
            .add_plugin(AudioPlugin {
                headless: headless_audio,
            })
            .insert_resource(self.manifest.physics.clone())
            .add_plugin(Physics3DPlugin)
            .add_plugin(Physics2DPlugin)
            .add_plugin(ScriptPlugin::new(self.scripts.clone()))
            .add_plugin(phi_animation::AnimationPlugin);
        if self.manifest.plugins.ragdoll {
            app.add_plugin(phi_ragdoll::RagdollPlugin);
        }
        if self.manifest.plugins.cloth {
            app.add_plugin(phi_cloth::ClothPlugin);
        }
        app.add_plugin(phi_particles::ParticlesPlugin)
            .add_plugin(RenderPlugin)
            .insert_resource(SceneLibrary::new(self.scenes.clone()))
            .insert_resource(self.prefabs.clone())
            .insert_resource(start.display_control())
            .insert_resource(self.manifest.render.settings())
            .insert_resource(self.manifest.render.view_layers.clone())
            .insert_resource(self.manifest.render_textures.clone())
            .insert_resource(self.manifest.graphics)
            .insert_resource(start)
            .insert_resource(SETTINGS_ACTIONS);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(folder) = &self.project_dir {
            match ProjectWatch::new(
                folder,
                &self.manifest.project.entry_scene,
                &self.manifest.project.scripts_entry,
                self.last_names_error.clone(),
                &mut app.world,
            ) {
                Ok(mut watch) => {
                    app.add_system(Stage::PreUpdate, move |world| watch.check(world));
                }
                Err(error) => {
                    tracing::warn!(%error, folder = %folder.display(), "Could not watch project files");
                }
            }
        }
        let mut paths = self
            .entry_scene()?
            .asset_paths(&self.prefabs, &self.manifest.physics.layers)
            .map_err(|error| prefab_error(&self.manifest.project.entry_scene, error))?;
        if let Some(path) = &self.manifest.render.default_material {
            paths.insert(path.asset_path().clone());
            let file = app
                .world
                .resource_or_default::<AssetServer>()
                .load(&path.asset_path().to_string())
                .map_err(|error| ProjectError::ScenePlacement {
                    scene: MANIFEST_FILE.to_owned(),
                    source: SceneError::from(error),
                })?;
            app.insert_resource(phi_scene::DefaultMaterial(file));
        }
        let effects = &self.manifest.render.screen_effects;
        paths.extend(effects.iter().map(|path| path.asset_path().clone()));
        app.insert_resource(phi_scene::ProjectScreenEffects(effects.clone()));
        app.world.resource_or_default::<AssetServer>().hold(paths);
        Ok(app)
    }

    fn load_entry_scene(&self, app: &mut App) -> Result<(), ProjectError> {
        load_scene_into_world(&mut app.world, self.entry_scene()?).map_err(
            |error| match error {
                ScenePrepareError::TextureLink(source) => ProjectError::TextureLink {
                    path: self.manifest.project.entry_scene.clone(),
                    source,
                },
                ScenePrepareError::TextureCamera(source) => ProjectError::TextureCamera {
                    path: self.manifest.project.entry_scene.clone(),
                    source,
                },
                ScenePrepareError::ViewLayer(source) => ProjectError::ViewLayer {
                    path: self.manifest.project.entry_scene.clone(),
                    source,
                },
                ScenePrepareError::Physics(source) => ProjectError::from(SceneLoadError::Physics {
                    path: PathBuf::from(&self.manifest.project.entry_scene),
                    source,
                }),
                ScenePrepareError::Sprite(source) => ProjectError::ScenePlacement {
                    scene: self.manifest.project.entry_scene.clone(),
                    source: source.into(),
                },
                ScenePrepareError::Markers(source) => ProjectError::ScenePlacement {
                    scene: self.manifest.project.entry_scene.clone(),
                    source: SceneError::Markers(source),
                },
                ScenePrepareError::Assets(source) => ProjectError::ScenePlacement {
                    scene: self.manifest.project.entry_scene.clone(),
                    source,
                },
                ScenePrepareError::Prefab(source) => {
                    prefab_error(&self.manifest.project.entry_scene, source)
                }
            },
        )?;
        app.world.insert_resource(phi_scene::SceneSourcePath(
            self.manifest.project.entry_scene.clone(),
        ));
        Ok(())
    }
}

fn prefab_error(scene: &str, error: PrefabPlacementError) -> ProjectError {
    match error {
        PrefabPlacementError::Lookup {
            source: PrefabLibraryError::Missing(prefab),
            ..
        } => ProjectError::MissingPrefab {
            scene: scene.to_owned(),
            prefab,
        },
        source => ProjectError::PrefabPlacement {
            scene: scene.to_owned(),
            source,
        },
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl LoadedProject {
    /// Builds the app of a game window, with the settings and the saves of the player.
    pub(crate) fn build_window_app(
        &self,
        options: &crate::RunOptions,
    ) -> Result<App, ProjectError> {
        let mut app = self.build_app(false)?;
        let name = &self.manifest.project.name;
        match &options.saves {
            Some(folder) => crate::player_files::open_files_in(&mut app.world, folder, name),
            None => crate::player_files::open_player_files(&mut app.world, name),
        }
        use_player_settings(&mut app.world);
        override_render_level(&mut app, options.level);
        Ok(app)
    }

    /// Builds the app of a run with no window. It does not look for the settings and the
    /// saves of the player, so a test or an agent gets the same game on each computer. It uses
    /// only the folder of the options.
    pub fn build_headless_app(&self, options: &crate::RunOptions) -> Result<App, ProjectError> {
        let mut app = self.build_app(true)?;
        if let Some(folder) = &options.saves {
            let name = &self.manifest.project.name;
            crate::player_files::open_files_in(&mut app.world, folder, name);
        }
        use_player_settings(&mut app.world);
        override_render_level(&mut app, options.level);
        Ok(app)
    }
}

#[cfg(target_arch = "wasm32")]
impl LoadedProject {
    /// Gives the app the saves and the settings that the player has in this page. Call it before
    /// the window host starts, so that the first script step and the first frame have them.
    pub fn use_page_storage(&self, app: &mut App) {
        let target = phi_storage::StorageTarget::Browser;
        let storage = phi_storage::Storage::open(target, &self.manifest.project.name);
        app.insert_resource(storage);
        use_player_settings(&mut app.world);
    }
}

/// Applies the render level of the command line, which is for one run.
#[cfg(not(target_arch = "wasm32"))]
fn override_render_level(app: &mut App, level: Option<phi_render::RenderPreference>) {
    if let Some(level) = level {
        crate::render_level_option::use_level_option(&mut app.world, level);
    }
}

pub(crate) fn parse_manifest(text: &str) -> Result<ProjectManifest, ProjectError> {
    let manifest: ProjectManifest = read_manifest(text)?;
    check_scene_file(&manifest.project.entry_scene).map_err(ProjectError::EntryScene)?;
    for font in &manifest.ui.fonts {
        check_font_path(font)?;
    }
    Ok(manifest)
}

/// The web build writes each font to its path under `game/`, so a path in the project also keeps
/// the font in the output folder.
fn check_font_path(font: &str) -> Result<(), ProjectError> {
    let is_font = |path: &phi_asset::ProjectPath| {
        path.as_path()
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("ttf") || extension.eq_ignore_ascii_case("otf")
            })
    };
    match phi_asset::ProjectPath::new(font) {
        Ok(path) if is_font(&path) => Ok(()),
        _ => Err(ProjectError::FontPath(font.to_owned())),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use phi_render::{RenderPreference, RenderSettings};

    #[test]
    fn a_slow_load_in_frame_steps_says_that_frames_wait_for_preloads() {
        let error = ProjectError::FrameLoadWait(phi_asset::WaitError::Timeout(
            std::time::Duration::from_secs(30),
        ));
        assert_eq!(
            error.to_string(),
            "phi run --frames waits for the loads that Assets.preload holds before each frame: \
             the asset loads did not end in 30s"
        );
    }

    fn manifest_with_font(font: &str) -> Result<ProjectManifest, ProjectError> {
        parse_manifest(&format!(
            "[project]\nname = 'Test'\n[ui]\nfonts = ['{font}']\n"
        ))
    }

    #[test]
    fn a_font_path_outside_the_project_or_with_no_font_extension_is_an_error() {
        for font in [
            "../shared/Bangers.ttf",
            "/fonts/Bangers.ttf",
            "./fonts/Bangers.ttf",
            "fonts/../Bangers.ttf",
            "fonts/readme.txt",
            "fonts/Bangers",
            "",
        ] {
            let error = manifest_with_font(font).expect_err(font);
            assert_eq!(
                error.to_string(),
                format!(
                    "phi.toml [ui] fonts: {font} needs a path in the project that ends in .ttf \
                     or .otf, such as fonts/Bangers-Regular.ttf."
                )
            );
        }
    }

    #[test]
    fn a_ttf_or_otf_path_in_the_project_is_a_font_path_in_any_case() {
        for font in [
            "fonts/Bangers-Regular.ttf",
            "Exo2.otf",
            "fonts/UPPER.TTF",
            "a/b/c.Otf",
        ] {
            let manifest = manifest_with_font(font).expect(font);
            assert_eq!(manifest.ui.fonts, [font]);
        }
    }

    #[test]
    fn the_asset_plugin_sets_the_loading_pause_before_input() {
        let project = LoadedProject::load(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden"),
        )
        .unwrap();
        let app = project.build_app(true).unwrap();
        // The systems of a stage run in the order that the plugins add them.
        assert_eq!(&app.registered_plugins()[..2], &["phi_asset", "phi_input"]);
    }

    #[test]
    fn the_particles_run_after_the_clips_and_before_the_render_extract() {
        let project = LoadedProject::load(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden"),
        )
        .unwrap();
        let app = project.build_app(true).unwrap();
        let plugins = app.registered_plugins();
        let position = |name: &str| plugins.iter().position(|plugin| *plugin == name);
        let particles = position("phi_particles").expect("the app has the particles plugin");
        assert!(position("phi_animation") < Some(particles));
        assert!(Some(particles) < position("phi_render"));
    }

    #[test]
    fn a_desktop_app_accepts_the_basic_rendering_level() {
        let project = LoadedProject::load(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden"),
        )
        .unwrap();
        let app = project
            .build_headless_app(&crate::RunOptions {
                level: Some(RenderPreference::Basic),
                saves: None,
            })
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
