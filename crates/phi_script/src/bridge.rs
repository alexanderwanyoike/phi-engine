use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use phi_core::{
    Color, Entity, Name, PauseReason, Quat, Tag, Time, Transform2D, Transform3D, Vec2, Vec3, World,
};
use phi_input::{Cursor, CursorMode, InputSnapshot};
use phi_scene::{
    ancestors, apply_scene_command, descendants, despawn_tree, Camera2D, Camera3D,
    EnvironmentPatch, Mesh3D, PhysicsFields, PointLight, PostProcessPatch, SceneCommand,
    SceneError, SceneLibrary, ScriptComponents, ShadowMarkerPatch, SpotLight, Sprite2D,
    SpriteAssetError, Tonemap, WorldPosition,
};
use phi_ui::{ElementId, UiEvent, UiTree, UiViewport};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::command_error::CommandError;
pub use crate::mesh_wire::WireMesh3D;
use crate::quit_control::QuitControl;
use crate::scene_change::SceneChange;
use crate::script_phase::ScriptPhase;
use crate::script_rotation::{script_rotation, RotationError};
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;
use crate::ui_command_error::UiCommandError;
use crate::wire_body_pose::WireBodyPose3D;
use crate::wire_interpolated_pose::WireInterpolatedPose3D;
use crate::wire_physics_data::WirePhysicsData;
use crate::wire_physics_event::WirePhysicsEvent;
use crate::wire_prefab::{SpawnPrefabCommand, WirePrefabs};
pub use crate::wire_sprite2d::WireSprite2D;
use crate::wire_transforms::{TransformUpdate, WireTransform2D, WireTransform3D};
use crate::wire_ui_create::WireUiCreate;
use crate::wire_viewport::WireViewport;

#[derive(Debug, Serialize, Deserialize)]
pub struct WirePointLight {
    pub color: [f32; 4],
    pub intensity: f32,
    pub radius: f32,
    pub shadows: bool,
    pub shadow_depth_bias: f32,
    pub shadow_normal_bias: f32,
}

pub type WireSpotLight = SpotLight<[f32; 4]>;

impl From<&PointLight> for WirePointLight {
    fn from(light: &PointLight) -> Self {
        Self {
            color: light.color.to_array(),
            intensity: light.intensity,
            radius: light.radius,
            shadows: light.shadows,
            shadow_depth_bias: light.shadow_depth_bias,
            shadow_normal_bias: light.shadow_normal_bias,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct WireScriptAttachment<'a> {
    pub component: &'a str,
    pub props: &'a serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct WireEntity<'a> {
    pub id: i64,
    pub parent: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) world_transform2d: Option<WireTransform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) world_transform3d: Option<WireTransform3D>,
    pub name: Option<&'a str>,
    pub tag: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<WireTransform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<WireSprite2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<WireTransform3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<WireMesh3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_light: Option<WirePointLight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot_light: Option<WireSpotLight>,
    #[serde(flatten)]
    pub(crate) physics: WirePhysicsData<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<WireScriptAttachment<'a>>,
}

#[derive(Debug, Serialize)]
pub struct StepPayload<'a> {
    pub phase: ScriptPhase,
    pub dt: f32,
    pub fixed_dt: f32,
    pub fixed_fraction: f32,
    pub interpolation_enabled: bool,
    pub elapsed: f64,
    pub frame: u64,
    pub paused: bool,
    pub pause_reason: Option<PauseReason>,
    pub input: InputSnapshot,
    pub viewport: WireViewport,
    /// The element events of this frame. Only the update phase gets them, so that each
    /// event reaches the scripts once, also while the game is paused.
    pub ui_events: Vec<UiEvent>,
    /// The host can close the game, so `Game.quit()` works.
    pub can_quit: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collision_layers: Option<Cow<'a, [String]>>,
    /// The current project sound paths until the scripts accept the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_paths: Option<&'a BTreeSet<String>>,
    /// The current data of the entities that the scripts have not accepted, in tree order.
    pub new_entities: Vec<WireEntity<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_sizes: Option<BTreeMap<String, [u32; 2]>>,
    pub(crate) prefabs: Option<WirePrefabs<'a>>,
    pub(crate) asset_states: &'a [crate::asset_states::WireAssetState],
    pub(crate) world_transforms: &'a [TransformUpdate],
    pub(crate) local_transforms: &'a [TransformUpdate],
    pub(crate) stale_tree: bool,
    pub(crate) removed_ids: &'a [i64],
    pub(crate) parent_updates: &'a [crate::transform_sync::ParentUpdate],
    pub body_poses: Vec<WireBodyPose3D>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub physics_events: Vec<WirePhysicsEvent>,
    pub interpolated_poses: Vec<WireInterpolatedPose3D>,
    pub rejected_spawns: &'a [i64],
    /// Entity IDs previously known to scripts that are no longer alive in the world.
    pub dead_ids: Vec<i64>,
    /// The last step failed, so the world may not have its changes.
    pub last_step_failed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum RuntimeCommand {
    Spawn {
        local_id: i64,
        parent: Option<i64>,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        tag: Option<String>,
        #[serde(default)]
        transform2d: Option<WireTransform2D>,
        #[serde(default)]
        sprite2d: Option<WireSprite2D>,
        #[serde(default)]
        transform3d: Option<WireTransform3D>,
        #[serde(default)]
        mesh3d: Option<WireMesh3D>,
        #[serde(default)]
        point_light: Option<WirePointLight>,
        #[serde(default)]
        spot_light: Option<WireSpotLight>,
        #[serde(flatten)]
        physics: PhysicsFields,
    },
    SpawnPrefab(SpawnPrefabCommand),
    SyncEntity {
        id: i64,
        #[serde(default)]
        transform2d: Option<WireTransform2D>,
        #[serde(default)]
        sprite2d: Option<WireSprite2D>,
        #[serde(default)]
        transform3d: Option<WireTransform3D>,
        #[serde(default)]
        mesh3d: Option<WireMesh3D>,
        #[serde(default)]
        point_light: Option<WirePointLight>,
        #[serde(default)]
        spot_light: Option<WireSpotLight>,
        #[serde(flatten)]
        physics: PhysicsFields,
    },
    SyncT2dBatch {
        ids: Vec<i64>,
        data: Vec<f32>,
    },
    SyncT3dBatch {
        ids: Vec<i64>,
        data: Vec<f32>,
    },
    ResetInterpolation {
        id: i64,
    },
    ApplyImpulse {
        id: i64,
        impulse: [f32; 3],
    },
    Despawn {
        id: i64,
    },
    SetParent {
        id: i64,
        parent: Option<i64>,
        keep_world: bool,
    },
    SetWorldPosition {
        id: i64,
        position2d: Option<Vec2>,
        position3d: Option<Vec3>,
    },
    SetShadowMarkers {
        id: i64,
        patch: ShadowMarkerPatch,
    },
    #[serde(rename = "set_camera_2d")]
    SetCamera2d {
        x: f32,
        y: f32,
        #[serde(default)]
        half_height: Option<f32>,
    },
    #[serde(rename = "set_camera_3d")]
    SetCamera3d {
        position: [f32; 3],
        target: [f32; 3],
        #[serde(default)]
        fov_y_degrees: Option<f32>,
    },
    SetPostProcess {
        #[serde(default)]
        bloom_intensity: Option<f32>,
        #[serde(default)]
        saturation: Option<f32>,
        #[serde(default)]
        exposure: Option<f32>,
        #[serde(default)]
        tonemap: Option<Tonemap>,
        vignette: Option<f32>,
    },
    SetEnvironment {
        patch: EnvironmentPatch,
    },
    PlaySound {
        id: u64,
        path: String,
        volume: f32,
        #[serde(rename = "loop")]
        looped: bool,
    },
    StopSound {
        id: u64,
    },
    Preload {
        paths: Vec<String>,
    },
    SetPaused {
        paused: bool,
    },
    SetCursor {
        mode: CursorMode,
        free_in_menus: bool,
    },
    SetTextScale {
        scale: f32,
    },
    Quit,
    ChangeScene {
        path: String,
    },
    UiCreate(WireUiCreate),
    UiUpdate {
        id: ElementId,
        props: Map<String, Value>,
    },
    UiRemove {
        id: ElementId,
    },
    Log {
        message: String,
    },
    LifecycleError {
        message: String,
    },
}

/// Gives each new entity an ID in tree order. Returns the data of IDs after `last_accepted_id`.
/// Entities that scripts add have IDs below zero, so this does not include them.
pub fn serialize_world_entities<'a>(
    world: &'a World,
    world_to_js: &mut HashMap<Entity, i64>,
    js_to_world: &mut HashMap<i64, Entity>,
    next_world_js_id: &mut i64,
    last_accepted_id: i64,
) -> Result<Vec<WireEntity<'a>>, SceneError> {
    let entities = world.entities();
    if entities.iter().all(|entity| {
        world_to_js
            .get(entity)
            .is_some_and(|&id| id <= last_accepted_id)
    }) {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    let roots = entities
        .into_iter()
        .filter(|&entity| ancestors(world, entity).next().is_none());
    let tree_order = roots.flat_map(|root| std::iter::once(root).chain(descendants(world, root)));
    for entity in tree_order {
        let js_id = *world_to_js.entry(entity).or_insert_with(|| {
            let assigned = *next_world_js_id;
            *next_world_js_id += 1;
            js_to_world.insert(assigned, entity);
            assigned
        });
        if js_id <= last_accepted_id {
            continue;
        }

        let transform2d = world
            .get_component::<Transform2D>(entity)
            .map(WireTransform2D::from);
        let sprite2d = world
            .get_component::<Sprite2D>(entity)
            .map(|sprite| WireSprite2D::from_world(*sprite, world));
        let transform3d = world
            .get_component::<Transform3D>(entity)
            .map(WireTransform3D::from);
        let mesh3d = world
            .get_component::<Mesh3D>(entity)
            .map(|mesh| WireMesh3D::from_component(mesh, world))
            .transpose()?;
        let point_light = world
            .get_component::<PointLight>(entity)
            .map(WirePointLight::from);
        let scripts = world
            .get_component::<ScriptComponents>(entity)
            .map(|sc| {
                sc.0.iter()
                    .map(|a| WireScriptAttachment {
                        component: a.component.as_str(),
                        props: &a.props,
                    })
                    .collect()
            })
            .unwrap_or_default();

        let parent = ancestors(world, entity)
            .next()
            .and_then(|parent| world_to_js.get(&parent).copied());
        out.push(WireEntity {
            id: js_id,
            parent,
            world_transform2d: None,
            world_transform3d: None,
            name: world.get_component::<Name>(entity).map(|n| n.0.as_str()),
            tag: world.get_component::<Tag>(entity).map(|t| t.0.as_str()),
            transform2d,
            sprite2d,
            transform3d,
            mesh3d,
            point_light,
            spot_light: world
                .get_component::<SpotLight>(entity)
                .map(|light| light.normalized().map_color(|color| color.to_array())),
            physics: WirePhysicsData::from_world(world, entity),
            scripts,
        });
    }
    Ok(out)
}

pub fn dead_script_ids(world: &World, world_to_js: &HashMap<Entity, i64>) -> Vec<i64> {
    let mut dead = Vec::new();
    for (&entity, &id) in world_to_js {
        if !world.is_alive(entity) {
            dead.push(id);
        }
    }
    dead
}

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
    world_to_js: &mut HashMap<Entity, i64>,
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
        match cmd {
            RuntimeCommand::Spawn {
                local_id,
                parent,
                name,
                tag,
                transform2d,
                sprite2d,
                transform3d,
                mesh3d,
                point_light,
                spot_light,
                physics,
            } => {
                let parent_entity = match script_parent(world, js_to_world, parent) {
                    Ok(parent) => parent,
                    Err(error) => {
                        errors.push(error);
                        continue;
                    }
                };
                let mesh3d = match mesh3d.map(|mesh| mesh.resolve(world)).transpose() {
                    Ok(mesh) => mesh,
                    Err(error) => {
                        errors.push(error.into());
                        continue;
                    }
                };
                let entity = world.spawn();
                if let Some(n) = name {
                    world.insert_component(entity, Name(n));
                }
                if let Some(t) = tag {
                    world.insert_component(entity, Tag(t));
                }
                if let Err(error) = apply_entity_components(
                    world,
                    entity,
                    transform2d,
                    sprite2d,
                    mesh3d,
                    point_light,
                ) {
                    world.despawn(entity);
                    errors.push(error.into());
                    continue;
                }
                if let Some(t) = transform3d {
                    let error = apply_transform3d(world, entity, local_id, t).err();
                    errors.extend(error.map(CommandError::from));
                }
                apply_spot_light(world, entity, spot_light);
                if let Err(error) = apply_physics_fields(world, entity, physics) {
                    errors.push(CommandError::SpawnPhysics {
                        local_id,
                        source: error,
                    });
                    world.despawn(entity);
                    continue;
                }
                if let Some(parent_entity) = parent_entity {
                    let command = SceneCommand::SetParent {
                        id: entity.to_u64(),
                        parent: Some(parent_entity.to_u64()),
                        keep_world: false,
                    };
                    if let Err(error) = apply_scene_command(world, command) {
                        world.despawn(entity);
                        errors.push(error.into());
                        continue;
                    }
                    transforms.reparented(world, entity, local_id, parent, false);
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
                transform2d,
                sprite2d,
                transform3d,
                mesh3d,
                point_light,
                spot_light,
                physics,
            } => {
                if let Some(&entity) = js_to_world.get(&id) {
                    if world.is_alive(entity) {
                        let mesh3d = match mesh3d.map(|mesh| mesh.resolve(world)).transpose() {
                            Ok(mesh) => mesh,
                            Err(error) => {
                                errors.push(error.into());
                                continue;
                            }
                        };
                        match apply_entity_components(
                            world,
                            entity,
                            transform2d,
                            sprite2d,
                            mesh3d,
                            point_light,
                        ) {
                            Ok(()) => {
                                if let Some(t) = transform3d {
                                    let error = apply_transform3d(world, entity, id, t).err();
                                    errors.extend(error.map(CommandError::from));
                                }
                                apply_spot_light(world, entity, spot_light);
                                errors.extend(
                                    apply_physics_fields(world, entity, physics)
                                        .err()
                                        .map(CommandError::from),
                                );
                            }
                            Err(error) => errors.push(error.into()),
                        }
                    }
                }
            }
            RuntimeCommand::SyncT2dBatch { ids, data } => {
                for (i, id) in ids.into_iter().enumerate() {
                    let base = i * 6;
                    if base + 6 > data.len() {
                        break;
                    }
                    if let Some(&entity) = js_to_world.get(&id) {
                        if world.is_alive(entity) {
                            world.insert_component(
                                entity,
                                Transform2D {
                                    position: Vec2::new(data[base], data[base + 1]),
                                    rotation: data[base + 2],
                                    scale: Vec2::new(data[base + 3], data[base + 4]),
                                    z: data[base + 5],
                                },
                            );
                        }
                    }
                }
            }
            RuntimeCommand::SyncT3dBatch { ids, data } => {
                for (i, id) in ids.into_iter().enumerate() {
                    let base = i * 10;
                    if base + 10 > data.len() {
                        break;
                    }
                    if let Some(&entity) = js_to_world.get(&id) {
                        if world.is_alive(entity) {
                            let t = WireTransform3D {
                                x: data[base],
                                y: data[base + 1],
                                z: data[base + 2],
                                rotation: [
                                    data[base + 3],
                                    data[base + 4],
                                    data[base + 5],
                                    data[base + 6],
                                ],
                                scale_x: data[base + 7],
                                scale_y: data[base + 8],
                                scale_z: data[base + 9],
                            };
                            let error = apply_transform3d(world, entity, id, t).err();
                            errors.extend(error.map(CommandError::from));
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
            RuntimeCommand::ApplyImpulse { id, impulse } => match js_to_world.get(&id) {
                Some(entity) => errors.extend(
                    apply_scene_command(
                        world,
                        SceneCommand::ApplyImpulse {
                            id: entity.to_u64(),
                            impulse: Vec3::from_array(impulse),
                        },
                    )
                    .err()
                    .map(CommandError::from),
                ),
                None => errors.push(CommandError::UnknownImpulseBody(id)),
            },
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
            RuntimeCommand::SetCamera2d { x, y, half_height } => {
                let cam = world.resource_or_default::<Camera2D>();
                cam.position = Vec2::new(x, y);
                if let Some(hh) = half_height {
                    cam.half_height = hh.max(0.5);
                }
            }
            RuntimeCommand::SetCamera3d {
                position,
                target,
                fov_y_degrees,
            } => {
                let cam = world.resource_or_default::<Camera3D>();
                cam.position = Vec3::from_array(position);
                cam.target = Vec3::from_array(target);
                if let Some(fov) = fov_y_degrees {
                    cam.fov_y_degrees = fov.clamp(15.0, 110.0);
                }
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
            RuntimeCommand::PlaySound {
                id,
                path,
                volume,
                looped,
            } => {
                if let Err(error) = sounds.play(world, id, &path, volume, looped) {
                    errors.push(error.into());
                }
            }
            RuntimeCommand::StopSound { id } => sounds.stop(world, id),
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
            RuntimeCommand::SetTextScale { scale } => {
                let viewport = world.resource_or_default::<UiViewport>();
                let error = viewport.set_text_scale(scale).err();
                errors.extend(error.map(|error| UiCommandError::from(error).into()));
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
                let tree = world.resource_or_default::<UiTree>();
                errors.extend(ui.create(tree, create).err().map(CommandError::from));
            }
            RuntimeCommand::UiUpdate { id, props } => {
                let tree = world.resource_or_default::<UiTree>();
                errors.extend(ui.update(tree, id, props).err().map(CommandError::from));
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

fn apply_spot_light(world: &mut World, entity: Entity, light: Option<WireSpotLight>) {
    if let Some(light) = light {
        world.insert_component(
            entity,
            light
                .map_color(|[r, g, b, a]| Color::rgba(r, g, b, a))
                .normalized(),
        );
    }
}

fn apply_entity_components(
    world: &mut World,
    entity: Entity,
    transform2d: Option<WireTransform2D>,
    sprite2d: Option<WireSprite2D>,
    mesh3d: Option<Mesh3D>,
    point_light: Option<WirePointLight>,
) -> Result<(), SpriteAssetError> {
    let sprite = sprite2d
        .map(|sprite| sprite.load(world, entity))
        .transpose()
        .map_err(|source| SpriteAssetError::Entity {
            entity: entity.to_u64(),
            source: Box::new(source),
        })?;
    if let Some(t) = transform2d {
        world.insert_component(
            entity,
            Transform2D {
                position: Vec2::new(t.x, t.y),
                rotation: t.rotation,
                scale: Vec2::new(t.scale_x, t.scale_y),
                z: t.z,
            },
        );
    }
    if let Some(sprite) = sprite {
        world.insert_component(entity, sprite);
    }
    if let Some(mesh) = mesh3d {
        world.insert_component(entity, mesh);
    }
    if let Some(p) = point_light {
        world.insert_component(
            entity,
            PointLight {
                color: Color::rgba(p.color[0], p.color[1], p.color[2], p.color[3]),
                intensity: p.intensity,
                radius: p.radius,
                shadows: p.shadows,
                shadow_depth_bias: p.shadow_depth_bias,
                shadow_normal_bias: p.shadow_normal_bias,
            },
        );
    }
    Ok(())
}

/// Applies the position and the scale also when Rust refuses the rotation. The entity then keeps
/// its old rotation.
fn apply_transform3d(
    world: &mut World,
    entity: Entity,
    script_id: i64,
    t: WireTransform3D,
) -> Result<(), RotationError> {
    let old_rotation = world
        .get_component::<Transform3D>(entity)
        .map_or(Quat::IDENTITY, |old| old.rotation);
    // Keep the exact simulated quaternion when another component changed.
    let rotation = if Quat::from_array(t.rotation) == old_rotation {
        Ok(old_rotation)
    } else {
        script_rotation(script_id, t.rotation)
    };
    world.insert_component(
        entity,
        Transform3D {
            position: Vec3::new(t.x, t.y, t.z),
            rotation: rotation.as_ref().copied().unwrap_or(old_rotation),
            scale: Vec3::new(t.scale_x, t.scale_y, t.scale_z),
        },
    );
    rotation.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use phi_scene::{set_parent, KeepTransform};

    #[test]
    fn a_spawn_with_an_unknown_collider_layer_does_not_make_an_entity() {
        let mut world = World::new();
        let mut js_to_world = HashMap::new();
        let mut world_to_js = HashMap::new();
        let mut spawned = Vec::new();
        let command: RuntimeCommand = serde_json::from_value(serde_json::json!({
            "op": "spawn",
            "local_id": -1,
            "name": "Bad spawn",
            "collider3d": {"layers": ["ghost"]}
        }))
        .unwrap();
        let errors = apply_runtime_commands(
            &mut world,
            &mut js_to_world,
            &mut world_to_js,
            &mut spawned,
            CommandEffects {
                ui: &mut ScriptUi::default(),
                transforms: &mut TransformSync::default(),
                sounds: &mut ScriptSounds::default(),
            },
            vec![command],
        );
        assert_eq!(errors.len(), 1, "a spawn with an unknown layer must fail");
        let error = errors[0].to_string();
        assert!(error.contains("ghost"), "{error}");
        assert!(error.contains("spawn"), "{error}");
        assert!(error.contains("collider3d.layers[0]"), "{error}");
        assert_eq!(world.entity_count(), 0);
        assert!(js_to_world.is_empty() && world_to_js.is_empty() && spawned.is_empty());
    }

    #[test]
    fn a_raw_sync_keeps_the_old_rotation_and_applies_position_and_scale() {
        let mut world = World::new();
        let entity = world.spawn();
        let old_rotation = Quat::from_rotation_x(0.5);
        world.insert_component(entity, Transform3D::default().with_rotation(old_rotation));
        let command = serde_json::from_str(
            r#"{"op":"sync_entity","id":1,"transform3d":{
                "x":2,"y":3,"z":4,"rotation":[0,0,0,0],"scale_x":5,"scale_y":6,"scale_z":7
            }}"#,
        )
        .unwrap();

        let errors = apply_runtime_commands(
            &mut world,
            &mut HashMap::from([(1, entity)]),
            &mut HashMap::from([(entity, 1)]),
            &mut Vec::new(),
            CommandEffects {
                ui: &mut ScriptUi::default(),
                transforms: &mut TransformSync::default(),
                sounds: &mut ScriptSounds::default(),
            },
            vec![command],
        );

        assert!(matches!(&errors[..], [CommandError::Rotation(error)] if error.id == 1));
        let transform = world.get_component::<Transform3D>(entity).unwrap();
        assert_eq!(transform.rotation, old_rotation);
        assert_eq!(transform.position, Vec3::new(2.0, 3.0, 4.0));
        assert_eq!(transform.scale, Vec3::new(5.0, 6.0, 7.0));
    }

    #[test]
    fn a_despawn_forgets_the_script_ids_of_the_removed_tree() {
        let mut world = World::new();
        let [root, child, grandchild] = [world.spawn(), world.spawn(), world.spawn()];
        set_parent(&mut world, child, Some(root), KeepTransform::Local).unwrap();
        set_parent(&mut world, grandchild, Some(child), KeepTransform::Local).unwrap();
        let mut js_to_world = HashMap::from([(1, root), (2, child), (3, grandchild)]);
        let mut world_to_js = HashMap::from([(root, 1), (child, 2), (grandchild, 3)]);

        let errors = apply_runtime_commands(
            &mut world,
            &mut js_to_world,
            &mut world_to_js,
            &mut Vec::new(),
            CommandEffects {
                ui: &mut ScriptUi::default(),
                transforms: &mut TransformSync::default(),
                sounds: &mut ScriptSounds::default(),
            },
            vec![RuntimeCommand::Despawn { id: 1 }],
        );

        assert!(errors.is_empty());
        assert!(js_to_world.is_empty());
        assert!(world_to_js.is_empty());
    }

    #[test]
    fn script_entity_tree_ids_follow_child_order_when_slots_are_reused() {
        let mut world = World::new();
        let earlier = world.spawn();
        let free = world.spawn();
        let parent = world.spawn();
        let sibling = world.spawn();
        assert!(world.despawn(free));
        let child = world.spawn();
        set_parent(&mut world, sibling, Some(parent), KeepTransform::Local).unwrap();
        set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
        let mut world_to_js = HashMap::new();
        let mut js_to_world = HashMap::new();
        let mut next_id = 1;

        for _ in 0..2 {
            let wire = serialize_world_entities(
                &world,
                &mut world_to_js,
                &mut js_to_world,
                &mut next_id,
                0,
            )
            .unwrap();
            let wire = serde_json::to_value(wire).unwrap();
            assert_eq!(
                [1, 2, 3, 4].map(|id| js_to_world[&id]),
                [earlier, parent, sibling, child]
            );
            assert_eq!(wire[0]["parent"], serde_json::Value::Null);
            assert_eq!(wire[1]["parent"], serde_json::Value::Null);
            assert_eq!(wire[2]["parent"], 2);
            assert_eq!(wire[3]["parent"], 2);
        }
    }

    #[test]
    fn a_failed_step_resends_pending_children_in_the_current_tree_order() {
        let mut world = World::new();
        let [root, first, second] = [world.spawn(), world.spawn(), world.spawn()];
        set_parent(&mut world, first, Some(root), KeepTransform::Local).unwrap();
        set_parent(&mut world, second, Some(root), KeepTransform::Local).unwrap();
        let mut world_to_js = HashMap::new();
        let mut js_to_world = HashMap::new();
        let mut next_id = 1;
        let mut send = |world: &World| -> Vec<i64> {
            serialize_world_entities(world, &mut world_to_js, &mut js_to_world, &mut next_id, 0)
                .unwrap()
                .iter()
                .map(|wire| wire.id)
                .collect()
        };

        assert_eq!(send(&world), [1, 2, 3]);
        set_parent(&mut world, first, Some(root), KeepTransform::Local).unwrap();
        assert_eq!(send(&world), [1, 3, 2]);
    }

    #[test]
    fn each_entity_is_sent_in_full_until_the_scripts_accept_it() {
        let mut world = World::new();
        let mut world_to_js = HashMap::new();
        let mut js_to_world = HashMap::new();
        let mut next_id = 1;
        let mut send = |world: &World, last_accepted_id: i64| -> Vec<i64> {
            serialize_world_entities(
                world,
                &mut world_to_js,
                &mut js_to_world,
                &mut next_id,
                last_accepted_id,
            )
            .unwrap()
            .iter()
            .map(|entity| entity.id)
            .collect()
        };

        let first = world.spawn();
        world.spawn();
        assert_eq!(send(&world, 0), [1, 2]);
        assert_eq!(send(&world, 0), [1, 2]);
        assert!(send(&world, 2).is_empty());

        // Entity 4 uses the first slot again, so it comes before entity 3 in root order.
        world.spawn();
        assert_eq!(send(&world, 2), [3]);
        world.despawn(first);
        world.spawn();
        assert_eq!(send(&world, 2), [4, 3]);
    }
}

#[cfg(test)]
#[path = "sprite_image_sync_tests.rs"]
mod sprite_image_sync_tests;
