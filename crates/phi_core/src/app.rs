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
        #[cfg(not(target_arch = "wasm32"))]
        let system = {
            let name = std::any::type_name::<F>();
            let mut system = system;
            move |world: &mut World| {
                let start = std::time::Instant::now();
                system(world);
                spike_system_times::record(name, start.elapsed().as_secs_f64() * 1000.0);
            }
        };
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
        {
            let time = self.world.resource_or_default::<Time>();
            time.delta = clamped_dt;
            time.frame += 1;
            if time.paused.is_none() {
                time.elapsed += clamped_dt as f64;
                time.accumulator += clamped_dt;
            }
        }

        self.run_stage(Stage::PreUpdate);
        for _ in 0..8 {
            let time = self.world.resource_or_default::<Time>();
            if time.paused.is_some() || time.accumulator < time.fixed_dt {
                break;
            }
            time.accumulator -= time.fixed_dt;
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
        #[cfg(not(target_arch = "wasm32"))]
        let _stage_timer = spike_system_times::StageTimer::new(match stage {
            Stage::Startup => "stage Startup",
            Stage::PreUpdate => "stage PreUpdate",
            Stage::FixedUpdate => "stage FixedUpdate (all steps)",
            Stage::Update => "stage Update",
            Stage::PostUpdate => "stage PostUpdate",
            Stage::Render => "stage Render",
        });
        if let Some(mut systems) = self.stages.remove(&stage) {
            for sys in &mut systems {
                sys(&mut self.world);
            }
            self.stages.insert(stage, systems);
        }
    }
}

/// SPIKE (renderer choice spike, never merged): the time of each system in the last ticks.
#[cfg(not(target_arch = "wasm32"))]
pub mod spike_system_times {
    use std::cell::RefCell;

    thread_local! {
        static TIMES: RefCell<Vec<(&'static str, f64)>> = const { RefCell::new(Vec::new()) };
    }

    pub(crate) fn record(name: &'static str, ms: f64) {
        TIMES.with(|times| times.borrow_mut().push((name, ms)));
    }

    /// Records the time of a stage when it drops.
    pub(crate) struct StageTimer(&'static str, std::time::Instant);

    impl StageTimer {
        pub(crate) fn new(name: &'static str) -> Self {
            Self(name, std::time::Instant::now())
        }
    }

    impl Drop for StageTimer {
        fn drop(&mut self) {
            record(self.0, self.1.elapsed().as_secs_f64() * 1000.0);
        }
    }

    /// Takes the times since the last call.
    pub fn take() -> Vec<(&'static str, f64)> {
        TIMES.with(|times| std::mem::take(&mut *times.borrow_mut()))
    }
}
