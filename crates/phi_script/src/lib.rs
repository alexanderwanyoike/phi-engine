//! Object-oriented TypeScript Component scripting runtime plugin for Phi Engine.
//!
//! Executes Unity/Godot-style `Component` classes (`onStart`, `onFixedUpdate`, `onUpdate`,
//! `onDestroy`) cleanly across `Stage::FixedUpdate` and `Stage::Update`, backed by embedded
//! QuickJS on desktop, with multi-file hot-reload. The WebAssembly build has no script host
//! yet, so it does not run scripts.

#[cfg(not(target_arch = "wasm32"))]
mod bridge;
mod protocol;
#[cfg(not(target_arch = "wasm32"))]
mod quickjs_host;
#[cfg(not(target_arch = "wasm32"))]
mod session;
mod transpile;

use std::path::PathBuf;
use std::time::SystemTime;

use phi_core::{App, Plugin, Stage, World};
use thiserror::Error;

#[cfg(not(target_arch = "wasm32"))]
use crate::quickjs_host::QuickJsHost;
#[cfg(not(target_arch = "wasm32"))]
use crate::session::ScriptSession;
use crate::transpile::{bundle_script, latest_script_mtime};

#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("I/O error reading script {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("TypeScript bundling failed: {0}")]
    Transpile(String),
    #[error("JavaScript runtime error: {0}")]
    Runtime(String),
    #[error("{}", protocol::mismatch_message(*found))]
    ProtocolMismatch { found: Option<u32> },
}

/// Live scripting runtime resource managed by `ScriptPlugin`.
pub struct ScriptRuntime {
    entry_path: Option<PathBuf>,
    last_modified: Option<SystemTime>,
    #[cfg(not(target_arch = "wasm32"))]
    session: Option<ScriptSession>,
    pub reload_count: u32,
    last_error: Option<String>,
    /// The first error since the last successful load. It is usually the cause of the later errors.
    first_error: Option<String>,
}

impl ScriptRuntime {
    pub fn from_file(path: impl Into<PathBuf>) -> Self {
        Self {
            entry_path: Some(path.into()),
            last_modified: None,
            #[cfg(not(target_arch = "wasm32"))]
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

    pub fn check_hot_reload(&mut self, world: &mut World) {
        let Some(path) = self.entry_path.clone() else {
            return;
        };
        let Some(modified) = latest_script_mtime(&path) else {
            return;
        };
        if self.last_modified == Some(modified) && self.reload_count > 0 {
            return;
        }

        match bundle_script(&path) {
            Ok(js) => {
                #[cfg(not(target_arch = "wasm32"))]
                match QuickJsHost::new(&js) {
                    Ok(host) => {
                        if let Some(old) = self.session.take() {
                            old.despawn_spawned(world);
                        }
                        self.session = Some(ScriptSession::new(host));
                        self.last_modified = Some(modified);
                        self.reload_count += 1;
                        self.last_error = None;
                        self.first_error = None;
                        tracing::info!(
                            path = %path.display(),
                            reload = self.reload_count,
                            "Loaded bundled TypeScript component runtime"
                        );
                    }
                    Err(err) => {
                        tracing::error!(%err, "Script runtime reload failed");
                        if let ScriptError::ProtocolMismatch { .. } = err {
                            // The game now has a package of another protocol, so the scripts of
                            // the old bundle stop too.
                            if let Some(old) = self.session.take() {
                                old.despawn_spawned(world);
                            }
                        }
                        self.record_error(err.to_string());
                        self.last_modified = Some(modified);
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let _ = (js, world);
                    self.last_modified = Some(modified);
                }
            }
            Err(err) => {
                tracing::error!(%err, "Script bundle failed");
                self.record_error(err.to_string());
                self.last_modified = Some(modified);
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn step_phase(&mut self, world: &mut World, phase: &'static str) {
        let Some(session) = &mut self.session else {
            return;
        };
        let Err(err) = session.step(world, phase) else {
            return;
        };
        tracing::error!(%err, phase, "Component script step failed");
        if let ScriptError::ProtocolMismatch { .. } = err {
            // Rust cannot read the commands of another protocol, so no later step runs.
            self.session = None;
        }
        self.record_error(err.to_string());
    }
}

/// Plugin executing OOP TypeScript `Component` classes across `FixedUpdate` and `Update`.
///
/// Only the desktop build adds the step systems, because only the desktop has a script host.
pub struct ScriptPlugin {
    pub entry_path: PathBuf,
}

impl ScriptPlugin {
    pub fn new(entry_path: impl Into<PathBuf>) -> Self {
        Self {
            entry_path: entry_path.into(),
        }
    }
}

impl Plugin for ScriptPlugin {
    fn name(&self) -> &'static str {
        "phi_script"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(ScriptRuntime::from_file(self.entry_path.clone()));

        app.add_system(Stage::PreUpdate, |world| {
            let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
                return;
            };
            rt.check_hot_reload(world);
            world.insert_resource(rt);
        });

        #[cfg(not(target_arch = "wasm32"))]
        {
            app.add_system(Stage::FixedUpdate, |world| {
                let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
                    return;
                };
                rt.step_phase(world, "fixed_update");
                world.insert_resource(rt);
            });

            app.add_system(Stage::Update, |world| {
                let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
                    return;
                };
                rt.step_phase(world, "update");
                world.insert_resource(rt);
            });
        }
    }
}
