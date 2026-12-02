//! Object-oriented TypeScript Component scripting runtime plugin for Phi Engine.
//!
//! Executes Unity/Godot-style `Component` classes (`onStart`, `onFixedUpdate`, `onUpdate`,
//! `onDestroy`) cleanly across `Stage::FixedUpdate` and `Stage::Update`, backed by embedded
//! QuickJS on desktop and browser-native JS on WebAssembly, with multi-file hot-reload.

mod bridge;
mod quickjs_host;
mod transpile;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

use phi_core::{App, Entity, Plugin, Stage, Time, World};
use phi_input::InputState;
use thiserror::Error;

use crate::bridge::{
    apply_runtime_commands, live_script_ids, serialize_world_entities, StepPayload,
};
#[cfg(not(target_arch = "wasm32"))]
use crate::quickjs_host::QuickJsHost;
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
}

/// Live scripting runtime resource managed by `ScriptPlugin`.
pub struct ScriptRuntime {
    entry_path: Option<PathBuf>,
    last_modified: Option<SystemTime>,
    #[cfg(not(target_arch = "wasm32"))]
    host: Option<QuickJsHost>,
    js_to_world: HashMap<i64, Entity>,
    world_to_js: HashMap<Entity, i64>,
    script_spawned: Vec<Entity>,
    next_world_js_id: i64,
    /// The scripts have accepted the world entities with IDs up to this one.
    last_accepted_id: i64,
    last_step_failed: bool,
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
            host: None,
            js_to_world: HashMap::new(),
            world_to_js: HashMap::new(),
            script_spawned: Vec::new(),
            next_world_js_id: 1,
            last_accepted_id: 0,
            last_step_failed: false,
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
                        for entity in self.script_spawned.drain(..) {
                            world.despawn(entity);
                        }
                        self.js_to_world.clear();
                        self.world_to_js.clear();
                        self.next_world_js_id = 1;
                        self.last_accepted_id = 0;
                        self.last_step_failed = false;
                        self.host = Some(host);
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

    pub fn step_phase(&mut self, world: &mut World, phase: &'static str) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(host) = &self.host {
            let time = world.get_resource::<Time>().copied().unwrap_or_default();
            let input = world
                .get_resource::<InputState>()
                .map(InputState::snapshot)
                .unwrap_or_default();

            let cmds_result = {
                let new_entities = serialize_world_entities(
                    world,
                    &mut self.world_to_js,
                    &mut self.js_to_world,
                    &mut self.next_world_js_id,
                    self.last_accepted_id,
                );
                let payload = StepPayload {
                    phase,
                    dt: time.delta,
                    fixed_dt: time.fixed_dt,
                    elapsed: time.elapsed,
                    frame: time.frame,
                    input,
                    new_entities,
                    live_ids: live_script_ids(world, &self.world_to_js),
                    last_step_failed: self.last_step_failed,
                };
                host.step(&payload)
            };

            self.last_step_failed = cmds_result.is_err();
            if cmds_result.is_ok() {
                self.last_accepted_id = self.next_world_js_id - 1;
            }
            match cmds_result {
                Ok(cmds) => apply_runtime_commands(
                    world,
                    &mut self.js_to_world,
                    &mut self.world_to_js,
                    &mut self.script_spawned,
                    cmds,
                ),
                Err(err) => {
                    tracing::error!(%err, phase, "Component script step failed");
                    self.record_error(err.to_string());
                }
            }
        }
    }
}

/// Plugin executing OOP TypeScript `Component` classes across `FixedUpdate` and `Update`.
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
