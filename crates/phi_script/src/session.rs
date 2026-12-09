use std::collections::HashMap;

use phi_core::{Entity, PauseReason, Time, World};
use phi_input::InputState;
use phi_scene::SceneDocument;
use phi_ui::{UiEvents, UiTree, UiViewport};

use crate::bridge::{
    apply_runtime_commands, live_script_ids, serialize_world_entities, StepPayload,
};
use crate::command_error::CommandError;
use crate::quit_control::QuitControl;
use crate::scene_change::SceneChange;
use crate::script_phase::ScriptPhase;
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::wire_viewport::WireViewport;
use crate::{ScriptError, ScriptHost, SoundPaths};

/// One loaded script bundle and the entity IDs that its scripts know.
pub struct ScriptSession {
    host: ScriptHost,
    js_to_world: HashMap<i64, Entity>,
    world_to_js: HashMap<Entity, i64>,
    script_spawned: Vec<Entity>,
    ui: ScriptUi,
    sounds: ScriptSounds,
    sound_paths_revision: Option<u64>,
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
            sounds: ScriptSounds::default(),
            sound_paths_revision: None,
            next_world_js_id: 1,
            last_accepted_id: 0,
            last_step_failed: false,
        }
    }

    /// Removes what the scripts of this session made in the world.
    pub fn stop(self, world: &mut World) {
        self.sounds.stop_all(world);
        for entity in self.script_spawned {
            world.despawn(entity);
        }
        if let Some(tree) = world.get_resource_mut::<UiTree>() {
            self.ui.remove_all(tree);
        }
    }

    /// Ends the scene and loads another. Each component gets `onDestroy()`, and all entities
    /// and the elements of the scripts go. The scripts get the entities of the new scene in the
    /// next step, as at the start. A pause of the game ends, but a focus pause stays, because
    /// the window host ends it.
    pub fn change_scene(
        &mut self,
        world: &mut World,
        scene: &SceneDocument,
    ) -> Result<Vec<CommandError>, ScriptError> {
        let prepared = scene.prepare(world)?;
        let ended = self.step(world, ScriptPhase::EndScene);
        // An onDestroy() cannot know that the scene ends, so its request for a scene, such as
        // the next level when a boss goes, must not replace the scene that loads now.
        world.remove_resource::<SceneChange>();
        if let Some(tree) = world.get_resource_mut::<UiTree>() {
            std::mem::take(&mut self.ui).remove_all(tree);
        }
        prepared.load(world);
        self.js_to_world.clear();
        self.world_to_js.clear();
        self.script_spawned.clear();
        let time = world.resource_or_default::<Time>();
        if time.paused == Some(PauseReason::Game) {
            time.resume();
        }
        ended
    }

    /// Runs one phase of the scripts, and applies their commands. Gives the errors of the
    /// commands that Rust refused.
    pub fn step(
        &mut self,
        world: &mut World,
        phase: ScriptPhase,
    ) -> Result<Vec<CommandError>, ScriptError> {
        let time = world.get_resource::<Time>().copied().unwrap_or_default();
        self.sounds.begin_frame(world, time.frame);
        let input = world
            .get_resource::<InputState>()
            .map(|input| input.snapshot(phase.input_phase()))
            .unwrap_or_default();
        let viewport = world
            .get_resource::<UiViewport>()
            .copied()
            .unwrap_or_default();
        let ui_events = match world.get_resource_mut::<UiEvents>() {
            Some(events) if phase == ScriptPhase::Update => events.take(),
            _ => Vec::new(),
        };

        let sound_paths = world
            .get_resource::<SoundPaths>()
            .filter(|inventory| self.sound_paths_revision != Some(inventory.revision()));
        let sound_paths_revision = sound_paths.map(SoundPaths::revision);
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
                sound_paths: sound_paths.map(SoundPaths::paths),
                new_entities,
                live_ids: live_script_ids(world, &self.world_to_js),
                last_step_failed: self.last_step_failed,
            };
            self.host.step(&payload)
        };

        self.last_step_failed = cmds_result.is_err();
        let cmds = cmds_result?;
        if let Some(revision) = sound_paths_revision {
            self.sound_paths_revision = Some(revision);
        }
        self.last_accepted_id = self.next_world_js_id - 1;
        let mut errors = apply_runtime_commands(
            world,
            &mut self.js_to_world,
            &mut self.world_to_js,
            &mut self.script_spawned,
            &mut self.ui,
            &mut self.sounds,
            cmds,
        );
        if phase != ScriptPhase::EndScene {
            if let Some(mut change) = world.remove_resource::<SceneChange>() {
                match change.request_assets(world) {
                    Ok(()) => world.insert_resource(change),
                    Err(error) => errors.push(error.into()),
                }
            }
        }
        Ok(errors)
    }
}
