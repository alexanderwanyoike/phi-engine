use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use phi_core::{Entity, EntityHashMap, PauseReason, Time, World};
use phi_input::{stop_vibration, InputSnapshot};
use phi_scene::{
    despawn_tree, propagate_transforms, set_parent, Children, CollisionLayerNames, KeepTransform,
    SceneDocument,
};
use phi_storage::Storage;
use phi_ui::{UiEvents, UiTree, UiViewport};

use crate::animation_catalog::AnimationCatalog;
use crate::asset_states::AssetStates;
use crate::bridge::{
    apply_runtime_commands, serialize_world_entities, CommandEffects, RuntimeCommand, StepPayload,
};
use crate::command_error::CommandError;
use crate::image_sizes::ImageSizes;
use crate::phase_calls::PhaseContext;
use crate::physics_worlds::PhysicsWorlds;
use crate::prefab_snapshots::PrefabSnapshots;
use crate::quit_control::QuitControl;
use crate::removed_entities::forget_removed_entities;
use crate::scene_change::SceneChange;
use crate::script_copies::{CopyChanges, ScriptCopies};
use crate::script_display::ScriptDisplay;
use crate::script_phase::ScriptPhase;
use crate::script_saves::ScriptSaves;
use crate::script_settings;
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;
use crate::wire_animation::{AnimatorMarkerNames, AnimatorTargets};
use crate::wire_body_pose::WireBodyPoses;
use crate::wire_display::WireDisplay;
use crate::wire_interpolated_pose::read_interpolated_poses;
use crate::wire_main_views::WireMainViews;
use crate::wire_marker_event::read_marker_events;
use crate::wire_particles::{read_particles_updates, AcceptedParticles};
use crate::wire_physics_event::read_physics_events;
use crate::wire_rig::{read_rig_updates, AcceptedRigs};
use crate::wire_vibration::WireVibration;
use crate::wire_viewport::WireViewport;
use crate::{ScriptError, ScriptHost, SoundPaths};

/// One loaded script bundle and the entity IDs that its scripts know.
pub struct ScriptSession {
    host: ScriptHost,
    js_to_world: HashMap<i64, Entity>,
    world_to_js: EntityHashMap<i64>,
    script_spawned: Vec<Entity>,
    ui: ScriptUi,
    transforms: TransformSync,
    copies: ScriptCopies,
    sounds: ScriptSounds,
    saves: ScriptSaves,
    display: ScriptDisplay,
    sound_paths_revision: Option<u64>,
    next_world_js_id: i64,
    /// The scripts have accepted the world entities with IDs up to this one.
    last_accepted_id: i64,
    last_step_failed: bool,
    prefab_snapshots: PrefabSnapshots,
    last_body_poses: WireBodyPoses,
    rejected_spawns: Vec<i64>,
    /// The ids of the entities that left the world and of the refused spawns since the last
    /// accepted step, sorted.
    dead_ids: Vec<i64>,
    asset_states: AssetStates,
    image_sizes: ImageSizes,
    animation_catalog: AnimationCatalog,
    accepted_animation_targets: AnimatorTargets,
    accepted_animator_markers: AnimatorMarkerNames,
    accepted_particles: AcceptedParticles,
    accepted_rigs: AcceptedRigs,
}

impl ScriptSession {
    pub fn new(host: ScriptHost) -> Self {
        Self {
            host,
            js_to_world: HashMap::new(),
            world_to_js: EntityHashMap::default(),
            script_spawned: Vec::new(),
            ui: ScriptUi::default(),
            transforms: TransformSync::default(),
            copies: ScriptCopies::default(),
            sounds: ScriptSounds::default(),
            saves: ScriptSaves::default(),
            display: ScriptDisplay::default(),
            sound_paths_revision: None,
            next_world_js_id: 1,
            last_accepted_id: 0,
            last_step_failed: false,
            prefab_snapshots: PrefabSnapshots::default(),
            last_body_poses: WireBodyPoses::default(),
            rejected_spawns: Vec::new(),
            dead_ids: Vec::new(),
            asset_states: AssetStates::default(),
            image_sizes: ImageSizes::default(),
            animation_catalog: AnimationCatalog::default(),
            accepted_animation_targets: AnimatorTargets::default(),
            accepted_animator_markers: AnimatorMarkerNames::default(),
            accepted_particles: AcceptedParticles::default(),
            accepted_rigs: AcceptedRigs::default(),
        }
    }

    /// Removes what the scripts of this session made in the world.
    pub fn stop(self, world: &mut World) {
        self.sounds.stop_all(world);
        stop_vibration(world);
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
            phi_scene::ScenePrepareError::TextureLink(source) => {
                ScriptError::ScenePlacement(source.into())
            }
            phi_scene::ScenePrepareError::TextureCamera(source) => {
                ScriptError::ScenePlacement(source.into())
            }
            phi_scene::ScenePrepareError::ViewLayer(source) => {
                ScriptError::ScenePlacement(source.into())
            }
            phi_scene::ScenePrepareError::Physics(source) => ScriptError::ScenePhysics(source),
            phi_scene::ScenePrepareError::Prefab(source) => ScriptError::PrefabPlacement(source),
            phi_scene::ScenePrepareError::Assets(source) => ScriptError::ScenePlacement(source),
            phi_scene::ScenePrepareError::Sprite(source) => {
                ScriptError::ScenePlacement(source.into())
            }
            phi_scene::ScenePrepareError::Markers(source) => {
                ScriptError::ScenePlacement(phi_scene::SceneError::Markers(source))
            }
        })?;
        let ended = self.step(world, ScriptPhase::EndScene);
        // After `onDestroy()`, so that a pulse of the old scene does not play in the new one.
        stop_vibration(world);
        // An onDestroy() cannot know that the scene ends, so its request for a scene, such as
        // the next level when a boss goes, must not replace the scene that loads now.
        world.remove_resource::<SceneChange>();
        if let Some(tree) = world.get_resource_mut::<UiTree>() {
            std::mem::take(&mut self.ui).remove_all(tree);
        }
        prepared.load(world).map_err(ScriptError::ScenePlacement)?;
        // Script ids never repeat, so after a failed end the scripts can still destroy the
        // entities of the old scene by these ids. The ids that already wait stay in the lists.
        if ended.is_err() {
            self.dead_ids.extend(self.js_to_world.keys());
            self.dead_ids.sort_unstable();
        } else {
            self.dead_ids.clear();
            self.rejected_spawns.clear();
        }
        self.js_to_world.clear();
        self.world_to_js.clear();
        self.last_body_poses = WireBodyPoses::default();
        self.accepted_animation_targets.clear();
        self.accepted_animator_markers.clear();
        self.accepted_particles.clear();
        self.accepted_rigs.clear();
        self.script_spawned.clear();
        self.transforms.reset_for_scene(ended.is_err());
        self.copies.clear();
        self.prefab_snapshots = PrefabSnapshots::default();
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
        if phase != ScriptPhase::EndScene {
            propagate_transforms(world);
        }
        let time = world.get_resource::<Time>().copied().unwrap_or_default();
        let audio = self.sounds.refresh(world, self.last_step_failed);
        let saves_revision = world.get_resource::<Storage>().map(Storage::revision);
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
        let animation_snapshot = self.animation_catalog.prepare(world);
        let animator_snapshot = crate::wire_animation::read_animator_updates(
            world,
            &self.world_to_js,
            &self.accepted_animation_targets,
            &self.accepted_animator_markers,
            self.last_step_failed,
        )?;
        let views = WireMainViews::from_world(world)?;
        let (display, is_new_display) = self.display.take(world);
        let physics = PhysicsWorlds::take(world);
        let current_body_poses;
        let particles_snapshot;
        let rig_snapshot;
        let (cmds_result, context, transforms) = {
            let (new_entities, mut transforms) = {
                self.dead_ids.extend(forget_removed_entities(
                    world,
                    &mut self.world_to_js,
                    &mut self.js_to_world,
                ));
                self.dead_ids.sort_unstable();
                let new_entities = match serialize_world_entities(
                    world,
                    &mut self.world_to_js,
                    &mut self.js_to_world,
                    &mut self.next_world_js_id,
                    self.last_accepted_id,
                ) {
                    Ok(entities) => entities,
                    Err(error) => {
                        physics.put_back(world);
                        return Err(error.into());
                    }
                };
                let mut transforms = self.transforms.prepare(
                    world,
                    &self.world_to_js,
                    &self.js_to_world,
                    self.last_accepted_id,
                );
                self.transforms.retain_for_cleanup(
                    &mut transforms.reads,
                    &self.dead_ids,
                    phase == ScriptPhase::EndScene,
                );
                (new_entities, transforms)
            };
            current_body_poses = WireBodyPoses::read(world, &self.world_to_js);
            rig_snapshot = read_rig_updates(
                world,
                physics.three.as_ref(),
                &self.world_to_js,
                &self.accepted_rigs,
                self.last_step_failed,
            );
            particles_snapshot = read_particles_updates(
                world,
                &self.world_to_js,
                &self.accepted_particles,
                self.last_accepted_id,
                self.last_step_failed,
            );
            let changes = if phase == ScriptPhase::EndScene {
                CopyChanges {
                    updates: Vec::new(),
                    reads: self.copies.last_reads(),
                }
            } else {
                match self
                    .copies
                    .updates(world, &self.js_to_world, &current_body_poses)
                {
                    Ok(changes) => changes,
                    Err(error) => {
                        physics.put_back(world);
                        return Err(error.into());
                    }
                }
            };
            let body_poses = current_body_poses.changed_since(&self.last_body_poses);
            let interpolated_poses = read_interpolated_poses(world, &self.world_to_js);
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
                collision_layers: world.get_resource::<CollisionLayerNames>().map_or_else(
                    || Cow::Owned(CollisionLayerNames::default().names().to_vec()),
                    |layers| Cow::Borrowed(layers.names()),
                ),
                views,
                sound_paths: world
                    .get_resource::<SoundPaths>()
                    .filter(|_| sound_paths_revision.is_some())
                    .map(SoundPaths::paths),
                audio: audio.as_ref(),
                saves: self.saves.changes(world),
                settings_save: script_settings::save_state(world),
                vibration: WireVibration::of(world),
                display: is_new_display.then(|| WireDisplay::new(&display)),
                new_entities,
                image_sizes: Cow::Borrowed(self.image_sizes.snapshot(world)),
                prefabs: prefab_snapshot.as_ref().map(|snapshot| snapshot.wire()),
                asset_states: &asset_snapshot.changes,
                animation_models: animation_snapshot.models.as_ref(),
                animator_updates: animator_snapshot.updates,
                particles_updates: particles_snapshot.updates,
                rig_updates: rig_snapshot.updates,
                world_links: &transforms.world_updates,
                local_transforms: &transforms.local_updates,
                entity_updates: changes.updates,
                local_reads: changes.reads.ids(),
                stale_tree: transforms.stale_tree,
                removed_ids: &transforms.removed_ids,
                parent_updates: &transforms.parent_updates,
                dead_ids: &self.dead_ids,
                body_poses: body_poses.three,
                body_poses_2d: body_poses.two,
                physics_events: if phase == ScriptPhase::Physics {
                    read_physics_events(world, &self.world_to_js)
                } else {
                    Vec::new()
                },
                marker_events: if phase == ScriptPhase::Markers {
                    read_marker_events(world, &self.world_to_js)
                } else {
                    Vec::new()
                },
                interpolated_poses: interpolated_poses.three,
                interpolated_poses_2d: interpolated_poses.two,
                rejected_spawns: &self.rejected_spawns,
                last_step_failed: self.last_step_failed,
            };
            let context = PhaseContext {
                world_reads: std::mem::take(&mut transforms.reads),
                local_reads: changes.reads,
                physics,
                display,
                phase,
                fixed_dt: time.fixed_dt,
                js_to_world: std::mem::take(&mut self.js_to_world),
                world_to_js: std::mem::take(&mut self.world_to_js),
            };
            let (result, mut context) = self
                .host
                .calls()
                .with_context(context, || self.host.step(&payload));
            if result.is_err() {
                self.copies.retry(world, &context.js_to_world, &payload);
                self.last_body_poses
                    .forget(&payload.body_poses_2d, &payload.body_poses);
            }
            transforms.reads = std::mem::take(&mut context.world_reads);
            (result, context, transforms)
        };
        self.js_to_world = context.js_to_world;
        self.world_to_js = context.world_to_js;
        context.physics.put_back(world);

        self.last_step_failed = cmds_result.is_err();
        let cmds = match cmds_result {
            Ok(cmds) => cmds,
            Err(error) => {
                self.transforms.retry(transforms);
                // The next step then tells the scripts when an entity loses its particles.
                for (entity, particles) in particles_snapshot.current {
                    self.accepted_particles.entry(entity).or_insert(particles);
                }
                self.keep_saves_of_failed_step(world);
                return Err(error);
            }
        };
        self.dead_ids.clear();
        self.asset_states.accept(asset_snapshot);
        self.animation_catalog.accept(animation_snapshot);
        self.accepted_animation_targets = animator_snapshot.targets;
        crate::wire_animation::accept_marker_names(
            &mut self.accepted_animator_markers,
            world,
            animator_snapshot.markers,
        );
        self.accepted_particles = particles_snapshot.current;
        self.accepted_rigs = rig_snapshot.current;
        self.sounds.accept(audio);
        self.saves.accept(saves_revision);
        self.display.accept(context.display);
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
        self.last_body_poses = current_body_poses;
        self.rejected_spawns.clear();
        let spawn_ids: Vec<i64> = cmds
            .iter()
            .flat_map(|cmd| cmd.spawn_ids())
            .copied()
            .collect();
        let rig_ids: Vec<i64> = cmds.iter().filter_map(RuntimeCommand::rig_id).collect();
        let mut errors = self.apply(world, cmds);
        for id in rig_ids {
            if let Some(model) = self.js_to_world.get(&id) {
                self.accepted_rigs.remove(model);
            }
        }
        self.rejected_spawns
            .extend(errors.iter().filter_map(|error| match error {
                CommandError::SpawnPhysics { local_id, .. } => Some(*local_id),
                _ => None,
            }));
        // A refused spawn already has a script copy, so the scripts must destroy it with its
        // onDestroy and its children.
        self.dead_ids.extend(
            spawn_ids.into_iter().filter(|id| {
                !self.js_to_world.contains_key(id) && !self.rejected_spawns.contains(id)
            }),
        );
        self.dead_ids.sort_unstable();
        if phase != ScriptPhase::EndScene {
            self.copies
                .refresh(world, &self.world_to_js, &context.local_reads);
            if let Some(mut change) = world.remove_resource::<SceneChange>() {
                match change.request_assets(world) {
                    Ok(()) => world.insert_resource(change),
                    Err(error) => errors.push(error.into()),
                }
            }
        }
        Ok(errors)
    }

    /// The commands that Rust also applies have no part in the retry of the other changes, because
    /// a page has no next step after a script error.
    fn keep_saves_of_failed_step(&mut self, world: &mut World) {
        match self.host.take_saves() {
            Ok(saves) => {
                for error in self.apply(world, saves) {
                    tracing::error!(%error, "Script command failed");
                }
            }
            Err(error) => tracing::error!(%error, "Cannot keep the saves of the failed step"),
        }
    }

    fn apply(&mut self, world: &mut World, commands: Vec<RuntimeCommand>) -> Vec<CommandError> {
        apply_runtime_commands(
            world,
            &mut self.js_to_world,
            &mut self.world_to_js,
            &mut self.script_spawned,
            CommandEffects {
                ui: &mut self.ui,
                transforms: &mut self.transforms,
                sounds: &mut self.sounds,
            },
            commands,
        )
    }
}
