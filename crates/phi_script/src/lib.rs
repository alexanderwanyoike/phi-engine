//! Object-oriented TypeScript Component scripting runtime plugin for Phi Engine.
//!
//! Executes Unity/Godot-style `Component` classes (`onStart`, `onFixedUpdate`, `onUpdate`,
//! `onDestroy`) cleanly across `Stage::FixedUpdate` and `Stage::Update`, backed by embedded
//! QuickJS on desktop, with multi-file hot-reload. In a browser, the scripts run in the
//! JavaScript engine of the page. Each target compiles one script host.

mod animation_catalog;
mod animation_layer_commands;
mod apply_display;
mod asset_preload;
mod asset_revisions;
mod asset_states;
mod audio_commands;
mod bridge;
#[cfg(target_arch = "wasm32")]
mod browser_host;
#[cfg(not(target_arch = "wasm32"))]
mod bun;
#[cfg(not(target_arch = "wasm32"))]
mod bundle_style;
mod command_error;
mod command_payload;
mod commonjs_shim;
mod display_call_error;
mod display_calls;
mod entity_write;
mod image_sizes;
mod mesh_wire;
#[cfg(target_arch = "wasm32")]
mod page_scripts;
mod particle_commands;
mod phase_calls;
mod physics_calls;
mod play_animation;
mod prefab_snapshots;
mod protocol;
#[cfg(not(target_arch = "wasm32"))]
mod quickjs_host;
mod quit_control;
mod removed_entities;
mod scene_change;
#[cfg(not(target_arch = "wasm32"))]
mod script_changes;
mod script_copies;
mod script_display;
mod script_phase;
mod script_rotation;
mod script_saves;
mod script_settings;
mod script_sounds;
mod script_source;
mod script_ui;
mod session;
mod sound_paths;
#[cfg(test)]
mod tests;
mod transform_sync;
#[cfg(not(target_arch = "wasm32"))]
mod transpile;
mod ui_command_error;
#[cfg(not(target_arch = "wasm32"))]
mod watched_scripts;
mod wire_animation;
mod wire_audio;
mod wire_body_pose;
mod wire_display;
mod wire_interpolated_pose;
mod wire_main_views;
mod wire_marker_event;
mod wire_particles;
mod wire_physics_data;
mod wire_physics_event;
mod wire_prefab;
mod wire_render_data;
mod wire_saves;
mod wire_sprite2d;
mod wire_texture_link;
mod wire_transforms;
mod wire_ui_create;
mod wire_vibration;
mod wire_view_data;
mod wire_viewport;
mod world_reads;

use phi_core::{App, Plugin, Stage, World};
use phi_storage::Storage;
use thiserror::Error;

#[cfg(target_arch = "wasm32")]
use crate::browser_host::BrowserHost as ScriptHost;
#[cfg(not(target_arch = "wasm32"))]
pub use crate::bun::require_bun;
#[cfg(not(target_arch = "wasm32"))]
pub use crate::bundle_style::BundleStyle;
use crate::command_error::CommandError;
pub use crate::commonjs_shim::COMMONJS_SHIM;
#[cfg(target_arch = "wasm32")]
use crate::page_scripts::PageScripts as ScriptLoader;
#[cfg(not(target_arch = "wasm32"))]
use crate::quickjs_host::QuickJsHost as ScriptHost;
pub use crate::quit_control::QuitControl;
use crate::scene_change::SceneChange;
#[cfg(not(target_arch = "wasm32"))]
pub use crate::script_changes::ScriptChanges;
use crate::script_phase::ScriptPhase;
pub use crate::script_source::ScriptSource;
use crate::session::ScriptSession;
pub use crate::sound_paths::SoundPaths;
#[cfg(not(target_arch = "wasm32"))]
pub use crate::transpile::{bundle_script, is_typescript};
#[cfg(not(target_arch = "wasm32"))]
use crate::watched_scripts::WatchedScripts as ScriptLoader;

#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("the scripts cannot load the scene: {0}")]
    ScenePhysics(#[from] phi_scene::ScenePhysicsError),
    #[error("script bundling failed: {0}")]
    Transpile(String),
    #[cfg(not(target_arch = "wasm32"))]
    #[error(
        "Phi needs Bun {} or later to bundle the scripts, and `bun` is not on PATH. Install Bun with the command for your system, then open a new terminal.\n  Linux and macOS: curl -fsSL https://bun.com/install | bash\n  Windows: powershell -c \"irm bun.sh/install.ps1|iex\"",
        bun::MIN_BUN_VERSION
    )]
    BunMissing,
    #[cfg(not(target_arch = "wasm32"))]
    #[error(
        "Phi needs Bun {} or later, and `bun --version` gives {found}. Run `bun upgrade`",
        bun::MIN_BUN_VERSION
    )]
    BunTooOld { found: String },
    #[cfg(not(target_arch = "wasm32"))]
    #[error("`bun --version` gives no version that Phi can read: {0}")]
    BunVersionUnknown(String),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("could not start Bun: {0}")]
    BunStart(#[source] std::io::Error),
    #[error("JavaScript runtime error: {0}")]
    Runtime(String),
    #[error("the scripts cannot change the scene: {0}")]
    PrefabPlacement(#[from] phi_scene::PrefabPlacementError),
    #[error("the scripts cannot change the scene: {0}")]
    ScenePlacement(#[from] phi_scene::SceneError),
    #[error("{}", protocol::mismatch_message(*found))]
    ProtocolMismatch { found: Option<u32> },
}

/// Loads a script bundle as a desktop game start does, and gives the same error for a bundle
/// that cannot load or that has another script protocol.
#[cfg(not(target_arch = "wasm32"))]
pub fn check_bundle(bundled_js: &str) -> Result<(), ScriptError> {
    ScriptHost::new(bundled_js).map(drop)
}

/// Live scripting runtime resource managed by `ScriptPlugin`.
pub struct ScriptRuntime {
    scripts: ScriptLoader,
    session: Option<ScriptSession>,
    pub reload_count: u32,
    last_error: Option<String>,
    /// The first error that can stop the game since the last successful load.
    first_error: Option<String>,
}

impl ScriptRuntime {
    pub fn new(source: ScriptSource) -> Self {
        Self {
            scripts: ScriptLoader::new(source),
            session: None,
            reload_count: 0,
            last_error: None,
            first_error: None,
        }
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn first_error(&self) -> Option<&str> {
        self.first_error.as_deref()
    }

    fn record_error(&mut self, error: String) {
        self.first_error.get_or_insert_with(|| error.clone());
        self.last_error = Some(error);
    }

    /// Starts a new session when the scripts changed. The entities that the old session
    /// spawned go away.
    pub fn check_hot_reload(&mut self, world: &mut World) {
        let Some(loaded) = self.scripts.new_host(world) else {
            return;
        };
        match loaded {
            Ok(host) => {
                self.stop_session(world);
                self.session = Some(ScriptSession::new(host));
                self.reload_count += 1;
                self.last_error = None;
                self.first_error = None;
            }
            Err(err) => {
                tracing::error!(%err, "Script runtime reload failed");
                if let ScriptError::ProtocolMismatch { .. } = err {
                    // The game now has a package of another protocol, so the scripts of the
                    // old bundle stop too.
                    self.stop_session(world);
                }
                self.record_error(err.to_string());
            }
        }
    }

    /// Removes the session and what its scripts made in the world.
    fn stop_session(&mut self, world: &mut World) {
        if let Some(old) = self.session.take() {
            old.stop(world);
        }
    }

    /// The session, while its scripts can run.
    fn running_session(&mut self) -> Option<&mut ScriptSession> {
        // Scripts that cannot reload stop at their first error, because no change can fix
        // them. Scripts that reload go on, so the developer sees each error until a fix.
        if !ScriptLoader::RELOADS && self.first_error.is_some() {
            return None;
        }
        self.session.as_mut()
    }

    pub(crate) fn step_phase(&mut self, world: &mut World, phase: ScriptPhase) {
        let Some(session) = self.running_session() else {
            return;
        };
        let result = session.step(world, phase);
        let source = world
            .get_resource::<phi_scene::SceneSourcePath>()
            .map(|source| source.0.as_str());
        self.record_step(phase, result, source);
    }

    /// Changes the scene if a script asked for it in the last frame.
    fn finish_scene_change(&mut self, world: &mut World) {
        let Some(mut change) = world.remove_resource::<SceneChange>() else {
            return;
        };
        match change.ready(world) {
            Ok(false) => {
                world.insert_resource(change);
                return;
            }
            Ok(true) => {}
            Err(error) => {
                self.record_step(ScriptPhase::EndScene, Err(error.into()), Some(&change.path));
                return;
            }
        }
        let Some(session) = self.running_session() else {
            return;
        };
        let revision = world.get_resource::<phi_scene::SceneRevision>().copied();
        let outgoing_source = world
            .get_resource::<phi_scene::SceneSourcePath>()
            .map(|source| source.0.clone());
        let result = session.change_scene(world, &change.scene);
        if revision != world.get_resource::<phi_scene::SceneRevision>().copied() {
            world.insert_resource(phi_scene::SceneSourcePath(change.path));
            self.record_step(ScriptPhase::EndScene, result, outgoing_source.as_deref());
        } else {
            self.record_step(ScriptPhase::EndScene, result, Some(&change.path));
        }
    }

    fn record_step(
        &mut self,
        phase: ScriptPhase,
        result: Result<Vec<CommandError>, ScriptError>,
        source: Option<&str>,
    ) {
        match result {
            Ok(command_errors) => {
                for error in command_errors {
                    if let CommandError::Lifecycle(message) = error {
                        let message = scene_diagnostic(source, message);
                        tracing::error!(error = %message, ?phase, "Script command failed");
                        #[cfg(target_arch = "wasm32")]
                        web_sys::console::error_1(&message.as_str().into());
                        self.last_error = Some(message);
                    } else {
                        tracing::error!(%error, ?phase, "Script command failed");
                        self.record_error(error.to_string());
                    }
                }
            }
            Err(err) => {
                let message = scene_diagnostic(source, err.to_string());
                tracing::error!(error = %message, ?phase, "Component script step failed");
                self.record_error(message);
            }
        }
    }
}

/// Runs an event phase only in a step with events of the resource `E`.
fn run_phase_when_events<E: 'static>(
    world: &mut World,
    phase: ScriptPhase,
    is_empty: impl Fn(&E) -> bool,
) {
    if world.get_resource::<E>().is_none_or(is_empty) {
        return;
    }
    let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
        return;
    };
    rt.step_phase(world, phase);
    world.insert_resource(rt);
}

fn scene_diagnostic(source: Option<&str>, message: String) -> String {
    match source {
        Some(path) => format!("{path}: {message}"),
        None => message,
    }
}

/// Plugin executing OOP TypeScript `Component` classes across `FixedUpdate` and `Update`.
pub struct ScriptPlugin {
    pub source: ScriptSource,
}

impl ScriptPlugin {
    pub fn new(source: ScriptSource) -> Self {
        Self { source }
    }
}

impl Plugin for ScriptPlugin {
    fn name(&self) -> &'static str {
        "phi_script"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(ScriptRuntime::new(self.source.clone()));
        app.world.resource_or_default::<QuitControl>();
        app.world.resource_or_default::<Storage>();

        app.add_system(Stage::PreUpdate, |world| {
            world.resource_or_default::<Storage>().poll();
        });

        app.add_system(Stage::PreUpdate, |world| {
            let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
                return;
            };
            rt.finish_scene_change(world);
            rt.check_hot_reload(world);
            world.insert_resource(rt);
        });

        app.add_system(Stage::FixedUpdate, |world| {
            let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
                return;
            };
            rt.step_phase(world, ScriptPhase::FixedUpdate);
            world.insert_resource(rt);
        });

        app.add_system(Stage::FixedPostUpdate, |world| {
            run_phase_when_events(
                world,
                ScriptPhase::Physics,
                |events: &phi_scene::PhysicsEvents| events.0.is_empty(),
            );
        });

        app.add_system(Stage::FixedLast, |world| {
            run_phase_when_events(
                world,
                ScriptPhase::Markers,
                |events: &phi_scene::MarkerEvents| events.0.is_empty(),
            );
        });

        app.add_system(Stage::Update, |world| {
            let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
                return;
            };
            rt.step_phase(world, ScriptPhase::Update);
            world.insert_resource(rt);
        });
    }
}
