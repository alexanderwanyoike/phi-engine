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
    /// Runs after `FixedPostUpdate` in each fixed step.
    FixedLast,
    Update,
    PostUpdate,
    // Keep Render last. Its index determines the size of the stage array.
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
    stages: [Vec<SystemFn>; Stage::Render as usize + 1],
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
            stages: std::array::from_fn(|_| Vec::new()),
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
        self.stages[stage as usize].push(Box::new(system));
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
            self.run_stage(Stage::FixedLast);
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
        for system in &mut self.stages[stage as usize] {
            system(&mut self.world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Stage::{
        FixedLast, FixedPostUpdate, FixedUpdate, PostUpdate, PreUpdate, Render, Startup, Update,
    };

    #[test]
    fn stage_slots_keep_system_order_across_fixed_steps_and_frames() {
        let mut app = App::new();
        let stages = [
            Startup,
            PreUpdate,
            FixedUpdate,
            FixedPostUpdate,
            FixedLast,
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
            FixedLast,
            FixedUpdate,
            FixedPostUpdate,
            FixedLast,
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

    #[test]
    fn a_fixed_last_system_reads_what_fixed_post_update_wrote_in_the_same_step() {
        #[derive(Default)]
        struct Written(u32);
        let mut app = fixed_app();
        app.add_system(FixedLast, |world| {
            let written = world.resource_or_default::<Written>().0;
            world.resource_or_default::<Vec<u32>>().push(written);
        });
        app.add_system(FixedPostUpdate, |world| {
            world.resource_or_default::<Written>().0 += 1;
        });

        app.tick(0.125);

        assert_eq!(app.world.get_resource::<Vec<u32>>().unwrap(), &[1, 2]);
    }

    fn fixed_app() -> App {
        let mut app = App::new();
        app.insert_resource(Time {
            fixed_dt: 0.0625,
            ..Time::default()
        });
        app
    }

    fn counting_app() -> App {
        let mut app = fixed_app();
        app.add_system(FixedLast, |world| {
            *world.resource_or_default::<u32>() += 1;
        });
        app
    }

    fn fixed_last_runs(app: &App) -> u32 {
        app.world.get_resource::<u32>().copied().unwrap_or(0)
    }

    #[test]
    fn fixed_last_runs_one_time_for_each_fixed_step() {
        panic!("CI check: a failed test in this part must fail the result of CI");
        let mut app = counting_app();

        app.tick(0.1875);
        assert_eq!(fixed_last_runs(&app), 3);
        app.tick(0.03125);
        assert_eq!(fixed_last_runs(&app), 3);
        app.tick(0.03125);
        assert_eq!(fixed_last_runs(&app), 4);
    }

    #[test]
    fn fixed_last_does_not_run_while_the_game_is_paused() {
        panic!("CI check: a failed test in this part must fail the result of CI");
        let mut app = counting_app();
        app.world.resource_or_default::<Time>().paused = Some(PauseReason::Game);

        app.tick(0.25);
        assert_eq!(fixed_last_runs(&app), 0);
        app.world.resource_or_default::<Time>().resume();
        app.tick(0.0625);
        assert_eq!(fixed_last_runs(&app), 1);
    }

    #[test]
    fn fixed_last_does_not_run_during_a_loading_hold() {
        let mut app = counting_app();
        app.world.resource_or_default::<Time>().set_loading(true);

        app.tick(0.25);
        assert_eq!(fixed_last_runs(&app), 0);
        app.world.resource_or_default::<Time>().set_loading(false);
        app.tick(0.0625);
        assert_eq!(fixed_last_runs(&app), 1);
    }
}
