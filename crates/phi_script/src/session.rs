use std::collections::HashMap;

use phi_core::{Entity, Time, World};
use phi_input::InputState;

use crate::bridge::{
    apply_runtime_commands, live_script_ids, serialize_world_entities, RuntimeCommand, StepPayload,
};
use crate::protocol::SCRIPT_PROTOCOL_VERSION;
use crate::quickjs_host::QuickJsHost;
use crate::ScriptError;

/// One loaded script bundle and the entity IDs that its scripts know.
pub struct ScriptSession {
    host: QuickJsHost,
    js_to_world: HashMap<i64, Entity>,
    world_to_js: HashMap<Entity, i64>,
    script_spawned: Vec<Entity>,
    next_world_js_id: i64,
    /// The scripts have accepted the world entities with IDs up to this one.
    last_accepted_id: i64,
    last_step_failed: bool,
    /// The runtime sent the script protocol version of Rust.
    protocol_checked: bool,
}

impl ScriptSession {
    pub fn new(host: QuickJsHost) -> Self {
        Self {
            host,
            js_to_world: HashMap::new(),
            world_to_js: HashMap::new(),
            script_spawned: Vec::new(),
            next_world_js_id: 1,
            last_accepted_id: 0,
            last_step_failed: false,
            protocol_checked: false,
        }
    }

    /// Removes the entities that the scripts of this session spawned.
    pub fn despawn_spawned(self, world: &mut World) {
        for entity in self.script_spawned {
            world.despawn(entity);
        }
    }

    pub fn step(&mut self, world: &mut World, phase: &'static str) -> Result<(), ScriptError> {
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
            self.host.step(&payload)
        };

        self.last_step_failed = cmds_result.is_err();
        let mut cmds = cmds_result?;
        self.check_protocol(&mut cmds)?;
        self.last_accepted_id = self.next_world_js_id - 1;
        apply_runtime_commands(
            world,
            &mut self.js_to_world,
            &mut self.world_to_js,
            &mut self.script_spawned,
            cmds,
        );
        Ok(())
    }

    /// Removes the protocol version from the commands of the first step that did not fail.
    fn check_protocol(&mut self, cmds: &mut Vec<RuntimeCommand>) -> Result<(), ScriptError> {
        if self.protocol_checked {
            return Ok(());
        }
        let found = match cmds.first() {
            Some(RuntimeCommand::Protocol { version }) => Some(*version),
            _ => None,
        };
        if found != Some(SCRIPT_PROTOCOL_VERSION) {
            return Err(ScriptError::ProtocolMismatch { found });
        }
        cmds.remove(0);
        self.protocol_checked = true;
        Ok(())
    }
}
