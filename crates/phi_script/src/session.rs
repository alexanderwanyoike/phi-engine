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

        let output = {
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

        let cmds_result = output.and_then(|json| self.read_commands(&json));
        self.last_step_failed = cmds_result.is_err();
        let cmds = cmds_result?;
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

    /// Reads the commands of a step. Rust checks the protocol version in the first output
    /// before it reads the other commands, because a runtime of another protocol can send
    /// commands that Rust cannot read.
    fn read_commands(&mut self, json: &str) -> Result<Vec<RuntimeCommand>, ScriptError> {
        if self.protocol_checked {
            return serde_json::from_str(json).map_err(invalid_commands);
        }
        let mut cmds: Vec<serde_json::Value> =
            serde_json::from_str(json).map_err(invalid_commands)?;
        let found = cmds.first().and_then(protocol_version);
        if found != Some(SCRIPT_PROTOCOL_VERSION) {
            return Err(ScriptError::ProtocolMismatch { found });
        }
        self.protocol_checked = true;
        cmds.remove(0);
        cmds.into_iter()
            .map(serde_json::from_value)
            .collect::<Result<_, _>>()
            .map_err(invalid_commands)
    }
}

/// Gives the version of a `protocol` command.
fn protocol_version(cmd: &serde_json::Value) -> Option<u32> {
    if cmd["op"] != "protocol" {
        return None;
    }
    cmd["version"]
        .as_u64()
        .and_then(|version| u32::try_from(version).ok())
}

fn invalid_commands(err: serde_json::Error) -> ScriptError {
    ScriptError::Runtime(format!("invalid runtime command payload: {err}"))
}
