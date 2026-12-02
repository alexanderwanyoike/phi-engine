use std::collections::HashMap;

use crate::math::Time;
use crate::world::World;

/// Deterministic execution stages for systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Startup,
    PreUpdate,
    FixedUpdate,
    Update,
    PostUpdate,
    Render,
}

type SystemFn = Box<dyn FnMut(&mut World)>;

/// Composable engine plugin interface. Everything outside the tiny `phi_core` kernel
/// implements `Plugin` so subsystems can be mixed, matched, or omitted for headless servers.
pub trait Plugin {
    fn name(&self) -> &'static str;
    fn build(&self, app: &mut App);
}

/// Main Phi Engine application container (non-plugin kernel).
///
/// Decoupled from OS windows so the exact same simulation runs windowed, on WebAssembly,
/// as a headless dedicated server, or under live RPC/MCP agent control.
pub struct App {
    pub world: World,
    plugins: Vec<&'static str>,
    stages: HashMap<Stage, Vec<SystemFn>>,
    started: bool,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            plugins: Vec::new(),
            stages: HashMap::new(),
            started: false,
        }
    }

    pub fn add_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        let name = plugin.name();
        if !self.plugins.contains(&name) {
            tracing::debug!(plugin = name, "Registering Phi plugin");
            self.plugins.push(name);
            plugin.build(self);
        }
        self
    }

    pub fn registered_plugins(&self) -> &[&'static str] {
        &self.plugins
    }

    pub fn insert_resource<R: 'static>(&mut self, resource: R) -> &mut Self {
        self.world.insert_resource(resource);
        self
    }

    pub fn add_system<F>(&mut self, stage: Stage, system: F) -> &mut Self
    where
        F: FnMut(&mut World) + 'static,
    {
        self.stages.entry(stage).or_default().push(Box::new(system));
        self
    }

    pub fn startup(&mut self) {
        if self.started {
            return;
        }
        self.started = true;
        self.run_stage(Stage::Startup);
    }

    /// Advances the simulation by one frame of length `dt` seconds.
    ///
    /// While `Time::paused` is `Some`, the frame runs no `FixedUpdate` and the game time does
    /// not increase. The other stages still run. A pause during the fixed steps stops the steps
    /// that are left.
    pub fn tick(&mut self, dt: f32) {
        if !self.started {
            self.startup();
        }

        let clamped_dt = dt.clamp(0.0, 0.25);
        let fixed_steps = {
            let time = self.world.resource_or_default::<Time>();
            time.delta = clamped_dt;
            time.frame += 1;
            if time.paused.is_some() {
                0
            } else {
                time.elapsed += clamped_dt as f64;
                time.accumulator += clamped_dt;
                let mut steps = 0u32;
                while time.accumulator >= time.fixed_dt && steps < 8 {
                    time.accumulator -= time.fixed_dt;
                    steps += 1;
                }
                steps
            }
        };

        self.run_stage(Stage::PreUpdate);
        for step in 0..fixed_steps {
            let time = self.world.resource_or_default::<Time>();
            if time.paused.is_some() {
                // A system paused the game in this frame. The steps that did not run keep their
                // time for the frames after the pause.
                time.accumulator += (fixed_steps - step) as f32 * time.fixed_dt;
                break;
            }
            self.run_stage(Stage::FixedUpdate);
        }
        self.run_stage(Stage::Update);
        self.run_stage(Stage::PostUpdate);
        self.run_stage(Stage::Render);
        self.world.clear_events();
    }

    /// Steps deterministically for `count` frames (ideal for tests and agent playtesting).
    pub fn step_frames(&mut self, count: u32, dt: f32) {
        for _ in 0..count {
            self.tick(dt);
        }
    }

    fn run_stage(&mut self, stage: Stage) {
        if let Some(mut systems) = self.stages.remove(&stage) {
            for sys in &mut systems {
                sys(&mut self.world);
            }
            self.stages.insert(stage, systems);
        }
    }
}
