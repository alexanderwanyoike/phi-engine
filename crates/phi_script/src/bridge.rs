use crate::audio_commands;
use crate::command_error::CommandError;
use crate::entity_write::EntityWrite;
use crate::quit_control::QuitControl;
use crate::scene_change::SceneChange;
use crate::script_saves;
use crate::script_settings;
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;
use crate::ui_command_error::UiCommandError;
use phi_core::{Entity, EntityHashMap, PauseReason, Time, Vec2, Vec3, World};
use phi_input::{
    stop_vibration, vibrate, Cursor, MotorLevels, Pulse, Vibration, VibrationStrength,
};
use phi_render::DisplayControl;
use phi_scene::{
    apply_scene_command, descendants, despawn_tree, set_hidden, ComponentFile, PhysicsFields,
    PostProcessPatch, SceneCommand, SceneError, SceneLibrary, SetClothArgs, WorldPosition,
};
use phi_ui::{UiTree, UiViewport};
use std::collections::{HashMap, HashSet};

mod runtime_command;
mod step_payload;
#[cfg(test)]
pub use crate::mesh_wire::WireMesh3D;
pub use crate::wire_render_data::WireRenderData;
#[cfg(test)]
pub use crate::wire_sprite2d::WireSprite2D;
pub use runtime_command::RuntimeCommand;
#[cfg(test)]
pub use step_payload::WireEntity;
pub use step_payload::{serialize_world_entities, StepPayload, WireScriptAttachment};

pub(crate) fn script_parent(
    world: &World,
    ids: &HashMap<i64, Entity>,
    id: Option<i64>,
) -> Result<Option<Entity>, CommandError> {
    id.map(|id| {
        ids.get(&id)
            .copied()
            .filter(|&entity| world.is_alive(entity))
            .ok_or(CommandError::UnknownParent(id))
    })
    .transpose()
}

pub(crate) struct CommandEffects<'a> {
    pub ui: &'a mut ScriptUi,
    pub transforms: &'a mut TransformSync,
    pub sounds: &'a mut ScriptSounds,
}

/// Applies the commands in order. Gives the errors of refused commands and the
/// recoverable errors that the scripts reported. The other commands still apply.
pub fn apply_runtime_commands(
    world: &mut World,
    js_to_world: &mut HashMap<i64, Entity>,
    world_to_js: &mut EntityHashMap<i64>,
    script_spawned: &mut Vec<Entity>,
    effects: CommandEffects<'_>,
    cmds: Vec<RuntimeCommand>,
) -> Vec<CommandError> {
    let CommandEffects {
        ui,
        transforms,
        sounds,
    } = effects;
    let mut errors = Vec::new();
    let mut despawned_ids = HashSet::new();
    for cmd in cmds {
        if cmd.is_audio() {
            sounds.resend();
        }
        match cmd {
            RuntimeCommand::PlayAnimation(raw) => {
                errors.extend(crate::play_animation::apply(world, js_to_world, raw).err());
            }
            RuntimeCommand::SetAnimationLayer(raw) => {
                errors.extend(
                    crate::animation_layer_commands::set_layer(world, js_to_world, raw).err(),
                );
            }
            RuntimeCommand::StopAnimation(raw) => {
                errors.extend(crate::animation_layer_commands::stop(world, js_to_world, raw).err());
            }
            RuntimeCommand::SetParticles(raw) => {
                errors.extend(crate::particle_commands::set(world, js_to_world, raw).err());
            }
            RuntimeCommand::ClearParticles(raw) => {
                errors.extend(crate::particle_commands::clear(world, js_to_world, raw).err());
            }
            RuntimeCommand::SetParticleEmitter(raw) => {
                errors.extend(crate::particle_commands::set_emitter(world, js_to_world, raw).err());
            }
            RuntimeCommand::BurstParticles(raw) => {
                errors.extend(crate::particle_commands::burst(world, js_to_world, raw).err());
            }
            RuntimeCommand::Spawn {
                local_id,
                parent,
                name,
                tag,
                hidden,
                transform2d,
                transform3d,
                render,
                mut physics,
                particles,
            } => {
                let joint = physics.joint.take();
                let parent_entity = match script_parent(world, js_to_world, parent) {
                    Ok(parent) => parent,
                    Err(error) => {
                        errors.push(error);
                        continue;
                    }
                };
                let entity = world.spawn();
                let write = EntityWrite {
                    name_and_tag: [name.map(ComponentFile::Name), tag.map(ComponentFile::Tag)]
                        .into_iter()
                        .flatten()
                        .collect(),
                    transform2d,
                    transform3d,
                    render,
                };
                match write.apply(world, entity, local_id) {
                    Ok(rotation) => errors.extend(rotation.map(CommandError::from)),
                    Err(error) => {
                        world.despawn(entity);
                        errors.push(error);
                        continue;
                    }
                }
                if let Err(error) = apply_physics_fields(world, entity, physics) {
                    errors.push(CommandError::SpawnPhysics {
                        local_id,
                        source: error,
                    });
                    world.despawn(entity);
                    continue;
                }
                if hidden {
                    set_hidden(world, entity, true);
                }
                if let Some(raw) = particles {
                    if let Err(error) = crate::particle_commands::spawn(world, entity, raw) {
                        world.despawn(entity);
                        errors.push(CommandError::SpawnParticles {
                            local_id,
                            source: Box::new(error),
                        });
                        continue;
                    }
                }
                if let Some(parent_entity) = parent_entity {
                    let command = SceneCommand::SetParent {
                        id: entity.to_u64(),
                        parent: Some(parent_entity.to_u64()),
                        keep_world: false,
                        teleport: false,
                    };
                    if let Err(error) = apply_scene_command(world, command) {
                        world.despawn(entity);
                        errors.push(error.into());
                        continue;
                    }
                    transforms.reparented(world, entity, local_id, parent, false);
                }
                // A joint needs the body above it, so it comes after the parent.
                if joint.is_some() {
                    let id = entity.to_u64();
                    let command = SceneCommand::SetJoint { id, joint };
                    if let Err(source) = apply_scene_command(world, command) {
                        errors.push(CommandError::SpawnPhysics { local_id, source });
                        despawn_tree(world, entity);
                        continue;
                    }
                }
                js_to_world.insert(local_id, entity);
                world_to_js.insert(entity, local_id);
                script_spawned.push(entity);
            }
            RuntimeCommand::SpawnPrefab(command) => {
                if let Err(error) =
                    command.apply(world, js_to_world, world_to_js, script_spawned, transforms)
                {
                    errors.push(error);
                }
            }
            RuntimeCommand::SyncEntity {
                id,
                hidden,
                transform2d,
                transform3d,
                render,
                physics,
            } => {
                if let Some(&entity) = js_to_world.get(&id) {
                    if world.is_alive(entity) {
                        // The scripts send `hidden` once, so a refused value of this command
                        // must not lose it.
                        if let Some(hidden) = hidden {
                            set_hidden(world, entity, hidden);
                        }
                        let write = EntityWrite {
                            transform2d,
                            transform3d,
                            render,
                            ..Default::default()
                        };
                        match write.apply(world, entity, id) {
                            Ok(rotation) => {
                                errors.extend(rotation.map(CommandError::from));
                                errors.extend(
                                    apply_physics_fields(world, entity, physics)
                                        .err()
                                        .map(CommandError::from),
                                );
                            }
                            Err(error) => errors.push(error),
                        }
                    }
                }
            }
            RuntimeCommand::ResetInterpolation { id } => match js_to_world.get(&id) {
                Some(entity) => errors.extend(
                    apply_scene_command(
                        world,
                        SceneCommand::ResetPhysicsInterpolation {
                            id: entity.to_u64(),
                        },
                    )
                    .err()
                    .map(CommandError::from),
                ),
                None => errors.push(CommandError::UnknownInterpolationBody(id)),
            },
            RuntimeCommand::ApplyImpulse { id, impulse, at } => errors.extend(
                apply_to_entity(
                    world,
                    js_to_world,
                    id,
                    CommandError::UnknownImpulseBody,
                    |id| SceneCommand::ApplyImpulse {
                        id,
                        impulse: Vec3::from_array(impulse),
                        at: at.map(Vec3::from_array),
                    },
                )
                .err(),
            ),
            RuntimeCommand::ApplyImpulse2D { id, impulse, at } => errors.extend(
                apply_to_entity(
                    world,
                    js_to_world,
                    id,
                    CommandError::UnknownImpulseBody,
                    |id| SceneCommand::ApplyImpulse2D {
                        id,
                        impulse: Vec2::from_array(impulse),
                        at: at.map(Vec2::from_array),
                    },
                )
                .err(),
            ),
            RuntimeCommand::StartRagdoll { id, from, strength } => errors.extend(
                apply_to_entity(
                    world,
                    js_to_world,
                    id,
                    CommandError::UnknownRigModel,
                    |id| SceneCommand::StartRagdoll { id, from, strength },
                )
                .err(),
            ),
            RuntimeCommand::StopRagdoll { id, blend } => errors.extend(
                apply_to_entity(
                    world,
                    js_to_world,
                    id,
                    CommandError::UnknownRigModel,
                    |id| SceneCommand::StopRagdoll { id, blend },
                )
                .err(),
            ),
            RuntimeCommand::SetCloth {
                id,
                cloth,
                enabled,
                set,
                reset,
            } => errors.extend(
                apply_to_entity(
                    world,
                    js_to_world,
                    id,
                    CommandError::UnknownClothModel,
                    |id| {
                        SceneCommand::SetCloth(Box::new(SetClothArgs {
                            id,
                            cloth,
                            enabled,
                            set,
                            reset,
                        }))
                    },
                )
                .err(),
            ),
            RuntimeCommand::Despawn { id } => {
                if let Some(&entity) = js_to_world.get(&id) {
                    for removed in descendants(world, entity).into_iter().rev().chain([entity]) {
                        if let Some(removed_id) = world_to_js.remove(&removed) {
                            js_to_world.remove(&removed_id);
                            despawned_ids.insert(removed_id);
                            transforms.removed(removed_id);
                        }
                    }
                    despawn_tree(world, entity);
                }
            }
            RuntimeCommand::SetParent {
                id,
                parent,
                keep_world,
            } => {
                if despawned_ids.contains(&id) {
                    continue;
                }
                let Some(&entity) = js_to_world
                    .get(&id)
                    .filter(|&&entity| world.is_alive(entity))
                else {
                    errors.push(CommandError::UnknownHierarchyEntity(id));
                    continue;
                };
                match script_parent(world, js_to_world, parent).and_then(|parent_entity| {
                    let command = SceneCommand::SetParent {
                        id: entity.to_u64(),
                        parent: parent_entity.map(Entity::to_u64),
                        keep_world,
                        teleport: false,
                    };
                    apply_scene_command(world, command).map_err(CommandError::from)
                }) {
                    Ok(_) => transforms.reparented(world, entity, id, parent, keep_world),
                    Err(error) => {
                        transforms.reject_parent(world, js_to_world, entity, id);
                        errors.push(error);
                    }
                }
            }
            RuntimeCommand::SetWorldPosition {
                id,
                position2d,
                position3d,
            } => {
                let position = match (position2d, position3d) {
                    (Some(value), None) => WorldPosition::TwoD(value),
                    (None, Some(value)) => WorldPosition::ThreeD(value),
                    _ => {
                        errors.push(CommandError::WorldPositionDimensions);
                        continue;
                    }
                };
                if despawned_ids.contains(&id) {
                    continue;
                }
                let Some(&entity) = js_to_world.get(&id) else {
                    errors.push(CommandError::UnknownTransformEntity(id));
                    continue;
                };
                let command = SceneCommand::SetWorldPosition {
                    id: entity.to_u64(),
                    position,
                    teleport: false,
                };
                match apply_scene_command(world, command) {
                    Ok(_) => transforms.moved(world, entity, id, position),
                    Err(error) => errors.push(error.into()),
                }
            }
            RuntimeCommand::SetShadowMarkers { id, patch } => {
                let Some(entity) = js_to_world.get(&id) else {
                    errors.push(CommandError::MissingShadowMarkerEntity(id));
                    continue;
                };
                let command = SceneCommand::SetShadowMarkers {
                    id: entity.to_u64(),
                    patch,
                };
                errors.extend(
                    apply_scene_command(world, command)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::SetCamera2d {
                x,
                y,
                half_height,
                layers,
            } => {
                errors.extend(
                    apply_scene_command(
                        world,
                        SceneCommand::SetCamera2D {
                            x: Some(x),
                            y: Some(y),
                            half_height,
                            layers,
                        },
                    )
                    .err()
                    .map(CommandError::from),
                );
            }
            RuntimeCommand::SetCamera3d {
                position,
                target,
                fov_y_degrees,
                layers,
            } => {
                errors.extend(
                    apply_scene_command(
                        world,
                        SceneCommand::SetCamera3D {
                            position: Some(position),
                            target: Some(target),
                            fov_y_degrees,
                            layers,
                        },
                    )
                    .err()
                    .map(CommandError::from),
                );
            }
            RuntimeCommand::SetPostProcess {
                bloom_intensity,
                saturation,
                exposure,
                tonemap,
                vignette,
            } => {
                let result = apply_scene_command(
                    world,
                    SceneCommand::SetPostProcess(PostProcessPatch {
                        bloom_intensity,
                        saturation,
                        exposure,
                        tonemap,
                        vignette,
                        ..Default::default()
                    }),
                );
                errors.extend(result.err().map(CommandError::PostProcess));
            }
            RuntimeCommand::SetEnvironment { patch } => {
                errors.extend(
                    apply_scene_command(world, SceneCommand::SetEnvironment(patch))
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::Preload { paths } => {
                errors.extend(
                    crate::asset_preload::preload(world, paths)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::PlaySound(command) => {
                errors.extend(sounds.play(world, &command).err().map(CommandError::from));
            }
            RuntimeCommand::StopSound { id, fade_seconds } => {
                errors.extend(
                    sounds
                        .stop(world, id, fade_seconds)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::SetSoundVolume {
                id,
                volume,
                seconds,
            } => {
                errors.extend(
                    sounds
                        .set_volume(world, id, volume, seconds)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::SetAudioVolume { volume } => {
                errors.extend(
                    audio_commands::set_volume(world, volume)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::StopBus(command) => {
                errors.extend(
                    audio_commands::stop_bus(world, &command)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::SetBus(command) => {
                errors.extend(
                    audio_commands::set_bus(world, &command)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::SetPaused { paused } => {
                let time = world.resource_or_default::<Time>();
                if paused {
                    time.paused = Some(PauseReason::Game);
                } else {
                    time.resume();
                }
            }
            RuntimeCommand::SetCursor {
                mode,
                free_in_menus,
            } => {
                world
                    .resource_or_default::<Cursor>()
                    .set_mode(mode, free_in_menus);
            }
            RuntimeCommand::Vibrate { low, high, seconds } => {
                let pulse =
                    MotorLevels::new(low, high).and_then(|levels| Pulse::new(levels, seconds));
                match pulse {
                    Ok(pulse) => vibrate(world, pulse),
                    Err(error) => errors.push(error.into()),
                }
            }
            RuntimeCommand::StopVibration => stop_vibration(world),
            RuntimeCommand::SetVibration { strength } => match VibrationStrength::new(strength) {
                Ok(strength) => world
                    .resource_or_default::<Vibration>()
                    .set_strength(strength),
                Err(error) => errors.push(CommandError::VibrationStrength(error)),
            },
            RuntimeCommand::SetTextScale { scale } => {
                let viewport = world.resource_or_default::<UiViewport>();
                let error = viewport.set_text_scale(scale).err();
                errors.extend(error.map(|error| UiCommandError::from(error).into()));
            }
            RuntimeCommand::WriteSave(command) => {
                errors.extend(
                    script_saves::write(world, command)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::DeleteSave(command) => {
                errors.extend(
                    script_saves::delete(world, &command)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::MarkSaveDamaged(command) => {
                errors.extend(
                    script_saves::mark_damaged(world, &command)
                        .err()
                        .map(CommandError::from),
                );
            }
            RuntimeCommand::SaveSettings => errors.extend(script_settings::save(world).err()),
            RuntimeCommand::ResetSettings => errors.extend(script_settings::reset(world).err()),
            RuntimeCommand::ApplyDisplay(command) => {
                let display = world.resource_or_default::<DisplayControl>();
                errors.extend(command.run(display).err().map(CommandError::from));
            }
            RuntimeCommand::ConfirmDisplay => {
                world.resource_or_default::<DisplayControl>().confirm();
            }
            RuntimeCommand::RevertDisplay => {
                world.resource_or_default::<DisplayControl>().revert();
            }
            RuntimeCommand::Quit => world.resource_or_default::<QuitControl>().request(),
            RuntimeCommand::ChangeScene { path } => {
                match world.resource_or_default::<SceneLibrary>().get(&path) {
                    Ok(scene) => {
                        let scene = SceneChange::new(scene.clone(), path);
                        world.insert_resource(scene);
                    }
                    Err(error) => errors.push(error.into()),
                }
            }
            RuntimeCommand::UiCreate(create) => {
                errors.extend(ui.create(world, create).err().map(CommandError::from));
            }
            RuntimeCommand::UiUpdate { id, props } => {
                errors.extend(ui.update(world, id, props).err().map(CommandError::from));
            }
            RuntimeCommand::UiRemove { id } => {
                let tree = world.resource_or_default::<UiTree>();
                errors.extend(ui.remove(tree, id).err().map(CommandError::from));
            }
            RuntimeCommand::Log { message } => {
                tracing::info!(target: "phi_script", "{message}");
            }
            RuntimeCommand::LifecycleError { message } => {
                errors.push(CommandError::Lifecycle(message));
            }
        }
    }
    errors
}

/// A scene command on the entity of the script id `id`, or the error `unknown`.
fn apply_to_entity(
    world: &mut World,
    js_to_world: &HashMap<i64, Entity>,
    id: i64,
    unknown: fn(i64) -> CommandError,
    command: impl FnOnce(u64) -> SceneCommand,
) -> Result<(), CommandError> {
    let entity = js_to_world.get(&id).ok_or(unknown(id))?;
    apply_scene_command(world, command(entity.to_u64()))?;
    Ok(())
}

fn apply_physics_fields(
    world: &mut World,
    entity: Entity,
    fields: PhysicsFields,
) -> Result<(), SceneError> {
    if fields.is_empty() {
        return Ok(());
    }
    apply_scene_command(
        world,
        SceneCommand::SetPhysics {
            id: entity.to_u64(),
            fields: Box::new(fields),
        },
    )?;
    Ok(())
}

#[cfg(test)]
#[path = "sprite_image_sync_tests.rs"]
mod sprite_image_sync_tests;
#[cfg(test)]
mod tests;
