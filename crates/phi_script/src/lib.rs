//! TypeScript/JavaScript gameplay scripting plugin with multi-file bundling,
//! batched Rust↔JS command bridge, QuickJS desktop host, and live hot-reload.

mod commands;
mod quickjs_host;
mod transpile;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

use phi_core::{App, Entity, Plugin, Stage, Time, World};
use phi_input::InputState;
use thiserror::Error;

use crate::commands::apply_script_commands;
use crate::quickjs_host::FramePayload;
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
    handles: HashMap<u64, Entity>,
    initialized: bool,
    pub reload_count: u32,
    pub last_error: Option<String>,
}

impl ScriptRuntime {
    pub fn from_file(path: impl Into<PathBuf>) -> Self {
        Self {
            entry_path: Some(path.into()),
            last_modified: None,
            #[cfg(not(target_arch = "wasm32"))]
            host: None,
            handles: HashMap::new(),
            initialized: false,
            reload_count: 0,
            last_error: None,
        }
    }

    pub fn from_inline_js(js_source: &str) -> Result<Self, ScriptError> {
        #[cfg(not(target_arch = "wasm32"))]
        let host = Some(QuickJsHost::new(js_source)?);
        Ok(Self {
            entry_path: None,
            last_modified: None,
            #[cfg(not(target_arch = "wasm32"))]
            host,
            handles: HashMap::new(),
            initialized: false,
            reload_count: 1,
            last_error: None,
        })
    }

    fn check_hot_reload(&mut self, world: &mut World) {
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
                        for (_, entity) in self.handles.drain() {
                            world.despawn(entity);
                        }
                        self.host = Some(host);
                        self.last_modified = Some(modified);
                        self.initialized = false;
                        self.reload_count += 1;
                        self.last_error = None;
                        tracing::info!(
                            path = %path.display(),
                            reload = self.reload_count,
                            "Loaded bundled TypeScript/JS gameplay module"
                        );
                    }
                    Err(err) => {
                        tracing::error!(%err, "Script runtime reload failed");
                        self.last_error = Some(err.to_string());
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
                self.last_error = Some(err.to_string());
                self.last_modified = Some(modified);
            }
        }
    }

    fn tick(&mut self, world: &mut World) {
        self.check_hot_reload(world);

        let time = world.get_resource::<Time>().copied().unwrap_or_default();
        let input = world
            .get_resource::<InputState>()
            .map(|i| i.actions)
            .unwrap_or_default();
        let payload = FramePayload {
            dt: time.delta,
            time: time.elapsed,
            frame: time.frame,
            input,
        };

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(host) = &self.host {
            if !self.initialized {
                self.initialized = true;
                match host.call_hook("__phiInvokeInit", &payload) {
                    Ok(cmds) => apply_script_commands(&mut self.handles, world, cmds),
                    Err(err) => {
                        tracing::error!(%err, "Script onInit error");
                        self.last_error = Some(err.to_string());
                    }
                }
            }

            match host.call_hook("__phiInvokeUpdate", &payload) {
                Ok(cmds) => apply_script_commands(&mut self.handles, world, cmds),
                Err(err) => {
                    tracing::error!(%err, "Script onUpdate error");
                    self.last_error = Some(err.to_string());
                }
            }
        }
    }
}

/// Plugin enabling hot-reloading TypeScript/JS gameplay scripts.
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
        app.add_system(Stage::Update, |world| {
            let Some(mut rt) = world.remove_resource::<ScriptRuntime>() else {
                return;
            };
            rt.tick(world);
            world.insert_resource(rt);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phi_core::Transform2D;
    use phi_scene::ScenePlugin;

    #[test]
    fn quickjs_cjs_module_spawns_moves_and_updates_hud() {
        let mut app = App::new();
        app.add_plugin(ScenePlugin);
        let rt = ScriptRuntime::from_inline_js(
            r#"
            let hero = 0;
            let px = 0;
            module.exports.onInit = function(ctx) {
                hero = ctx.spawn({ name: "hero", x: 0, y: 0, color: [0.1, 0.9, 1.0, 1.0], emissive: 2.5, shape: "triangle" });
            };
            module.exports.onUpdate = function(ctx) {
                px += 6.0 * ctx.dt;
                ctx.setTransform(hero, px, 0, 0);
                ctx.setHud([{ x: -0.95, y: 0.9, width: 0.3, height: 0.04, fill: 0.75, color: [0.1, 1.0, 0.4, 1.0] }], "Wave 1");
            };
            "#,
        )
        .unwrap();
        app.insert_resource(rt);
        app.add_system(Stage::Update, |world| {
            let mut rt = world.remove_resource::<ScriptRuntime>().unwrap();
            rt.tick(world);
            world.insert_resource(rt);
        });

        app.step_frames(10, 0.1);
        assert_eq!(app.world.entity_count(), 1);
        let (_, tr) = app.world.query::<Transform2D>()[0];
        assert!((tr.position.x - 6.0).abs() < 0.01);
        let hud = app.world.get_resource::<phi_scene::HudOverlay>().unwrap();
        assert_eq!(hud.bars.len(), 1);
        assert_eq!(hud.status_title, "Wave 1");
    }
}
