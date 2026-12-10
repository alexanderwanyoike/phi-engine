use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

use phi_core::{Entity, PauseReason, Time, World};
use phi_input::InputSnapshot;
use phi_physics::PhysicsWorld3D;
use phi_scene::{
    despawn_tree, propagate_transforms, set_parent, Children, CollisionLayerNames, KeepTransform,
    SceneDocument,
};
use phi_ui::{UiEvents, UiTree, UiViewport};

use crate::asset_states::AssetStates;
use crate::bridge::{
    apply_runtime_commands, dead_script_ids, serialize_world_entities, StepPayload,
};
use crate::command_error::CommandError;
use crate::image_sizes::image_sizes;
use crate::physics_calls::PhysicsCallContext;
use crate::prefab_snapshots::PrefabSnapshots;
use crate::quit_control::QuitControl;
use crate::scene_change::SceneChange;
use crate::script_phase::ScriptPhase;
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;
use crate::wire_body_pose::{read_body_poses, WireBodyPose3D};
use crate::wire_interpolated_pose::read_interpolated_poses;
use crate::wire_physics_event::read_physics_events;
use crate::wire_viewport::WireViewport;
use crate::{ScriptError, ScriptHost, SoundPaths};

/// Optional per-phase timing breakdown resource for profiling `ScriptSession::step`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Default, Clone, Copy)]
pub struct ScriptStepProfile {
    pub calls: u64,
    pub propagate_ns: u64,
    pub physics_sync_ns: u64,
    pub payload_prep_ns: u64,
    pub encode_ns: u64,
    pub js_exec_ns: u64,
    pub decode_ns: u64,
    pub apply_ns: u64,
    pub js_parse_us: f64,
    pub js_sync_us: f64,
    pub js_active_us: f64,
    pub js_hooks_us: f64,
    pub js_flush_us: f64,
    pub js_stringify_us: f64,
}

/// One loaded script bundle and the entity IDs that its scripts know.
pub struct ScriptSession {
    host: ScriptHost,
    js_to_world: HashMap<i64, Entity>,
    world_to_js: HashMap<Entity, i64>,
    script_spawned: Vec<Entity>,
    ui: ScriptUi,
    transforms: TransformSync,
    sounds: ScriptSounds,
    sound_paths_revision: Option<u64>,
    next_world_js_id: i64,
    /// The scripts have accepted the world entities with IDs up to this one.
    last_accepted_id: i64,
    last_step_failed: bool,
    prefab_snapshots: PrefabSnapshots,
    last_body_poses: HashMap<i64, WireBodyPose3D>,
    rejected_spawns: Vec<i64>,
    asset_states: AssetStates,
    last_collision_layers: Option<Vec<String>>,
    last_image_sizes: Option<BTreeMap<String, [u32; 2]>>,
    last_spawn_count: u64,
    last_despawn_count: u64,
}

impl ScriptSession {
    pub fn new(host: ScriptHost) -> Self {
        Self {
            host,
            js_to_world: HashMap::new(),
            world_to_js: HashMap::new(),
            script_spawned: Vec::new(),
            ui: ScriptUi::default(),
            transforms: TransformSync::default(),
            sounds: ScriptSounds::default(),
            sound_paths_revision: None,
            next_world_js_id: 1,
            last_accepted_id: 0,
            last_step_failed: false,
            prefab_snapshots: PrefabSnapshots::default(),
            last_body_poses: HashMap::new(),
            rejected_spawns: Vec::new(),
            asset_states: AssetStates::default(),
            last_collision_layers: None,
            last_image_sizes: None,
            last_spawn_count: u64::MAX,
            last_despawn_count: u64::MAX,
        }
    }

    /// Removes what the scripts of this session made in the world.
    pub fn stop(self, world: &mut World) {
        self.sounds.stop_all(world);
        let spawned: HashSet<_> = self.script_spawned.iter().copied().collect();
        for &entity in &self.script_spawned {
            let children = world
                .get_component::<Children>(entity)
                .map_or_else(Vec::new, |children| children.as_slice().to_vec());
            for child in children {
                if world.is_alive(child) && !spawned.contains(&child) {
                    set_parent(world, child, None, KeepTransform::Local)
                        .expect("a live entity can become a root");
                }
            }
        }
        for entity in self.script_spawned {
            despawn_tree(world, entity);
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
        let prepared = scene.prepare(world).map_err(|error| match error {
            phi_scene::ScenePrepareError::Physics(source) => ScriptError::ScenePhysics(source),
            phi_scene::ScenePrepareError::Prefab(source) => ScriptError::PrefabPlacement(source),
            phi_scene::ScenePrepareError::Assets(source) => ScriptError::ScenePlacement(source),
            phi_scene::ScenePrepareError::Sprite(source) => {
                ScriptError::ScenePlacement(source.into())
            }
        })?;
        let ended = self.step(world, ScriptPhase::EndScene);
        // An onDestroy() cannot know that the scene ends, so its request for a scene, such as
        // the next level when a boss goes, must not replace the scene that loads now.
        world.remove_resource::<SceneChange>();
        if let Some(tree) = world.get_resource_mut::<UiTree>() {
            std::mem::take(&mut self.ui).remove_all(tree);
        }
        prepared.load(world).map_err(ScriptError::ScenePlacement)?;
        self.js_to_world.clear();
        self.world_to_js.clear();
        self.last_body_poses.clear();
        self.rejected_spawns.clear();
        self.script_spawned.clear();
        self.transforms = TransformSync::default();
        self.prefab_snapshots = PrefabSnapshots::default();
        self.last_spawn_count = u64::MAX;
        self.last_despawn_count = u64::MAX;
        let time = world.resource_or_default::<Time>();
        if time.paused == Some(PauseReason::Game) {
            time.resume();
        }
        ended
    }

    /// Runs one phase of the scripts, and applies their commands. Gives the errors of
    /// refused commands and reports from the scripts.
    pub fn step(
        &mut self,
        world: &mut World,
        phase: ScriptPhase,
    ) -> Result<Vec<CommandError>, ScriptError> {
        #[cfg(not(target_arch = "wasm32"))]
        let prof_enabled = world.get_resource::<ScriptStepProfile>().is_some();
        #[cfg(not(target_arch = "wasm32"))]
        let t_prop = prof_enabled.then(std::time::Instant::now);
        if phase != ScriptPhase::EndScene {
            propagate_transforms(world);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let propagate_ns = t_prop.map_or(0, |t| t.elapsed().as_nanos() as u64);

        let time = world.get_resource::<Time>().copied().unwrap_or_default();
        self.sounds.begin_frame(world, time.frame);
        let input = InputSnapshot::of(world, phase.input_phase());
        let viewport = world
            .get_resource::<UiViewport>()
            .copied()
            .unwrap_or_default();
        let ui_events = match world.get_resource_mut::<UiEvents>() {
            Some(events) if phase == ScriptPhase::Update => events.take(),
            _ => Vec::new(),
        };

        let sound_paths_revision = world
            .get_resource::<SoundPaths>()
            .filter(|inventory| self.sound_paths_revision != Some(inventory.revision()))
            .map(SoundPaths::revision);
        let prefab_snapshot = if phase == ScriptPhase::EndScene {
            None
        } else {
            self.prefab_snapshots.prepare(world)?
        };
        let asset_snapshot = self.asset_states.snapshot(world);
        #[cfg(not(target_arch = "wasm32"))]
        let t_phys = prof_enabled.then(std::time::Instant::now);
        let mut physics = world.remove_resource::<PhysicsWorld3D>();
        if let Some(physics) = &mut physics {
            physics.prepare_queries(world);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let physics_sync_ns = t_phys.map_or(0, |t| t.elapsed().as_nanos() as u64);
        #[cfg(not(target_arch = "wasm32"))]
        let t_prep = prof_enabled.then(std::time::Instant::now);
        let current_body_poses;
        #[cfg(not(target_arch = "wasm32"))]
        let mut encode_ns = 0u64;
        #[cfg(not(target_arch = "wasm32"))]
        let mut js_exec_ns = 0u64;
        #[cfg(not(target_arch = "wasm32"))]
        let mut decode_ns = 0u64;
        let cur_spawn_count = world.spawn_count();
        let cur_despawn_count = world.despawn_count();
        let (
            cmds_result,
            context,
            transforms,
            payload_prep_ns,
            sent_dead_ids,
            sent_layers,
            sent_image_sizes,
        ) = {
            let (new_entities, transforms, dead_ids) = {
                let mut new_entities = if cur_spawn_count == self.last_spawn_count
                    && self.last_accepted_id == self.next_world_js_id - 1
                {
                    Vec::new()
                } else {
                    match serialize_world_entities(
                        world,
                        &mut self.world_to_js,
                        &mut self.js_to_world,
                        &mut self.next_world_js_id,
                        self.last_accepted_id,
                    ) {
                        Ok(entities) => entities,
                        Err(error) => {
                            if let Some(physics) = physics {
                                world.insert_resource(physics);
                            }
                            return Err(error.into());
                        }
                    }
                };
                let transforms = self.transforms.prepare(
                    world,
                    &self.world_to_js,
                    &self.js_to_world,
                    self.last_accepted_id,
                );
                for entity in &mut new_entities {
                    let value = transforms.world_value(entity.id);
                    entity.world_transform2d = value.transform2d;
                    entity.world_transform3d = value.transform3d;
                }
                let dead_ids = if cur_despawn_count == self.last_despawn_count {
                    Vec::new()
                } else {
                    dead_script_ids(world, &self.world_to_js)
                };
                (new_entities, transforms, dead_ids)
            };
            current_body_poses = read_body_poses(world, &self.world_to_js);
            let body_poses = current_body_poses
                .iter()
                .copied()
                .filter(|pose| self.last_body_poses.get(&pose.id) != Some(pose))
                .collect();
            let current_layers: Cow<'_, [String]> =
                world.get_resource::<CollisionLayerNames>().map_or_else(
                    || Cow::Owned(CollisionLayerNames::default().names().to_vec()),
                    |layers| Cow::Borrowed(layers.names()),
                );
            let layers_changed =
                self.last_collision_layers.as_deref() != Some(current_layers.as_ref());
            let sent_layers = layers_changed.then(|| current_layers.as_ref().to_vec());
            let collision_layers = layers_changed.then_some(current_layers);

            let current_image_sizes = image_sizes(world);
            let image_sizes_changed = self.last_image_sizes.as_ref() != Some(&current_image_sizes);
            let sent_image_sizes = image_sizes_changed.then(|| current_image_sizes.clone());
            let image_sizes_payload = image_sizes_changed.then_some(current_image_sizes);
            let sent_dead_ids = dead_ids.clone();

            let payload = StepPayload {
                phase,
                dt: time.delta,
                fixed_dt: time.fixed_dt,
                fixed_fraction: time.fixed_fraction(),
                interpolation_enabled: world
                    .get_resource::<phi_scene::PhysicsInterpolationEnabled>()
                    .copied()
                    .unwrap_or_default()
                    .0,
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
                collision_layers,
                sound_paths: world
                    .get_resource::<SoundPaths>()
                    .filter(|_| sound_paths_revision.is_some())
                    .map(SoundPaths::paths),
                new_entities,
                image_sizes: image_sizes_payload,
                prefabs: prefab_snapshot.as_ref().map(|snapshot| snapshot.wire()),
                asset_states: &asset_snapshot.changes,
                world_transforms: &transforms.world_updates,
                local_transforms: &transforms.local_updates,
                stale_tree: transforms.stale_tree,
                removed_ids: &transforms.removed_ids,
                parent_updates: &transforms.parent_updates,
                dead_ids,
                body_poses,
                physics_events: if phase == ScriptPhase::Physics {
                    read_physics_events(world, &self.world_to_js)
                } else {
                    Vec::new()
                },
                interpolated_poses: read_interpolated_poses(world, &self.world_to_js),
                rejected_spawns: &self.rejected_spawns,
                last_step_failed: self.last_step_failed,
            };
            #[cfg(not(target_arch = "wasm32"))]
            let payload_prep_ns = t_prep.map_or(0, |t| t.elapsed().as_nanos() as u64);
            #[cfg(target_arch = "wasm32")]
            let payload_prep_ns = 0u64;
            let context = PhysicsCallContext {
                physics,
                phase,
                fixed_dt: time.fixed_dt,
                js_to_world: std::mem::take(&mut self.js_to_world),
                world_to_js: std::mem::take(&mut self.world_to_js),
            };
            #[cfg(not(target_arch = "wasm32"))]
            let (result, context) = self.host.physics().with_context(context, || {
                if prof_enabled {
                    match self.host.step_timed(&payload) {
                        Ok((cmds, e, j, d)) => {
                            encode_ns = e;
                            js_exec_ns = j;
                            decode_ns = d;
                            Ok(cmds)
                        }
                        Err(err) => Err(err),
                    }
                } else {
                    self.host.step(&payload)
                }
            });
            #[cfg(target_arch = "wasm32")]
            let (result, context) = self
                .host
                .physics()
                .with_context(context, || self.host.step(&payload));
            (
                result,
                context,
                transforms,
                payload_prep_ns,
                sent_dead_ids,
                sent_layers,
                sent_image_sizes,
            )
        };
        let _ = payload_prep_ns;
        self.js_to_world = context.js_to_world;
        self.world_to_js = context.world_to_js;
        if let Some(physics) = context.physics {
            world.insert_resource(physics);
        }

        self.last_step_failed = cmds_result.is_err();
        let cmds = match cmds_result {
            Ok(cmds) => cmds,
            Err(error) => {
                self.transforms.retry(transforms);
                return Err(error);
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        let t_apply = prof_enabled.then(std::time::Instant::now);
        for dead_id in sent_dead_ids {
            if let Some(entity) = self.js_to_world.remove(&dead_id) {
                self.world_to_js.remove(&entity);
            }
        }
        if let Some(layers) = sent_layers {
            self.last_collision_layers = Some(layers);
        }
        if let Some(sizes) = sent_image_sizes {
            self.last_image_sizes = Some(sizes);
        }
        self.asset_states.accept(asset_snapshot);
        if phase != ScriptPhase::EndScene {
            self.transforms.accept(world, &self.js_to_world, transforms);
            self.last_accepted_id = self.next_world_js_id - 1;
            if let Some(snapshot) = prefab_snapshot {
                self.prefab_snapshots.accept(snapshot);
            }
        }
        if let Some(revision) = sound_paths_revision {
            self.sound_paths_revision = Some(revision);
        }
        self.last_body_poses.clear();
        self.last_body_poses
            .extend(current_body_poses.into_iter().map(|pose| (pose.id, pose)));
        self.rejected_spawns.clear();
        let mut errors = apply_runtime_commands(
            world,
            &mut self.js_to_world,
            &mut self.world_to_js,
            &mut self.script_spawned,
            crate::bridge::CommandEffects {
                ui: &mut self.ui,
                transforms: &mut self.transforms,
                sounds: &mut self.sounds,
            },
            cmds,
        );
        self.rejected_spawns
            .extend(errors.iter().filter_map(|error| match error {
                CommandError::SpawnPhysics { local_id, .. } => Some(*local_id),
                _ => None,
            }));
        if phase != ScriptPhase::EndScene {
            if let Some(mut change) = world.remove_resource::<SceneChange>() {
                match change.request_assets(world) {
                    Ok(()) => world.insert_resource(change),
                    Err(error) => errors.push(error.into()),
                }
            }
            // Record counts after applying our own script spawns/despawns (which already updated
            // world_to_js/js_to_world) so only external world mutations trigger a rescan.
            if self.last_accepted_id == self.next_world_js_id - 1 {
                self.last_spawn_count = world.spawn_count();
            }
            self.last_despawn_count = world.despawn_count();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(prof) = world.get_resource_mut::<ScriptStepProfile>() {
            let js_sub = self.host.last_js_timings();
            prof.calls += 1;
            prof.propagate_ns += propagate_ns;
            prof.physics_sync_ns += physics_sync_ns;
            prof.payload_prep_ns += payload_prep_ns;
            prof.encode_ns += encode_ns;
            prof.js_exec_ns += js_exec_ns;
            prof.decode_ns += decode_ns;
            prof.apply_ns += t_apply.map_or(0, |t| t.elapsed().as_nanos() as u64);
            prof.js_parse_us += js_sub.parse_us;
            prof.js_sync_us += js_sub.sync_us;
            prof.js_active_us += js_sub.active_us;
            prof.js_hooks_us += js_sub.hooks_us;
            prof.js_flush_us += js_sub.flush_us;
            prof.js_stringify_us += js_sub.stringify_us;
        }
        Ok(errors)
    }
}
