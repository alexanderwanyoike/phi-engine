use std::borrow::Cow;
use std::collections::HashMap;

use phi_core::{Entity, PauseReason, Time, World};
use phi_input::InputState;
use phi_physics::PhysicsWorld3D;
use phi_scene::{load_scene_into_world, CollisionLayerNames, SceneDocument};
use phi_ui::{UiEvents, UiTree, UiViewport};

use crate::bridge::{
    apply_runtime_commands, live_script_ids, serialize_world_entities, StepPayload,
};
use crate::command_error::CommandError;
use crate::physics_calls::PhysicsCallContext;
use crate::quit_control::QuitControl;
use crate::scene_change::SceneChange;
use crate::script_phase::ScriptPhase;
use crate::script_ui::ScriptUi;
use crate::wire_body_pose::{read_body_poses, WireBodyPose3D};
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
    last_body_poses: HashMap<i64, WireBodyPose3D>,
    rejected_spawns: Vec<i64>,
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
            last_body_poses: HashMap::new(),
            rejected_spawns: Vec::new(),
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

    /// Ends the scene and loads another. Each component gets `onDestroy()`, and all entities
    /// and the elements of the scripts go. The scripts get the entities of the new scene in the
    /// next step, as at the start. A pause of the game ends, but a focus pause stays, because
    /// the window host ends it.
    pub fn change_scene(
        &mut self,
        world: &mut World,
        scene: &SceneDocument,
    ) -> Result<Vec<CommandError>, ScriptError> {
        world.get_resource::<CollisionLayerNames>().map_or_else(
            || scene.validate_physics(&CollisionLayerNames::default()),
            |layers| scene.validate_physics(layers),
        )?;
        let ended = self.step(world, ScriptPhase::EndScene);
        // An onDestroy() cannot know that the scene ends, so its request for a scene, such as
        // the next level when a boss goes, must not replace the scene that loads now.
        world.remove_resource::<SceneChange>();
        if let Some(tree) = world.get_resource_mut::<UiTree>() {
            std::mem::take(&mut self.ui).remove_all(tree);
        }
        load_scene_into_world(world, scene)?;
        self.js_to_world.clear();
        self.world_to_js.clear();
        self.last_body_poses.clear();
        self.rejected_spawns.clear();
        self.script_spawned.clear();
        let time = world.resource_or_default::<Time>();
        if time.paused == Some(PauseReason::Game) {
            time.paused = None;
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

        let mut physics = world.remove_resource::<PhysicsWorld3D>();
        if let Some(physics) = &mut physics {
            physics.prepare_queries(world);
        }
        let layers = world
            .get_resource::<CollisionLayerNames>()
            .cloned()
            .unwrap_or_default();
        let current_body_poses;
        let (cmds_result, context) = {
            let new_entities = serialize_world_entities(
                world,
                &mut self.world_to_js,
                &mut self.js_to_world,
                &mut self.next_world_js_id,
                self.last_accepted_id,
            );
            current_body_poses = read_body_poses(world, &self.world_to_js);
            let body_poses = current_body_poses
                .iter()
                .copied()
                .filter(|pose| self.last_body_poses.get(&pose.id) != Some(pose))
                .collect();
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
                collision_layers: world.get_resource::<CollisionLayerNames>().map_or_else(
                    || Cow::Owned(CollisionLayerNames::default().names().to_vec()),
                    |layers| Cow::Borrowed(layers.names()),
                ),
                new_entities,
                body_poses,
                rejected_spawns: &self.rejected_spawns,
                live_ids: live_script_ids(world, &self.world_to_js),
                last_step_failed: self.last_step_failed,
            };
            let context = PhysicsCallContext {
                physics,
                layers,
                js_to_world: std::mem::take(&mut self.js_to_world),
                world_to_js: std::mem::take(&mut self.world_to_js),
            };
            self.host
                .physics()
                .with_context(context, || self.host.step(&payload))
        };
        self.js_to_world = context.js_to_world;
        self.world_to_js = context.world_to_js;
        if let Some(physics) = context.physics {
            world.insert_resource(physics);
        }

        self.last_step_failed = cmds_result.is_err();
        let cmds = cmds_result?;
        self.last_accepted_id = self.next_world_js_id - 1;
        self.last_body_poses.clear();
        self.last_body_poses
            .extend(current_body_poses.into_iter().map(|pose| (pose.id, pose)));
        self.rejected_spawns.clear();
        let errors = apply_runtime_commands(
            world,
            &mut self.js_to_world,
            &mut self.world_to_js,
            &mut self.script_spawned,
            &mut self.ui,
            cmds,
        );
        self.rejected_spawns
            .extend(errors.iter().filter_map(|error| match error {
                CommandError::SpawnPhysics { local_id, .. } => Some(*local_id),
                _ => None,
            }));
        Ok(errors)
    }
}
