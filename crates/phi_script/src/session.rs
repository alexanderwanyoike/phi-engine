use std::collections::HashMap;

use phi_core::{Entity, Time, World};
use phi_input::InputState;
use phi_ui::{UiEvents, UiTree, UiViewport};

use crate::bridge::{
    apply_runtime_commands, live_script_ids, serialize_world_entities, StepPayload,
};
use crate::quit_control::QuitControl;
use crate::script_ui::ScriptUi;
use crate::ui_command_error::UiCommandError;
use crate::wire_viewport::WireViewport;
use crate::{ScriptError, ScriptHost};

/// One loaded script bundle and the entity IDs that its scripts know.
pub struct ScriptSession {
    host: ScriptHost,
    js_to_world: HashMap<i64, Entity>,
    world_to_js: HashMap<Entity, i64>,
    script_spawned: Vec<Entity>,
    ui: ScriptUi,
    next_world_js_id: i64,
    /// The scripts have accepted the world entities with IDs up to this one.
    last_accepted_id: i64,
    last_step_failed: bool,
}

impl ScriptSession {
    pub fn new(host: ScriptHost) -> Self {
        Self {
            host,
            js_to_world: HashMap::new(),
            world_to_js: HashMap::new(),
            script_spawned: Vec::new(),
            ui: ScriptUi::default(),
            next_world_js_id: 1,
            last_accepted_id: 0,
            last_step_failed: false,
        }
    }

    /// Removes what the scripts of this session made in the world.
    pub fn stop(self, world: &mut World) {
        for entity in self.script_spawned {
            world.despawn(entity);
        }
        if let Some(tree) = world.get_resource_mut::<UiTree>() {
            self.ui.remove_all(tree);
        }
    }

    /// Runs one phase of the scripts, and applies their commands. Gives the errors of the
    /// interface commands that Rust refused.
    pub fn step(
        &mut self,
        world: &mut World,
        phase: &'static str,
    ) -> Result<Vec<UiCommandError>, ScriptError> {
        let time = world.get_resource::<Time>().copied().unwrap_or_default();
        let input = world
            .get_resource::<InputState>()
            .map(InputState::snapshot)
            .unwrap_or_default();
        let viewport = world
            .get_resource::<UiViewport>()
            .copied()
            .unwrap_or_default();
        let ui_events = match world.get_resource_mut::<UiEvents>() {
            Some(events) if phase == "update" => events.take(),
            _ => Vec::new(),
        };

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
                paused: time.paused.is_some(),
                pause_reason: time.paused,
                input,
                viewport: WireViewport::from(&viewport),
                ui_events,
                can_quit: world
                    .get_resource::<QuitControl>()
                    .is_some_and(QuitControl::can_quit),
                new_entities,
                live_ids: live_script_ids(world, &self.world_to_js),
                last_step_failed: self.last_step_failed,
            };
            self.host.step(&payload)
        };

        self.last_step_failed = cmds_result.is_err();
        let cmds = cmds_result?;
        self.last_accepted_id = self.next_world_js_id - 1;
        Ok(apply_runtime_commands(
            world,
            &mut self.js_to_world,
            &mut self.world_to_js,
            &mut self.script_spawned,
            &mut self.ui,
            cmds,
        ))
    }
}
