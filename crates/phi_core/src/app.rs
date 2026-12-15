use std::collections::HashMap;

use crate::math::{PauseReason, Time};
use crate::world::World;

/// Deterministic execution stages for systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Startup,
    PreUpdate,
    FixedUpdate,
    /// Runs after `FixedUpdate` in each fixed step.
    FixedPostUpdate,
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
    /// While `Time::paused` is `Some`, the frame runs no fixed steps and the game time does
    /// not increase. The other frame stages still run. A pause during a fixed step lets that
    /// step finish and stops any later steps.
    pub fn tick(&mut self, dt: f32) {
        if !self.started {
            self.startup();
        }

        let clamped_dt = dt.clamp(0.0, 0.25);
        let pause_at_start = {
            let time = self.world.resource_or_default::<Time>();
            time.delta = clamped_dt;
            time.frame += 1;
            time.paused
        };

        self.run_stage(Stage::PreUpdate);
        {
            let time = self.world.resource_or_default::<Time>();
            // Loading can start or end in PreUpdate. Other pauses keep the frame's original time.
            let advances = match (pause_at_start, time.paused) {
                (_, Some(PauseReason::Loading)) => false,
                (Some(PauseReason::Loading), None) | (None, _) => true,
                _ => false,
            };
            if advances && !time.loading_held {
                time.elapsed += clamped_dt as f64;
                time.accumulator += clamped_dt;
            }
        }

        const MAX_FIXED_STEPS: usize = 8;
        let mut fixed_steps = 0;
        for _ in 0..MAX_FIXED_STEPS {
            let time = self.world.resource_or_default::<Time>();
            if time.paused.is_some() || time.accumulator < time.fixed_dt {
                break;
            }
            time.accumulator -= time.fixed_dt;
            self.run_stage(Stage::FixedUpdate);
            self.run_stage(Stage::FixedPostUpdate);
            fixed_steps += 1;
        }
        if fixed_steps == MAX_FIXED_STEPS {
            let time = self.world.resource_or_default::<Time>();
            // Like Godot, drop whole steps above the limit instead of catching up later.
            time.accumulator %= time.fixed_dt;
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

#[cfg(test)]
mod tests {
    use super::*;
    use Stage::{FixedPostUpdate, FixedUpdate, PostUpdate, PreUpdate, Render, Startup, Update};

    #[test]
    fn stage_slots_keep_system_order_across_fixed_steps_and_frames() {
        let mut app = App::new();
        let stages = [
            Startup,
            PreUpdate,
            FixedUpdate,
            FixedPostUpdate,
            Update,
            PostUpdate,
            Render,
        ];
        assert_eq!(
            app.stages.len(),
            stages.len(),
            "each stage starts with a slot"
        );
        app.insert_resource(Time {
            fixed_dt: 0.0625,
            ..Time::default()
        });
        for stage in stages.into_iter().rev() {
            for index in 0..2 {
                app.add_system(stage, move |world| {
                    world
                        .resource_or_default::<Vec<(Stage, u8)>>()
                        .push((stage, index));
                });
            }
        }
        app.tick(0.125);
        app.tick(0.0);
        let expected = [
            Startup,
            PreUpdate,
            FixedUpdate,
            FixedPostUpdate,
            FixedUpdate,
            FixedPostUpdate,
            Update,
            PostUpdate,
            Render,
            PreUpdate,
            Update,
            PostUpdate,
            Render,
        ]
        .into_iter()
        .flat_map(|stage| [(stage, 0), (stage, 1)])
        .collect::<Vec<_>>();
        assert_eq!(
            app.world.get_resource::<Vec<(Stage, u8)>>().unwrap(),
            &expected
        );
    }
}
